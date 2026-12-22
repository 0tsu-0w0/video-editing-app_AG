//! v29.0 (#133〜#136): リアルタイム・グリーンスクリーン・スピル抑制＆エッジデコンタミネーション（第 27 WGSL）・
//! AI ショット連続性チェッカー＆180 度ルール監査・Reaper `.rpp`/AAF 拡張 DAW 交換・低遅延 WebRTC/WHIP リモート試写ルーム
//!
//! すべて Pure Rust・ゼロ `unsafe`・外部クレート追加ゼロで決定論的に動作する。

use crate::project::{ItemKind, Scene};
use crate::registry::sha256_hex;
use serde::{Deserialize, Serialize};

// ============================================================================
// #133: リアルタイム・グリーンスクリーン・スピル抑制＆エッジデコンタミネーション (27th WGSL)
// ============================================================================

/// クロマキー背景スクリーン種別
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ChromaScreenColor {
    #[default]
    GreenScreen,
    BlueScreen,
    CustomColor,
}

impl ChromaScreenColor {
    pub fn label(self) -> &'static str {
        match self {
            Self::GreenScreen => "Green Screen (Chroma 532nm)",
            Self::BlueScreen => "Blue Screen (Chroma 465nm)",
            Self::CustomColor => "Custom Screen RGB",
        }
    }
}

/// Pro Keyer プレビュー表示モード
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ProKeyerViewMode {
    #[default]
    FinalComposite,
    AlphaMatte,
    SpillMap,
    StatusOverlay,
}

impl ProKeyerViewMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::FinalComposite => "Final Despilled Composite",
            Self::AlphaMatte => "Alpha Matte (B/W Check)",
            Self::SpillMap => "Spill Suppression Map",
            Self::StatusOverlay => "Tri-State Status (FG/Edge/BG)",
        }
    }
}

/// #133: プロ・クロマキーヤー（スピル抑制＆エッジデコンタミネーション）設定
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProChromaKeyerConfig {
    pub enabled: bool,
    pub screen_color: ChromaScreenColor,
    pub custom_rgb: [f32; 3],
    pub view_mode: ProKeyerViewMode,
    /// マット黒クリップ（完全透明境界 0.0..=0.9）
    pub clip_black: f32,
    /// マット白クリップ（完全不透明境界 0.1..=1.0）
    pub clip_white: f32,
    /// スピル抑制強度 (0.0..=1.0)
    pub spill_suppression: f32,
    /// エッジ色境界デコンタミネーション強度 (0.0..=1.0)
    pub edge_decontaminate: f32,
    /// スクリーンバランス (0.0..=1.0, 既定 0.5)
    pub screen_balance: f32,
    /// マット品質 HUD 表示
    pub show_matte_hud: bool,
}

impl Default for ProChromaKeyerConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            screen_color: ChromaScreenColor::GreenScreen,
            custom_rgb: [0.05, 0.85, 0.15],
            view_mode: ProKeyerViewMode::FinalComposite,
            clip_black: 0.15,
            clip_white: 0.72,
            spill_suppression: 0.85,
            edge_decontaminate: 0.65,
            screen_balance: 0.5,
            show_matte_hud: true,
        }
    }
}

impl ProChromaKeyerConfig {
    pub fn sanitized(&self) -> Self {
        let cb = self.clip_black.clamp(0.0, 0.90);
        let cw = self.clip_white.clamp((cb + 0.05).min(0.99), 1.0);
        Self {
            enabled: self.enabled,
            screen_color: self.screen_color,
            custom_rgb: [
                self.custom_rgb[0].clamp(0.0, 1.0),
                self.custom_rgb[1].clamp(0.0, 1.0),
                self.custom_rgb[2].clamp(0.0, 1.0),
            ],
            view_mode: self.view_mode,
            clip_black: cb,
            clip_white: cw,
            spill_suppression: self.spill_suppression.clamp(0.0, 1.0),
            edge_decontaminate: self.edge_decontaminate.clamp(0.0, 1.0),
            screen_balance: self.screen_balance.clamp(0.0, 1.0),
            show_matte_hud: self.show_matte_hud,
        }
    }
}

/// #133: Pro Keyer マット品質＆スピル抑制診断レポート
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProChromaKeyerReport {
    pub screen_label: String,
    pub foreground_opacity_avg: f32,
    pub background_leak_avg: f32,
    pub spill_reduction_pct: f32,
    pub matte_separation_score: f32,
    pub wgsl_shader_name: String,
}

/// 1 ピクセルのリニア RGB に対してマット α・スピル抑制・エッジデコンタミネーションを算出する
/// 戻り値: `(out_r, out_g, out_b, alpha, spill_amount)`
pub fn evaluate_pro_keyer_pixel(
    r: f32,
    g: f32,
    b: f32,
    cfg: &ProChromaKeyerConfig,
) -> (f32, f32, f32, f32, f32) {
    let c = cfg.sanitized();
    let bal = c.screen_balance;

    // 1. 色差ベースの背景優位度（key_strength）を算出
    let (primary, secondary_avg, spill_raw) = match c.screen_color {
        ChromaScreenColor::GreenScreen => {
            let sec = r * bal + b * (1.0 - bal);
            let sp = (g - sec).max(0.0);
            (g, sec, sp)
        }
        ChromaScreenColor::BlueScreen => {
            let sec = r * bal + g * (1.0 - bal);
            let sp = (b - sec).max(0.0);
            (b, sec, sp)
        }
        ChromaScreenColor::CustomColor => {
            let dr = r - c.custom_rgb[0];
            let dg = g - c.custom_rgb[1];
            let db = b - c.custom_rgb[2];
            let dist = (dr * dr + dg * dg + db * db).sqrt();
            let sp = (0.65 - dist).max(0.0);
            (1.0 - dist.min(1.0), 0.35, sp)
        }
    };

    let raw_fg = if matches!(c.screen_color, ChromaScreenColor::CustomColor) {
        (1.0 - primary).clamp(0.0, 1.0)
    } else {
        (1.0 - (primary - secondary_avg).max(0.0) * 1.85).clamp(0.0, 1.0)
    };

    // 2. Black / White クリップによるクリーンマット生成
    let alpha = ((raw_fg - c.clip_black) / (c.clip_white - c.clip_black).max(0.02)).clamp(0.0, 1.0);

    // 3. スピル抑制（Despill）＋ エッジ色境界デコンタミネーション
    let mut or = r;
    let mut og = g;
    let mut ob = b;
    let edge_factor = (4.0 * alpha * (1.0 - alpha)).clamp(0.0, 1.0);
    let suppress_k =
        (c.spill_suppression + edge_factor * c.edge_decontaminate * 0.35).clamp(0.0, 1.0);

    match c.screen_color {
        ChromaScreenColor::GreenScreen => {
            let target_g = (r * bal + b * (1.0 - bal)).min(g);
            og = g + (target_g - g) * suppress_k;
            // エッジ帯の微弱緑かぶりを補色（マゼンタ）方向へ微補正
            let decontam = spill_raw * edge_factor * c.edge_decontaminate * 0.18;
            or = (or + decontam * 0.5).clamp(0.0, 1.5);
            ob = (ob + decontam * 0.5).clamp(0.0, 1.5);
        }
        ChromaScreenColor::BlueScreen => {
            let target_b = (r * bal + g * (1.0 - bal)).min(b);
            ob = b + (target_b - b) * suppress_k;
            let decontam = spill_raw * edge_factor * c.edge_decontaminate * 0.18;
            or = (or + decontam * 0.5).clamp(0.0, 1.5);
            og = (og + decontam * 0.5).clamp(0.0, 1.5);
        }
        ChromaScreenColor::CustomColor => {
            let luma = 0.2126 * r + 0.7152 * g + 0.0722 * b;
            let k = spill_raw * suppress_k;
            or = r + (luma - r) * k;
            og = g + (luma - g) * k;
            ob = b + (luma - b) * k;
        }
    }

    (or.max(0.0), og.max(0.0), ob.max(0.0), alpha, spill_raw)
}

/// 合成前景（肌色＋緑スピルエッジ）と背景（純粋グリーン/ブルー）で Pro Keyer 品質スコアを算出する
pub fn evaluate_pro_chroma_keyer_quality(cfg: &ProChromaKeyerConfig) -> ProChromaKeyerReport {
    let c = cfg.sanitized();
    let (bg_rgb, edge_rgb) = match c.screen_color {
        ChromaScreenColor::GreenScreen => ([0.04, 0.88, 0.10], [0.58, 0.66, 0.36]),
        ChromaScreenColor::BlueScreen => ([0.06, 0.12, 0.88], [0.56, 0.42, 0.68]),
        ChromaScreenColor::CustomColor => (c.custom_rgb, [0.55, 0.45, 0.40]),
    };
    let fg_rgb = [0.76, 0.54, 0.42];

    let (_, _, _, fg_a, _) = evaluate_pro_keyer_pixel(fg_rgb[0], fg_rgb[1], fg_rgb[2], &c);
    let (_, _, _, bg_a, _) = evaluate_pro_keyer_pixel(bg_rgb[0], bg_rgb[1], bg_rgb[2], &c);
    let (er, eg, eb, _, raw_spill) =
        evaluate_pro_keyer_pixel(edge_rgb[0], edge_rgb[1], edge_rgb[2], &c);
    let rem_spill = match c.screen_color {
        ChromaScreenColor::GreenScreen => (eg - (er + eb) * 0.5).max(0.0),
        ChromaScreenColor::BlueScreen => (eb - (er + eg) * 0.5).max(0.0),
        ChromaScreenColor::CustomColor => raw_spill * (1.0 - c.spill_suppression),
    };
    let spill_red_pct = if raw_spill > 1e-5 {
        ((1.0 - rem_spill / raw_spill) * 100.0).clamp(0.0, 100.0)
    } else {
        c.spill_suppression * 100.0
    };
    let sep_score = ((fg_a - bg_a).clamp(0.0, 1.0) * 80.0 + spill_red_pct * 0.20).clamp(0.0, 100.0);

    ProChromaKeyerReport {
        screen_label: c.screen_color.label().to_string(),
        foreground_opacity_avg: fg_a,
        background_leak_avg: bg_a,
        spill_reduction_pct: spill_red_pct,
        matte_separation_score: sep_score,
        wgsl_shader_name: "pro_chroma_keyer_v290.wgsl".to_string(),
    }
}

// ============================================================================
// #134: AI ショット連続性チェッカー＆180 度ルール・視線・衣装コンティニュイティ監査
// ============================================================================

/// 演者の視線方向（アイライン）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum EyelineDirection {
    #[default]
    LeftToRight,
    RightToLeft,
    CenterCamera,
}

impl EyelineDirection {
    pub fn label(self) -> &'static str {
        match self {
            Self::LeftToRight => "Screen Left -> Right",
            Self::RightToLeft => "Screen Right -> Left",
            Self::CenterCamera => "Direct to Camera",
        }
    }
}

/// 連続性監査対象のショットメタデータ
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ContinuityShotEntry {
    pub shot_name: String,
    pub time_sec: f64,
    /// カメラ光軸方位角 (0.0..=360.0 deg)
    pub camera_axis_deg: f32,
    pub eyeline: EyelineDirection,
    pub wardrobe_tag: String,
    /// 照明色温度 (2500..=10000 K)
    pub lighting_kelvin: f32,
}

/// コンティニュイティ違反種別
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ContinuityViolationKind {
    Axis180Cross,
    EyelineMismatch,
    WardrobeDiscontinuity,
    LightingTempJump,
}

/// 単一コンティニュイティ警告
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ContinuityViolation {
    pub kind: ContinuityViolationKind,
    pub shot_a: String,
    pub shot_b: String,
    pub time_sec: f64,
    pub detail: String,
    pub suggested_fix: String,
}

/// #134: ショット連続性チェッカー設定
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ShotContinuityConfig {
    pub enabled: bool,
    /// 180 度ルール許容カメラ角度差上限 (90.0..=175.0 deg, 既定 145.0)
    pub max_axis_delta_deg: f32,
    /// 隣接ショット間色温度ジャンプ許容上限 (200.0..=3000.0 K, 既定 900.0)
    pub max_kelvin_jump: f32,
    /// 衣装タグ不一致を厳格チェックするか
    pub strict_wardrobe_check: bool,
    /// プレビュー HUD に連続性スコア表示
    pub show_continuity_hud: bool,
    #[serde(default)]
    pub shots: Vec<ContinuityShotEntry>,
}

impl Default for ShotContinuityConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            max_axis_delta_deg: 145.0,
            max_kelvin_jump: 900.0,
            strict_wardrobe_check: true,
            show_continuity_hud: true,
            shots: vec![
                ContinuityShotEntry {
                    shot_name: "Shot_01_A".to_string(),
                    time_sec: 0.0,
                    camera_axis_deg: 25.0,
                    eyeline: EyelineDirection::LeftToRight,
                    wardrobe_tag: "NavyJacket".to_string(),
                    lighting_kelvin: 5600.0,
                },
                ContinuityShotEntry {
                    shot_name: "Shot_02_B".to_string(),
                    time_sec: 2.0,
                    camera_axis_deg: 145.0,
                    eyeline: EyelineDirection::RightToLeft,
                    wardrobe_tag: "NavyJacket".to_string(),
                    lighting_kelvin: 5500.0,
                },
            ],
        }
    }
}

impl ShotContinuityConfig {
    pub fn sanitized(&self) -> Self {
        Self {
            enabled: self.enabled,
            max_axis_delta_deg: self.max_axis_delta_deg.clamp(90.0, 175.0),
            max_kelvin_jump: self.max_kelvin_jump.clamp(200.0, 3000.0),
            strict_wardrobe_check: self.strict_wardrobe_check,
            show_continuity_hud: self.show_continuity_hud,
            shots: self.shots.clone(),
        }
    }
}

/// #134: ショット連続性監査レポート
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ShotContinuityReport {
    pub shots_audited: usize,
    pub violation_count: usize,
    pub continuity_score: f32,
    pub passed: bool,
    pub violations: Vec<ContinuityViolation>,
}

fn minimal_angle_delta_deg(a: f32, b: f32) -> f32 {
    let mut d = (b - a).rem_euclid(360.0);
    if d > 180.0 {
        d = 360.0 - d;
    }
    d.abs()
}

/// 隣接ショット間の 180 度ルール・視線マッチ・衣装タグ・色温度の連続性を一括監査する
pub fn audit_shot_continuity(cfg: &ShotContinuityConfig) -> ShotContinuityReport {
    let c = cfg.sanitized();
    let mut violations = Vec::new();

    for pair in c.shots.windows(2) {
        let a = &pair[0];
        let b = &pair[1];

        let axis_delta = minimal_angle_delta_deg(a.camera_axis_deg, b.camera_axis_deg);
        if axis_delta > c.max_axis_delta_deg {
            violations.push(ContinuityViolation {
                kind: ContinuityViolationKind::Axis180Cross,
                shot_a: a.shot_name.clone(),
                shot_b: b.shot_name.clone(),
                time_sec: b.time_sec,
                detail: format!(
                    "180° Line Cross: Δ{axis_delta:.1}° > max {:.1}°",
                    c.max_axis_delta_deg
                ),
                suggested_fix: "Horizontal Flip (Scale X = -1) or insert neutral cutaway"
                    .to_string(),
            });
        }

        // 対話切り返し（カメラ角差 > 60°）で両者が同じ画面方向を向いていると視線不一致
        if axis_delta > 60.0
            && a.eyeline != EyelineDirection::CenterCamera
            && b.eyeline == a.eyeline
        {
            violations.push(ContinuityViolation {
                kind: ContinuityViolationKind::EyelineMismatch,
                shot_a: a.shot_name.clone(),
                shot_b: b.shot_name.clone(),
                time_sec: b.time_sec,
                detail: format!("Eyeline Mismatch: both shots face {}", a.eyeline.label()),
                suggested_fix: "Mirror Shot B or adjust reaction framing".to_string(),
            });
        }

        if c.strict_wardrobe_check
            && !a.wardrobe_tag.is_empty()
            && !b.wardrobe_tag.is_empty()
            && a.wardrobe_tag != b.wardrobe_tag
        {
            violations.push(ContinuityViolation {
                kind: ContinuityViolationKind::WardrobeDiscontinuity,
                shot_a: a.shot_name.clone(),
                shot_b: b.shot_name.clone(),
                time_sec: b.time_sec,
                detail: format!(
                    "Wardrobe changed '{}' -> '{}'",
                    a.wardrobe_tag, b.wardrobe_tag
                ),
                suggested_fix: "Verify scene break marker or swap alternate take".to_string(),
            });
        }

        let k_jump = (b.lighting_kelvin - a.lighting_kelvin).abs();
        if k_jump > c.max_kelvin_jump {
            violations.push(ContinuityViolation {
                kind: ContinuityViolationKind::LightingTempJump,
                shot_a: a.shot_name.clone(),
                shot_b: b.shot_name.clone(),
                time_sec: b.time_sec,
                detail: format!(
                    "Color Temp Jump: {:.0}K -> {:.0}K (Δ{k_jump:.0}K)",
                    a.lighting_kelvin, b.lighting_kelvin
                ),
                suggested_fix: "Apply Auto Color Match white balance offset".to_string(),
            });
        }
    }

    let score = (100.0 - violations.len() as f32 * 18.0).clamp(0.0, 100.0);
    ShotContinuityReport {
        shots_audited: c.shots.len(),
        violation_count: violations.len(),
        continuity_score: score,
        passed: violations.is_empty(),
        violations,
    }
}

// ============================================================================
// #135: タイムコード同期マルチトラック MIDI / DAW 連携 (Reaper .rpp / AAF 拡張交換)
// ============================================================================

/// DAW 交換フォーマット種別
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum DawExchangeFormat {
    #[default]
    Both,
    ReaperRpp,
    AafXmlExt,
}

impl DawExchangeFormat {
    pub fn label(self) -> &'static str {
        match self {
            Self::Both => "Reaper .rpp + Extended AAF-XML",
            Self::ReaperRpp => "REAPER Project (.rpp)",
            Self::AafXmlExt => "Extended AAF-XML (Timecode Sync)",
        }
    }
}

/// #135: DAW タイムコード同期連携設定
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DawInterchangeConfig {
    pub enabled: bool,
    pub format: DawExchangeFormat,
    pub project_bpm: f32,
    pub sample_rate_hz: u32,
    pub smpte_start_tc: String,
    pub include_tempo_map: bool,
    pub include_markers: bool,
    pub show_daw_hud: bool,
}

impl Default for DawInterchangeConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            format: DawExchangeFormat::Both,
            project_bpm: 120.0,
            sample_rate_hz: 48_000,
            smpte_start_tc: "01:00:00:00".to_string(),
            include_tempo_map: true,
            include_markers: true,
            show_daw_hud: true,
        }
    }
}

impl DawInterchangeConfig {
    pub fn sanitized(&self) -> Self {
        Self {
            enabled: self.enabled,
            format: self.format,
            project_bpm: self.project_bpm.clamp(30.0, 300.0),
            sample_rate_hz: match self.sample_rate_hz {
                44_100 => 44_100,
                96_000 => 96_000,
                _ => 48_000,
            },
            smpte_start_tc: if self.smpte_start_tc.trim().is_empty() {
                "01:00:00:00".to_string()
            } else {
                self.smpte_start_tc.trim().to_string()
            },
            include_tempo_map: self.include_tempo_map,
            include_markers: self.include_markers,
            show_daw_hud: self.show_daw_hud,
        }
    }
}

/// #135: DAW 交換出力＆往復検証レポート
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DawInterchangeReport {
    pub track_count: usize,
    pub marker_count: usize,
    pub bpm: f32,
    pub sample_rate_hz: u32,
    pub reaper_rpp_text: String,
    pub aaf_xml_text: String,
    pub rpp_roundtrip_track_count: usize,
    pub roundtrip_valid: bool,
}

/// REAPER `.rpp` テキストから `<TRACK` ブロックとトラック名をパース復元する
pub fn parse_reaper_rpp_tracks(rpp: &str) -> Vec<String> {
    let mut names = Vec::new();
    let mut in_track = false;
    for line in rpp.lines() {
        let t = line.trim();
        if t.starts_with("<TRACK") {
            in_track = true;
        } else if in_track && let Some(rest) = t.strip_prefix("NAME ") {
            let cleaned = rest.trim().trim_matches('"').to_string();
            names.push(cleaned);
            in_track = false;
        }
    }
    names
}

/// シーンのレイヤー・オーディオ／字幕クリップ・マーカーから REAPER `.rpp` ＆ 拡張 AAF-XML を生成・往復検証する
pub fn export_daw_interchange_bundle(
    scene: &Scene,
    cfg: &DawInterchangeConfig,
) -> DawInterchangeReport {
    let c = cfg.sanitized();
    let fps_val = (scene.fps.num as f64) / (scene.fps.den.max(1) as f64);

    let mut rpp = format!(
        "<REAPER_PROJECT 0.1 \"7.0/ve-studio\" 1700000000\n  SAMPLERATE {} 0 0\n  TEMPO {:.2} 4 4\n  PROJOFFS 3600 0 0\n",
        c.sample_rate_hz, c.project_bpm
    );
    if c.include_markers {
        for (idx, m) in scene.markers.iter().enumerate() {
            let lbl = m.label.replace('"', "'");
            rpp.push_str(&format!(
                "  MARKER {} {:.4} \"{}\" 0 0 1 R\n",
                idx + 1,
                m.time.as_seconds(),
                lbl
            ));
        }
    }

    let mut aaf = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<AafExtendedExchange bpm=\"{:.2}\" sampleRate=\"{}\" startTC=\"{}\" fps=\"{:.3}\">\n  <Tracks>\n",
        c.project_bpm, c.sample_rate_hz, c.smpte_start_tc, fps_val
    );

    let mut track_count = 0usize;
    for (li, layer) in scene.layers.iter().enumerate() {
        track_count += 1;
        let tname = layer.name.replace('"', "'");
        let is_midi = layer
            .items
            .iter()
            .any(|it| matches!(it.kind, ItemKind::Text { .. }));
        rpp.push_str(&format!(
            "  <TRACK {{{:08X}-0000-4000-8000-000000000000}}\n    NAME \"{}\"\n    VOLPAN 1 0 -1 -1 1\n",
            li + 1,
            tname
        ));
        aaf.push_str(&format!(
            "    <Track index=\"{}\" name=\"{}\" kind=\"{}\">\n",
            li + 1,
            tname,
            if is_midi { "MIDI_CUE" } else { "AUDIO_BUS" }
        ));
        for item in &layer.items {
            let iname = item.name.replace('"', "'");
            rpp.push_str(&format!(
                "    <ITEM\n      POSITION {:.4}\n      LENGTH {:.4}\n      NAME \"{}\"\n    >\n",
                item.start.as_seconds(),
                item.duration.as_seconds().max(0.05),
                iname
            ));
            aaf.push_str(&format!(
                "      <Clip name=\"{}\" startSec=\"{:.4}\" durSec=\"{:.4}\" />\n",
                iname,
                item.start.as_seconds(),
                item.duration.as_seconds().max(0.05)
            ));
        }
        rpp.push_str("  >\n");
        aaf.push_str("    </Track>\n");
    }
    rpp.push_str(">\n");
    aaf.push_str("  </Tracks>\n</AafExtendedExchange>\n");

    let parsed_tracks = parse_reaper_rpp_tracks(&rpp);
    let roundtrip_valid = parsed_tracks.len() == track_count
        && aaf.contains("</AafExtendedExchange>")
        && rpp.starts_with("<REAPER_PROJECT");

    DawInterchangeReport {
        track_count,
        marker_count: if c.include_markers {
            scene.markers.len()
        } else {
            0
        },
        bpm: c.project_bpm,
        sample_rate_hz: c.sample_rate_hz,
        reaper_rpp_text: rpp,
        aaf_xml_text: aaf,
        rpp_roundtrip_track_count: parsed_tracks.len(),
        roundtrip_valid,
    }
}

// ============================================================================
// #136: 低遅延 WebRTC / WHIP ライブプレビュー＆リモートクライアント試写ルーム
// ============================================================================

/// WebRTC 映像コーデック選択
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum WebRtcVideoCodec {
    #[default]
    H264ConstrainedBaseline,
    Av1LowLatency,
    Vp9Svc,
}

impl WebRtcVideoCodec {
    pub fn label(self) -> &'static str {
        match self {
            Self::H264ConstrainedBaseline => "H.264 Low-Latency (HW Zero-B-Frame)",
            Self::Av1LowLatency => "AV1 Low-Delay SVC",
            Self::Vp9Svc => "VP9 L2T2 Scalable",
        }
    }

    pub fn sdp_rtpmap(self) -> &'static str {
        match self {
            Self::H264ConstrainedBaseline => "96 H264/90000",
            Self::Av1LowLatency => "98 AV1/90000",
            Self::Vp9Svc => "100 VP9/90000",
        }
    }
}

/// #136: 低遅延 WebRTC / WHIP リモートクライアント試写ルーム設定
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WebRtcReviewConfig {
    pub enabled: bool,
    pub room_id: String,
    pub whip_endpoint: String,
    pub codec: WebRtcVideoCodec,
    pub target_bitrate_kbps: u32,
    pub target_latency_ms: u32,
    pub max_viewers: u32,
    pub require_passcode: bool,
    pub sync_playhead_clients: bool,
    pub show_webrtc_hud: bool,
}

impl Default for WebRtcReviewConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            room_id: "studio-review-01".to_string(),
            whip_endpoint: "https://whip.local/room/studio-review-01".to_string(),
            codec: WebRtcVideoCodec::H264ConstrainedBaseline,
            target_bitrate_kbps: 8000,
            target_latency_ms: 120,
            max_viewers: 8,
            require_passcode: true,
            sync_playhead_clients: true,
            show_webrtc_hud: true,
        }
    }
}

impl WebRtcReviewConfig {
    pub fn sanitized(&self) -> Self {
        Self {
            enabled: self.enabled,
            room_id: if self.room_id.trim().is_empty() {
                "studio-review-01".to_string()
            } else {
                self.room_id.trim().to_string()
            },
            whip_endpoint: if self.whip_endpoint.trim().is_empty() {
                "https://whip.local/room/studio-review-01".to_string()
            } else {
                self.whip_endpoint.trim().to_string()
            },
            codec: self.codec,
            target_bitrate_kbps: self.target_bitrate_kbps.clamp(1000, 50_000),
            target_latency_ms: self.target_latency_ms.clamp(40, 1000),
            max_viewers: self.max_viewers.clamp(1, 64),
            require_passcode: self.require_passcode,
            sync_playhead_clients: self.sync_playhead_clients,
            show_webrtc_hud: self.show_webrtc_hud,
        }
    }
}

/// #136: WebRTC / WHIP SDP Offer＆レイテンシ診断レポート
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WebRtcReviewReport {
    pub room_id: String,
    pub codec_label: String,
    pub dtls_fingerprint_sha256: String,
    pub ice_ufrag: String,
    pub estimated_glass_to_glass_ms: u32,
    pub meets_latency_target: bool,
    pub sdp_offer: String,
    pub sdp_valid: bool,
}

/// RFC 8829 / WHIP 準拠 SDP Offer・DTLS SHA-256 フィンガープリントを生成し構造検証する
pub fn build_whip_sdp_offer(scene: &Scene, cfg: &WebRtcReviewConfig) -> WebRtcReviewReport {
    let c = cfg.sanitized();
    let digest =
        sha256_hex(format!("whip:{}:{}:{}", c.room_id, scene.name, c.whip_endpoint).as_bytes());
    let fp_colon = digest
        .as_bytes()
        .chunks(2)
        .filter_map(|pair| std::str::from_utf8(pair).ok())
        .map(|s| s.to_ascii_uppercase())
        .collect::<Vec<_>>()
        .join(":");
    let ufrag = format!("ve{}", &digest[..8]);
    let pwd = format!("v29{}", &digest[8..32]);

    let sdp = format!(
        "v=0\r\n\
o=- 429000001 2 IN IP4 127.0.0.1\r\n\
s=VE Studio Review ({})\r\n\
t=0 0\r\n\
a=group:BUNDLE 0 1\r\n\
m=video 9 UDP/TLS/RTP/SAVPF 96 98 100\r\n\
c=IN IP4 0.0.0.0\r\n\
b=AS:{}\r\n\
a=mid:0\r\n\
a=sendonly\r\n\
a=rtcp-mux\r\n\
a=ice-ufrag:{}\r\n\
a=ice-pwd:{}\r\n\
a=fingerprint:sha-256 {}\r\n\
a=setup:actpass\r\n\
a=rtpmap:{}\r\n\
m=audio 9 UDP/TLS/RTP/SAVPF 111\r\n\
c=IN IP4 0.0.0.0\r\n\
a=mid:1\r\n\
a=sendonly\r\n\
a=rtcp-mux\r\n\
a=rtpmap:111 opus/48000/2\r\n",
        c.room_id,
        c.target_bitrate_kbps,
        ufrag,
        pwd,
        fp_colon,
        c.codec.sdp_rtpmap(),
    );

    let codec_overhead_ms = match c.codec {
        WebRtcVideoCodec::H264ConstrainedBaseline => 18,
        WebRtcVideoCodec::Vp9Svc => 26,
        WebRtcVideoCodec::Av1LowLatency => 32,
    };
    let est_ms = 24 + codec_overhead_ms + (c.max_viewers.min(16) * 2);
    let sdp_valid = verify_whip_sdp_offer(&sdp);

    WebRtcReviewReport {
        room_id: c.room_id,
        codec_label: c.codec.label().to_string(),
        dtls_fingerprint_sha256: fp_colon,
        ice_ufrag: ufrag,
        estimated_glass_to_glass_ms: est_ms,
        meets_latency_target: est_ms <= c.target_latency_ms,
        sdp_offer: sdp,
        sdp_valid,
    }
}

/// 生成された WHIP SDP Offer の必須フィールドを検証する
pub fn verify_whip_sdp_offer(sdp: &str) -> bool {
    sdp.starts_with("v=0\r\n")
        && sdp.contains("m=video ")
        && sdp.contains("m=audio ")
        && sdp.contains("a=fingerprint:sha-256 ")
        && sdp.contains("a=ice-ufrag:")
        && sdp.contains("a=rtcp-mux")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::project::TimelineMarker;
    use crate::time::{FrameRate, RationalTime};

    #[test]
    fn pro_chroma_keyer_separates_green_screen_and_suppresses_spill() {
        let cfg = ProChromaKeyerConfig {
            enabled: true,
            ..Default::default()
        };
        let rep = evaluate_pro_chroma_keyer_quality(&cfg);
        assert!(rep.foreground_opacity_avg > 0.9);
        assert!(rep.background_leak_avg < 0.05);
        assert!(rep.spill_reduction_pct > 75.0);
        assert!(rep.matte_separation_score > 85.0);
    }

    #[test]
    fn shot_continuity_auditor_detects_180_axis_cross_and_wardrobe_change() {
        let cfg = ShotContinuityConfig {
            enabled: true,
            shots: vec![
                ContinuityShotEntry {
                    shot_name: "S1".into(),
                    time_sec: 0.0,
                    camera_axis_deg: 10.0,
                    eyeline: EyelineDirection::LeftToRight,
                    wardrobe_tag: "BlackCoat".into(),
                    lighting_kelvin: 5600.0,
                },
                ContinuityShotEntry {
                    shot_name: "S2".into(),
                    time_sec: 2.0,
                    camera_axis_deg: 175.0,
                    eyeline: EyelineDirection::LeftToRight,
                    wardrobe_tag: "RedHoodie".into(),
                    lighting_kelvin: 3200.0,
                },
            ],
            ..Default::default()
        };
        let rep = audit_shot_continuity(&cfg);
        assert!(!rep.passed);
        assert_eq!(rep.violation_count, 4);
        assert!(rep.continuity_score < 50.0);
    }

    #[test]
    fn daw_interchange_exports_and_roundtrips_reaper_rpp_and_aaf_xml() {
        let mut scene = Scene::new("MixSession", 1920, 1080, FrameRate::FPS_24);
        scene.markers.push(TimelineMarker::new(
            RationalTime::from_seconds(1.0),
            "Cue 1",
        ));
        let cfg = DawInterchangeConfig {
            enabled: true,
            ..Default::default()
        };
        let rep = export_daw_interchange_bundle(&scene, &cfg);
        assert_eq!(rep.track_count, 4);
        assert_eq!(rep.rpp_roundtrip_track_count, 4);
        assert_eq!(rep.marker_count, 1);
        assert!(rep.roundtrip_valid);
        assert!(rep.reaper_rpp_text.contains("TEMPO 120.00"));
        assert!(rep.aaf_xml_text.contains("startTC=\"01:00:00:00\""));
    }

    #[test]
    fn webrtc_whip_offer_generates_valid_sdp_and_meets_low_latency_budget() {
        let scene = Scene::new("LiveReview", 1920, 1080, FrameRate::FPS_60);
        let cfg = WebRtcReviewConfig {
            enabled: true,
            target_latency_ms: 120,
            ..Default::default()
        };
        let rep = build_whip_sdp_offer(&scene, &cfg);
        assert!(rep.sdp_valid);
        assert!(rep.meets_latency_target);
        assert!(rep.dtls_fingerprint_sha256.len() > 80);
    }
}

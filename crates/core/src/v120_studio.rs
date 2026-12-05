//! v12.0（#65〜#68）Cinema Color Science, HDR Mastering, Pro DAW & Typography 2.0 コアモデル＆アルゴリズム
//!
//! - #65: HDR マスタリング完成（ST 2084 PQ / ARIB STD-B67 HLG OETF・EOTF・1000–4000nit トーンマッピング・MaxCLL/MaxFALL 計測・Dolby Vision 互換 XML・FFmpeg メタデータ引数）
//! - #66: プロ・カラリスト専用ツール群（トラッキング連動パワーウィンドウ・6×6 2D 色度カラーワーパー・Kodak 2383 / Fuji 3513 フィルムプリント物理モデル）
//! - #67: 統合プロ DAW ミキサー（8 バンド視覚パラメトリック EQ 周波数応答・Phase Vocoder タイムストレッチ/ピッチシフト設定・サイドチェインコンプ・STEM/AAF 互換マニフェスト）
//! - #68: 高度タイポグラフィ ＆ モーショングラフィックス 2.0（縦書き完全組版・縦中横・約物回転・JIS 禁則処理・`<rb>漢字<rt>かんじ</rt></rb>` ルビ・`VectorShape` 幾何学リピーター）

use crate::project::{ItemId, ItemKind, Project, Scene, SceneId};
use serde::{Deserialize, Serialize};
use std::f32::consts::PI;
use uuid::Uuid;

// ============================================================================
// #65: HDR マスタリング完成（PQ ST 2084 / HLG ARIB STD-B67 / MaxCLL / Dolby Vision XML）
// ============================================================================

/// HDR 納品規格
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HdrStandard {
    #[default]
    Off,
    /// HDR10 ST 2084 PQ (1000 nit マスタリングディスプレイ)
    Hdr10Pq1000,
    /// HDR10 ST 2084 PQ (4000 nit シネママスタリングディスプレイ)
    Hdr10Pq4000,
    /// ARIB STD-B67 HLG (放送・YouTube HDR 互換)
    HlgAribB67,
    /// Dolby Vision CMv4.0 互換メタデータ出力（PQ 4000nit + SDR トリム）
    DolbyVisionCompatible,
}

impl HdrStandard {
    pub const ALL: &'static [Self] = &[
        Self::Off,
        Self::Hdr10Pq1000,
        Self::Hdr10Pq4000,
        Self::HlgAribB67,
        Self::DolbyVisionCompatible,
    ];

    pub fn display_name(self) -> &'static str {
        match self {
            Self::Off => "SDR (Rec.709 / 100 nit)",
            Self::Hdr10Pq1000 => "HDR10 ST 2084 PQ (1000 nit)",
            Self::Hdr10Pq4000 => "HDR10 ST 2084 PQ (4000 nit)",
            Self::HlgAribB67 => "HLG ARIB STD-B67 (1000 nit)",
            Self::DolbyVisionCompatible => "Dolby Vision 互換 (4000 nit + SDR Trim)",
        }
    }

    pub fn default_peak_nits(self) -> f32 {
        match self {
            Self::Off => 100.0,
            Self::Hdr10Pq1000 | Self::HlgAribB67 => 1000.0,
            Self::Hdr10Pq4000 | Self::DolbyVisionCompatible => 4000.0,
        }
    }
}

/// v12.0 #65: シーン HDR マスタリング設定
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HdrMasteringConfig {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub standard: HdrStandard,
    /// 基準白（SDR 1.0）に割り当てる輝度（既定 203 nit / ITU-R BT.2408）
    #[serde(default = "default_ref_white_nits")]
    pub reference_white_nits: f32,
    /// マスタリングディスプレイ最大輝度（1000 / 2000 / 4000 nit）
    #[serde(default = "default_peak_nits")]
    pub mastering_peak_nits: f32,
    /// マスタリングディスプレイ最小輝度（例: 0.005 nit）
    #[serde(default = "default_min_nits")]
    pub mastering_min_nits: f32,
    /// ハイライトロールオフ開始ニー輝度（nit）
    #[serde(default = "default_knee_nits")]
    pub rolloff_knee_nits: f32,
    /// true のとき SDR モニター上で確認できる SDR トリムパス同時プレビューを出力する
    #[serde(default)]
    pub sdr_trim_preview: bool,
    #[serde(default)]
    pub sdr_trim_lift: f32,
    #[serde(default)]
    pub sdr_trim_gamma: f32,
    #[serde(default = "default_one_f32")]
    pub sdr_trim_gain: f32,
    #[serde(default = "default_one_f32")]
    pub sdr_trim_saturation: f32,
    #[serde(default)]
    pub max_cll_override: Option<u32>,
    #[serde(default)]
    pub max_fall_override: Option<u32>,
}

fn default_ref_white_nits() -> f32 {
    203.0
}
fn default_peak_nits() -> f32 {
    1000.0
}
fn default_min_nits() -> f32 {
    0.005
}
fn default_knee_nits() -> f32 {
    600.0
}
fn default_one_f32() -> f32 {
    1.0
}
fn default_true() -> bool {
    true
}

impl Default for HdrMasteringConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            standard: HdrStandard::Off,
            reference_white_nits: default_ref_white_nits(),
            mastering_peak_nits: default_peak_nits(),
            mastering_min_nits: default_min_nits(),
            rolloff_knee_nits: default_knee_nits(),
            sdr_trim_preview: false,
            sdr_trim_lift: 0.0,
            sdr_trim_gamma: 0.0,
            sdr_trim_gain: 1.0,
            sdr_trim_saturation: 1.0,
            max_cll_override: None,
            max_fall_override: None,
        }
    }
}

/// ITU-R BT.2100 ST 2084 PQ 逆 EOTF（絶対輝度 nit → PQ 信号 0.0..=1.0）
#[inline]
pub fn linear_nits_to_pq_st2084(nits: f32) -> f32 {
    const M1: f64 = 2610.0 / 16384.0;
    const M2: f64 = (2523.0 / 4096.0) * 128.0;
    const C1: f64 = 3424.0 / 4096.0;
    const C2: f64 = (2413.0 / 4096.0) * 32.0;
    const C3: f64 = (2392.0 / 4096.0) * 32.0;

    let y = (f64::from(nits).clamp(0.0, 10_000.0)) / 10_000.0;
    if y <= 0.0 {
        return 0.0;
    }
    let ym1 = y.powf(M1);
    let num = C1 + C2 * ym1;
    let den = 1.0 + C3 * ym1;
    (num / den).powf(M2).clamp(0.0, 1.0) as f32
}

/// ITU-R BT.2100 ST 2084 PQ EOTF（PQ 信号 0.0..=1.0 → 絶対輝度 0..=10000 nit）
#[inline]
pub fn pq_st2084_to_linear_nits(pq: f32) -> f32 {
    const M1: f64 = 2610.0 / 16384.0;
    const M2: f64 = (2523.0 / 4096.0) * 128.0;
    const C1: f64 = 3424.0 / 4096.0;
    const C2: f64 = (2413.0 / 4096.0) * 32.0;
    const C3: f64 = (2392.0 / 4096.0) * 32.0;

    let e = f64::from(pq.clamp(0.0, 1.0));
    if e <= 0.0 {
        return 0.0;
    }
    let ep = e.powf(1.0 / M2);
    let num = (ep - C1).max(0.0);
    let den = (C2 - C3 * ep).max(1e-9);
    ((num / den).powf(1.0 / M1) * 10_000.0).clamp(0.0, 10_000.0) as f32
}

/// ARIB STD-B67 / ITU-R BT.2100 HLG OETF（シーン参照線形光 0.0..=1.0 → HLG 信号 0.0..=1.0）
#[inline]
pub fn linear_to_hlg_arib_b67(e: f32) -> f32 {
    const A: f32 = 0.178_832_77;
    const B: f32 = 1.0 - 4.0 * A;
    const C: f32 = 0.559_910_7; // 0.5 - A * ln(4*A)
    let x = e.clamp(0.0, 1.0);
    if x <= 1.0 / 12.0 {
        (3.0 * x).sqrt()
    } else {
        (A * (12.0 * x - B).ln() + C).clamp(0.0, 1.0)
    }
}

/// ARIB STD-B67 / ITU-R BT.2100 HLG 逆 OETF（HLG 信号 0.0..=1.0 → シーン参照線形光 0.0..=1.0）
#[inline]
pub fn hlg_arib_b67_to_linear(e_prime: f32) -> f32 {
    const A: f32 = 0.178_832_77;
    const B: f32 = 1.0 - 4.0 * A;
    const C: f32 = 0.559_910_7;
    let x = e_prime.clamp(0.0, 1.0);
    if x <= 0.5 {
        (x * x) / 3.0
    } else {
        (((x - C) / A).exp() + B) / 12.0
    }
}

/// 色相を維持しながら絶対輝度 RGB（nit）を `target_peak_nits` へ滑らかにハイライトロールオフする
pub fn tonemap_hdr_nits_to_target(
    rgb_nits: [f32; 3],
    target_peak_nits: f32,
    knee_nits: f32,
) -> [f32; 3] {
    let peak = target_peak_nits.clamp(100.0, 10_000.0);
    let knee = knee_nits.clamp(50.0, peak * 0.92);
    let max_c = rgb_nits[0].max(rgb_nits[1]).max(rgb_nits[2]).max(0.0);
    if max_c <= knee || max_c <= 1e-6 {
        return [
            rgb_nits[0].max(0.0),
            rgb_nits[1].max(0.0),
            rgb_nits[2].max(0.0),
        ];
    }
    let range = (peak - knee).max(1.0);
    let excess = max_c - knee;
    let mapped_max = knee + range * (excess / (excess + range));
    let scale = mapped_max / max_c;
    [
        (rgb_nits[0].max(0.0) * scale).min(peak),
        (rgb_nits[1].max(0.0) * scale).min(peak),
        (rgb_nits[2].max(0.0) * scale).min(peak),
    ]
}

/// フレーム走査から得られた HDR 輝度統計（MaxCLL / MaxFALL / 対数 nit ヒストグラム）
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HdrLuminanceReport {
    pub max_cll_nits: u32,
    pub max_fall_nits: u32,
    pub frame_peak_nits: f32,
    pub frame_avg_nits: f32,
    pub pct_pixels_over_100_nits: f32,
    pub pct_pixels_over_1000_nits: f32,
    /// 0.01 nit 〜 10,000 nit を対数 16 ビンに分類した輝度分布
    pub hdr_histogram_bins: [u32; 16],
}

/// 線形 RGB ピクセル列（`reference_white_nits` スケール）から MaxCLL / MaxFALL を厳密計測する
pub fn analyze_hdr_luminance_from_linear_rgb(
    pixels: &[[f32; 3]],
    reference_white_nits: f32,
) -> HdrLuminanceReport {
    let ref_w = reference_white_nits.clamp(80.0, 1000.0);
    if pixels.is_empty() {
        return HdrLuminanceReport {
            max_cll_nits: 0,
            max_fall_nits: 0,
            frame_peak_nits: 0.0,
            frame_avg_nits: 0.0,
            pct_pixels_over_100_nits: 0.0,
            pct_pixels_over_1000_nits: 0.0,
            hdr_histogram_bins: [0; 16],
        };
    }

    let mut max_cll = 0.0f32;
    let mut sum_fall = 0.0f64;
    let mut over_100 = 0usize;
    let mut over_1000 = 0usize;
    let mut bins = [0u32; 16];

    for &[r, g, b] in pixels {
        let rn = r.max(0.0) * ref_w;
        let gn = g.max(0.0) * ref_w;
        let bn = b.max(0.0) * ref_w;
        // CTA-861.3 準拠: MaxCLL = max(R, G, B), MaxFALL = mean(max(R, G, B))
        let px_max = rn.max(gn).max(bn).min(10_000.0);
        if px_max > max_cll {
            max_cll = px_max;
        }
        sum_fall += f64::from(px_max);
        if px_max > 100.0 {
            over_100 += 1;
        }
        if px_max > 1000.0 {
            over_1000 += 1;
        }
        // log10(0.01) = -2.0 .. log10(10000) = 4.0 (span = 6.0)
        let log_n = px_max.max(0.01).log10();
        let norm = ((log_n + 2.0) / 6.0).clamp(0.0, 0.9999);
        let bin = (norm * 16.0) as usize;
        bins[bin.min(15)] += 1;
    }

    let n = pixels.len() as f64;
    let avg_nits = (sum_fall / n) as f32;
    HdrLuminanceReport {
        max_cll_nits: max_cll.round() as u32,
        max_fall_nits: avg_nits.round() as u32,
        frame_peak_nits: max_cll,
        frame_avg_nits: avg_nits,
        pct_pixels_over_100_nits: (over_100 as f64 / n * 100.0) as f32,
        pct_pixels_over_1000_nits: (over_1000 as f64 / n * 100.0) as f32,
        hdr_histogram_bins: bins,
    }
}

/// Dolby Vision CMv4.0 互換メタデータ XML（MasteringDisplay / ContentLightLevel / L1 / L2 SDR Trim）を生成する
pub fn export_dolby_vision_compatible_xml(
    project_name: &str,
    scene: &Scene,
    cfg: &HdrMasteringConfig,
    report: &HdrLuminanceReport,
) -> String {
    let max_cll = cfg.max_cll_override.unwrap_or(report.max_cll_nits).max(100);
    let max_fall = cfg
        .max_fall_override
        .unwrap_or(report.max_fall_nits)
        .min(max_cll);
    let peak = cfg.mastering_peak_nits.clamp(100.0, 10_000.0);
    let min_n = cfg.mastering_min_nits.clamp(0.0001, 0.5);
    let total_frames = (scene.total_duration().as_seconds() * scene.fps.as_f64())
        .ceil()
        .max(1.0) as u64;
    let safe_name = project_name
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");

    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<DolbyVisionMetadata version="4.0.2" xmlns="http://www.dolby.com/ns/dv/metadata/v4">
  <Project>{safe_name}</Project>
  <Canvas width="{w}" height="{h}" fps="{fps:.3}" totalFrames="{total_frames}"/>
  <MasteringDisplay>
    <ColorSpace>BT.2020</ColorSpace>
    <TransferFunction>{tf}</TransferFunction>
    <Primaries>
      <Red x="0.708" y="0.292"/>
      <Green x="0.170" y="0.797"/>
      <Blue x="0.131" y="0.046"/>
      <WhitePoint x="0.3127" y="0.3290"/>
    </Primaries>
    <MinLuminanceNits>{min_n:.4}</MinLuminanceNits>
    <MaxLuminanceNits>{peak:.1}</MaxLuminanceNits>
  </MasteringDisplay>
  <ContentLightLevel>
    <MaxCLL>{max_cll}</MaxCLL>
    <MaxFALL>{max_fall}</MaxFALL>
  </ContentLightLevel>
  <Shot startFrame="0" durationFrames="{total_frames}">
    <Level1 minPQ="{min_pq:.5}" midPQ="{mid_pq:.5}" maxPQ="{max_pq:.5}"/>
    <Level2 targetDisplayNits="100.0" lift="{lift:.4}" gamma="{gamma:.4}" gain="{gain:.4}" saturation="{sat:.4}"/>
  </Shot>
</DolbyVisionMetadata>
"#,
        w = scene.width,
        h = scene.height,
        fps = scene.fps.as_f64(),
        tf = match cfg.standard {
            HdrStandard::HlgAribB67 => "ARIB-STD-B67-HLG",
            _ => "SMPTE-ST-2084-PQ",
        },
        min_pq = linear_nits_to_pq_st2084(min_n),
        mid_pq = linear_nits_to_pq_st2084(report.frame_avg_nits.max(1.0)),
        max_pq = linear_nits_to_pq_st2084(max_cll as f32),
        lift = cfg.sdr_trim_lift,
        gamma = cfg.sdr_trim_gamma,
        gain = cfg.sdr_trim_gain,
        sat = cfg.sdr_trim_saturation,
    )
}

/// FFmpeg HDR10 / HLG 10-bit 書き出し用メタデータ引数（BT.2020 + `master-display` + `max-cll`）を構築する
pub fn build_ffmpeg_hdr_mastering_args(
    cfg: &HdrMasteringConfig,
    report: &HdrLuminanceReport,
) -> Vec<String> {
    if !cfg.enabled || cfg.standard == HdrStandard::Off {
        return Vec::new();
    }
    let max_cll = cfg.max_cll_override.unwrap_or(report.max_cll_nits).max(100);
    let max_fall = cfg
        .max_fall_override
        .unwrap_or(report.max_fall_nits)
        .min(max_cll);
    let peak_10k = (cfg.mastering_peak_nits.clamp(100.0, 10_000.0) * 10_000.0).round() as u64;
    let min_10k = (cfg.mastering_min_nits.clamp(0.0001, 0.5) * 10_000.0).round() as u64;
    let trc = match cfg.standard {
        HdrStandard::HlgAribB67 => "arib-std-b67",
        _ => "smpte2084",
    };
    let x265_params = format!(
        "hdr-opt=1:repeat-headers=1:colorprim=bt2020:transfer={trc}:colormatrix=bt2020nc:master-display=G(8500,39850)B(6550,2300)R(35400,14600)WP(15635,16450)L({peak_10k},{min_10k}):max-cll={max_cll},{max_fall}"
    );
    vec![
        "-pix_fmt".into(),
        "yuv420p10le".into(),
        "-color_primaries".into(),
        "bt2020".into(),
        "-color_trc".into(),
        trc.into(),
        "-colorspace".into(),
        "bt2020nc".into(),
        "-x265-params".into(),
        x265_params,
    ]
}

// ============================================================================
// #66: プロ・カラリスト専用ツール群（パワーウィンドウ・6×6 カラーワーパー・フィルムプリント 2383）
// ============================================================================

/// パワーウィンドウのマスク形状
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PowerWindowShape {
    #[default]
    Ellipse,
    Polygon,
    LinearGradient,
}

impl PowerWindowShape {
    pub const ALL: &'static [Self] = &[Self::Ellipse, Self::Polygon, Self::LinearGradient];

    pub fn display_name(self) -> &'static str {
        match self {
            Self::Ellipse => "⭕ 楕円 (Ellipse)",
            Self::Polygon => "⬠ 多角形 (Polygon)",
            Self::LinearGradient => "🌓 グラデーション (Gradient)",
        }
    }
}

/// トラッキング連動パワーウィンドウ（内側／外側独立グレーディング）
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PowerWindowGrade {
    pub id: Uuid,
    pub name: String,
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default)]
    pub shape: PowerWindowShape,
    /// 正規化中心位置 (0..=1, 0..=1)
    #[serde(default = "default_center_uv")]
    pub center: [f32; 2],
    /// 楕円・多角形半径（正規化 0.02..=1.0）
    #[serde(default = "default_radius_uv")]
    pub radius: [f32; 2],
    /// 回転角（度）
    #[serde(default)]
    pub rotation_deg: f32,
    /// フェザー柔らかさ (0.01..=0.5)
    #[serde(default = "default_softness")]
    pub softness: f32,
    /// `Polygon` 形状用の正規化頂点列（空の場合は 4 角形を自動使用）
    #[serde(default)]
    pub polygon_pts: Vec<[f32; 2]>,
    #[serde(default)]
    pub invert: bool,
    /// トラッキング追従元アイテム ID（設定時は対象アイテムのキーフレーム/位置変位へ自動追従）
    #[serde(default)]
    pub track_source_item_id: Option<ItemId>,
    /// 内側（選択領域）露出 EV (-2.5..=2.5)
    #[serde(default = "default_inside_exp")]
    pub inside_exposure: f32,
    /// 内側彩度倍率 (0.0..=2.5)
    #[serde(default = "default_one_f32")]
    pub inside_saturation: f32,
    /// 内側色温度 (-1.0..=1.0)
    #[serde(default)]
    pub inside_temp: f32,
    /// 外側（背景領域）露出 EV (-2.5..=2.5)
    #[serde(default)]
    pub outside_exposure: f32,
    /// 外側彩度倍率 (0.0..=2.5)
    #[serde(default = "default_one_f32")]
    pub outside_saturation: f32,
}

fn default_center_uv() -> [f32; 2] {
    [0.5, 0.5]
}
fn default_radius_uv() -> [f32; 2] {
    [0.24, 0.28]
}
fn default_softness() -> f32 {
    0.12
}
fn default_inside_exp() -> f32 {
    0.35
}

impl Default for PowerWindowGrade {
    fn default() -> Self {
        Self {
            id: Uuid::new_v4(),
            name: "Subject Spotlight".into(),
            enabled: true,
            shape: PowerWindowShape::Ellipse,
            center: default_center_uv(),
            radius: default_radius_uv(),
            rotation_deg: 0.0,
            softness: default_softness(),
            polygon_pts: vec![[0.3, 0.25], [0.7, 0.25], [0.75, 0.75], [0.25, 0.75]],
            invert: false,
            track_source_item_id: None,
            inside_exposure: default_inside_exp(),
            inside_saturation: 1.08,
            inside_temp: 0.05,
            outside_exposure: -0.35,
            outside_saturation: 0.90,
        }
    }
}

/// 正規化座標 `(u, v)` におけるパワーウィンドウのソフトマスク強度 `0.0..=1.0` を評価する
pub fn evaluate_power_window_mask(
    pw: &PowerWindowGrade,
    u: f32,
    v: f32,
    offset_uv: [f32; 2],
) -> f32 {
    if !pw.enabled {
        return 0.0;
    }
    let cx = pw.center[0] + offset_uv[0];
    let cy = pw.center[1] + offset_uv[1];
    let soft = pw.softness.clamp(0.005, 0.6);
    let (sr, cr) = pw.rotation_deg.to_radians().sin_cos();
    let dx = u - cx;
    let dy = v - cy;
    let lx = dx * cr + dy * sr;
    let ly = -dx * sr + dy * cr;

    let raw = match pw.shape {
        PowerWindowShape::Ellipse => {
            let rx = pw.radius[0].clamp(0.02, 1.5);
            let ry = pw.radius[1].clamp(0.02, 1.5);
            let d = ((lx / rx) * (lx / rx) + (ly / ry) * (ly / ry)).sqrt();
            let edge0 = (1.0 - soft).max(0.0);
            let edge1 = 1.0 + soft;
            1.0 - smoothstep(edge0, edge1, d)
        }
        PowerWindowShape::LinearGradient => {
            // 中心から回転方向（+Y 方向）へグラデーション遷移
            1.0 - smoothstep(-soft, soft, ly)
        }
        PowerWindowShape::Polygon => {
            let pts: &[[f32; 2]] = if pw.polygon_pts.len() >= 3 {
                &pw.polygon_pts
            } else {
                &[[0.3, 0.25], [0.7, 0.25], [0.75, 0.75], [0.25, 0.75]]
            };
            let pu = u - offset_uv[0];
            let pv = v - offset_uv[1];
            let mut inside = false;
            let mut min_dist_sq = f32::INFINITY;
            let n = pts.len();
            for i in 0..n {
                let a = pts[i];
                let b = pts[(i + 1) % n];
                if ((a[1] > pv) != (b[1] > pv))
                    && (pu
                        < (b[0] - a[0]) * (pv - a[1])
                            / ((b[1] - a[1]).abs().max(1e-6) * (b[1] - a[1]).signum())
                            + a[0])
                {
                    inside = !inside;
                }
                let ex = b[0] - a[0];
                let ey = b[1] - a[1];
                let len_sq = (ex * ex + ey * ey).max(1e-8);
                let t = (((pu - a[0]) * ex + (pv - a[1]) * ey) / len_sq).clamp(0.0, 1.0);
                let px = a[0] + ex * t;
                let py = a[1] + ey * t;
                let d2 = (pu - px) * (pu - px) + (pv - py) * (pv - py);
                if d2 < min_dist_sq {
                    min_dist_sq = d2;
                }
            }
            let signed_dist = if inside {
                -min_dist_sq.sqrt()
            } else {
                min_dist_sq.sqrt()
            };
            1.0 - smoothstep(-soft * 0.5, soft * 0.5, signed_dist)
        }
    };
    if pw.invert { 1.0 - raw } else { raw }
}

#[inline]
fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0).max(1e-6)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// 6×6 2D 色度メッシュ（6 色相セクター × 6 彩度リング）カラーワーパー
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ColorWarperGrid {
    #[serde(default)]
    pub enabled: bool,
    /// 各格子点 `[hue_idx 0..6][sat_idx 0..6]` の色相シフト（-60..=60 度）
    #[serde(default = "default_warper_hue")]
    pub hue_offsets_deg: [[f32; 6]; 6],
    /// 各格子点 `[hue_idx 0..6][sat_idx 0..6]` の彩度倍率（0.0..=2.0）
    #[serde(default = "default_warper_sat")]
    pub sat_scales: [[f32; 6]; 6],
}

fn default_warper_hue() -> [[f32; 6]; 6] {
    [[0.0; 6]; 6]
}
fn default_warper_sat() -> [[f32; 6]; 6] {
    [[1.0; 6]; 6]
}

impl Default for ColorWarperGrid {
    fn default() -> Self {
        Self {
            enabled: false,
            hue_offsets_deg: default_warper_hue(),
            sat_scales: default_warper_sat(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ColorWarperPreset {
    Neutral,
    TealOrangeCinema,
    EmeraldSky,
    GoldenAutumn,
}

impl ColorWarperPreset {
    pub const ALL: &'static [Self] = &[
        Self::Neutral,
        Self::TealOrangeCinema,
        Self::EmeraldSky,
        Self::GoldenAutumn,
    ];

    pub fn display_name(self) -> &'static str {
        match self {
            Self::Neutral => "ニュートラル (Reset)",
            Self::TealOrangeCinema => "🎬 Teal & Orange シネマ",
            Self::EmeraldSky => "🌊 エメラルドスカイ ＆ 肌保護",
            Self::GoldenAutumn => "🍁 ゴールデンオータム",
        }
    }
}

impl ColorWarperGrid {
    pub fn from_preset(preset: ColorWarperPreset) -> Self {
        let mut g = Self {
            enabled: preset != ColorWarperPreset::Neutral,
            ..Self::default()
        };
        match preset {
            ColorWarperPreset::Neutral => {}
            ColorWarperPreset::TealOrangeCinema => {
                // 0:Red(0°)->warm orange, 1:Yellow(60°)->golden, 3:Cyan(180°)->teal boost, 4:Blue(240°)->teal shift
                for s in 1..6 {
                    let w = s as f32 / 5.0;
                    g.hue_offsets_deg[0][s] = 12.0 * w;
                    g.sat_scales[0][s] = 1.0 + 0.18 * w;
                    g.hue_offsets_deg[1][s] = -10.0 * w;
                    g.hue_offsets_deg[3][s] = 8.0 * w;
                    g.sat_scales[3][s] = 1.0 + 0.25 * w;
                    g.hue_offsets_deg[4][s] = -24.0 * w;
                    g.sat_scales[4][s] = 1.0 + 0.15 * w;
                }
            }
            ColorWarperPreset::EmeraldSky => {
                for s in 1..6 {
                    let w = s as f32 / 5.0;
                    g.hue_offsets_deg[2][s] = 14.0 * w; // Green -> deep emerald
                    g.sat_scales[2][s] = 1.0 + 0.15 * w;
                    g.hue_offsets_deg[4][s] = -14.0 * w; // Blue -> cyan sky
                    g.sat_scales[4][s] = 1.0 + 0.22 * w;
                }
            }
            ColorWarperPreset::GoldenAutumn => {
                for s in 1..6 {
                    let w = s as f32 / 5.0;
                    g.hue_offsets_deg[2][s] = -32.0 * w; // Green foliage -> warm autumn gold
                    g.sat_scales[1][s] = 1.0 + 0.28 * w;
                    g.sat_scales[4][s] = 1.0 - 0.18 * w;
                }
            }
        }
        g
    }

    /// 任意の色相 `hue_deg` (0..360) と彩度 `sat` (0..1) に対する `(色相シフト度, 彩度倍率)` を双線形・周期補間で取得する
    #[inline]
    pub fn sample_warp(&self, hue_deg: f32, sat: f32) -> (f32, f32) {
        if !self.enabled {
            return (0.0, 1.0);
        }
        let h_norm = hue_deg.rem_euclid(360.0) / 60.0; // 0..6
        let h0 = (h_norm.floor() as usize) % 6;
        let h1 = (h0 + 1) % 6;
        let fh = h_norm - h_norm.floor();

        let s_norm = sat.clamp(0.0, 1.0) * 5.0; // 0..5
        let s0 = (s_norm.floor() as usize).min(4);
        let s1 = s0 + 1;
        let fs = (s_norm - s0 as f32).clamp(0.0, 1.0);

        let bilerp = |grid: &[[f32; 6]; 6]| -> f32 {
            let v00 = grid[h0][s0];
            let v10 = grid[h1][s0];
            let v01 = grid[h0][s1];
            let v11 = grid[h1][s1];
            let a = v00 + (v10 - v00) * fh;
            let b = v01 + (v11 - v01) * fh;
            a + (b - a) * fs
        };

        (
            bilerp(&self.hue_offsets_deg),
            bilerp(&self.sat_scales).clamp(0.0, 2.5),
        )
    }
}

/// 銀塩フィルムプリント物理エミュレーションストック
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FilmPrintStock {
    #[default]
    Off,
    Kodak2383D65,
    Kodak2383D55,
    Fuji3513D65,
}

impl FilmPrintStock {
    pub const ALL: &'static [Self] = &[
        Self::Off,
        Self::Kodak2383D65,
        Self::Kodak2383D55,
        Self::Fuji3513D65,
    ];

    pub fn display_name(self) -> &'static str {
        match self {
            Self::Off => "オフ",
            Self::Kodak2383D65 => "🎞 Kodak 2383 (D65 Cinema)",
            Self::Kodak2383D55 => "🎞 Kodak 2383 (D55 Warm)",
            Self::Fuji3513D65 => "🎞 Fuji 3513 (D65 Cool Emerald)",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct FilmPrintConfig {
    #[serde(default)]
    pub stock: FilmPrintStock,
    #[serde(default = "default_film_strength")]
    pub strength: f32,
    #[serde(default = "default_one_f32")]
    pub density_contrast: f32,
    #[serde(default)]
    pub warmth: f32,
}

fn default_film_strength() -> f32 {
    0.85
}

impl Default for FilmPrintConfig {
    fn default() -> Self {
        Self {
            stock: FilmPrintStock::Off,
            strength: default_film_strength(),
            density_contrast: 1.0,
            warmth: 0.0,
        }
    }
}

/// H&D 特性曲線（Toe/Shoulder 濃度カーブ）＋CMY 色素クロストークによる Kodak 2383 / Fuji 3513 プリント変換
#[inline]
pub fn apply_film_print_stock_rgb(srgb: [f32; 3], cfg: &FilmPrintConfig) -> [f32; 3] {
    if cfg.stock == FilmPrintStock::Off || cfg.strength <= 1e-4 {
        return srgb;
    }
    let contrast = cfg.density_contrast.clamp(0.5, 1.8);
    // 1. S字銀塩濃度カーブ（黒浮き防止 Toe + ハイライト保護 Shoulder）
    let hd_curve = |x: f32, toe: f32, shoulder: f32| -> f32 {
        let c = x.clamp(0.0, 1.0);
        let centered = (c - 0.5) * contrast * 1.18 + 0.5;
        let s = centered.clamp(0.0, 1.0);
        // 滑らかな H&D 応答
        let smooth = s * s * (3.0 - 2.0 * s);
        let blended = s * 0.55 + smooth * 0.45;
        (toe + blended * (shoulder - toe)).clamp(0.0, 1.0)
    };

    let (r0, g0, b0) = match cfg.stock {
        FilmPrintStock::Kodak2383D65 => (
            hd_curve(srgb[0], 0.015, 0.985),
            hd_curve(srgb[1], 0.018, 0.975),
            hd_curve(srgb[2], 0.028, 0.935),
        ),
        FilmPrintStock::Kodak2383D55 => (
            hd_curve(srgb[0] * 1.04, 0.014, 0.990),
            hd_curve(srgb[1] * 1.01, 0.016, 0.968),
            hd_curve(srgb[2] * 0.94, 0.022, 0.905),
        ),
        FilmPrintStock::Fuji3513D65 => (
            hd_curve(srgb[0] * 0.98, 0.012, 0.978),
            hd_curve(srgb[1] * 1.03, 0.020, 0.988),
            hd_curve(srgb[2] * 1.02, 0.024, 0.965),
        ),
        FilmPrintStock::Off => (srgb[0], srgb[1], srgb[2]),
    };

    // 2. プリント色素クロストーク行列（Kodak 2383 の深紅・ティールシャドウ / Fuji 3513 のエメラルド）
    let (mut pr, pg, mut pb) = match cfg.stock {
        FilmPrintStock::Kodak2383D65 | FilmPrintStock::Kodak2383D55 => (
            (1.06 * r0 - 0.04 * g0 - 0.02 * b0).clamp(0.0, 1.0),
            (-0.02 * r0 + 1.03 * g0 - 0.01 * b0).clamp(0.0, 1.0),
            (-0.03 * r0 + 0.06 * g0 + 0.97 * b0).clamp(0.0, 1.0),
        ),
        FilmPrintStock::Fuji3513D65 => (
            (1.02 * r0 - 0.03 * g0 + 0.01 * b0).clamp(0.0, 1.0),
            (-0.01 * r0 + 1.05 * g0 - 0.02 * b0).clamp(0.0, 1.0),
            (-0.02 * r0 + 0.05 * g0 + 0.99 * b0).clamp(0.0, 1.0),
        ),
        FilmPrintStock::Off => (r0, g0, b0),
    };

    // 3. 暖色トリム
    let w = cfg.warmth.clamp(-0.5, 0.5);
    pr = (pr + w * 0.08).clamp(0.0, 1.0);
    pb = (pb - w * 0.08).clamp(0.0, 1.0);

    let k = cfg.strength.clamp(0.0, 1.0);
    [
        srgb[0] + (pr - srgb[0]) * k,
        srgb[1] + (pg - srgb[1]) * k,
        srgb[2] + (pb - srgb[2]) * k,
    ]
}

/// v12.0 #66: プロ・カラリスト統合設定（シーン単位）
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ProColoristConfig {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub power_windows: Vec<PowerWindowGrade>,
    #[serde(default)]
    pub color_warper: ColorWarperGrid,
    #[serde(default)]
    pub film_print: FilmPrintConfig,
}

// ============================================================================
// #67: 統合プロ DAW ミキサー（8 バンド視覚 EQ・Phase Vocoder・サイドチェイン・STEM/AAF）
// ============================================================================

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EqFilterType {
    LowCut,
    LowShelf,
    #[default]
    Bell,
    HighShelf,
    HighCut,
}

impl EqFilterType {
    pub const ALL: &'static [Self] = &[
        Self::LowCut,
        Self::LowShelf,
        Self::Bell,
        Self::HighShelf,
        Self::HighCut,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::LowCut => "Low Cut",
            Self::LowShelf => "Low Shelf",
            Self::Bell => "Bell",
            Self::HighShelf => "High Shelf",
            Self::HighCut => "High Cut",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ParametricEqBand {
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default)]
    pub filter_type: EqFilterType,
    pub freq_hz: f32,
    pub gain_db: f32,
    pub q: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ParametricEq8Config {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default = "default_eq8_bands")]
    pub bands: [ParametricEqBand; 8],
}

fn default_eq8_bands() -> [ParametricEqBand; 8] {
    [
        ParametricEqBand {
            enabled: false,
            filter_type: EqFilterType::LowCut,
            freq_hz: 60.0,
            gain_db: 0.0,
            q: 0.707,
        },
        ParametricEqBand {
            enabled: true,
            filter_type: EqFilterType::LowShelf,
            freq_hz: 110.0,
            gain_db: 0.0,
            q: 0.707,
        },
        ParametricEqBand {
            enabled: true,
            filter_type: EqFilterType::Bell,
            freq_hz: 260.0,
            gain_db: 0.0,
            q: 1.2,
        },
        ParametricEqBand {
            enabled: true,
            filter_type: EqFilterType::Bell,
            freq_hz: 650.0,
            gain_db: 0.0,
            q: 1.2,
        },
        ParametricEqBand {
            enabled: true,
            filter_type: EqFilterType::Bell,
            freq_hz: 1600.0,
            gain_db: 0.0,
            q: 1.2,
        },
        ParametricEqBand {
            enabled: true,
            filter_type: EqFilterType::Bell,
            freq_hz: 3800.0,
            gain_db: 0.0,
            q: 1.2,
        },
        ParametricEqBand {
            enabled: true,
            filter_type: EqFilterType::Bell,
            freq_hz: 8000.0,
            gain_db: 0.0,
            q: 1.2,
        },
        ParametricEqBand {
            enabled: true,
            filter_type: EqFilterType::HighShelf,
            freq_hz: 13000.0,
            gain_db: 0.0,
            q: 0.707,
        },
    ]
}

impl Default for ParametricEq8Config {
    fn default() -> Self {
        Self {
            enabled: false,
            bands: default_eq8_bands(),
        }
    }
}

/// RBJ Audio EQ Cookbook に基づく正規化 2 次 IIR 係数 `(b0, b1, b2, a1, a2)`
pub fn compute_rbj_biquad_coeffs(
    band: &ParametricEqBand,
    sample_rate: f32,
) -> (f64, f64, f64, f64, f64) {
    let sr = f64::from(sample_rate.max(8000.0));
    let f0 = f64::from(band.freq_hz.clamp(20.0, sample_rate * 0.45));
    let q = f64::from(band.q.clamp(0.15, 18.0));
    let gain_db = f64::from(band.gain_db.clamp(-24.0, 24.0));
    let w0 = 2.0 * std::f64::consts::PI * f0 / sr;
    let cos_w0 = w0.cos();
    let sin_w0 = w0.sin();
    let alpha = sin_w0 / (2.0 * q);
    let a = 10.0_f64.powf(gain_db / 40.0);

    let (b0, b1, b2, a0, a1, a2) = match band.filter_type {
        EqFilterType::LowCut => (
            (1.0 + cos_w0) * 0.5,
            -(1.0 + cos_w0),
            (1.0 + cos_w0) * 0.5,
            1.0 + alpha,
            -2.0 * cos_w0,
            1.0 - alpha,
        ),
        EqFilterType::HighCut => (
            (1.0 - cos_w0) * 0.5,
            1.0 - cos_w0,
            (1.0 - cos_w0) * 0.5,
            1.0 + alpha,
            -2.0 * cos_w0,
            1.0 - alpha,
        ),
        EqFilterType::Bell => (
            1.0 + alpha * a,
            -2.0 * cos_w0,
            1.0 - alpha * a,
            1.0 + alpha / a,
            -2.0 * cos_w0,
            1.0 - alpha / a,
        ),
        EqFilterType::LowShelf => {
            let two_sqrt_a_alpha = 2.0 * a.sqrt() * alpha;
            (
                a * ((a + 1.0) - (a - 1.0) * cos_w0 + two_sqrt_a_alpha),
                2.0 * a * ((a - 1.0) - (a + 1.0) * cos_w0),
                a * ((a + 1.0) - (a - 1.0) * cos_w0 - two_sqrt_a_alpha),
                (a + 1.0) + (a - 1.0) * cos_w0 + two_sqrt_a_alpha,
                -2.0 * ((a - 1.0) + (a + 1.0) * cos_w0),
                (a + 1.0) + (a - 1.0) * cos_w0 - two_sqrt_a_alpha,
            )
        }
        EqFilterType::HighShelf => {
            let two_sqrt_a_alpha = 2.0 * a.sqrt() * alpha;
            (
                a * ((a + 1.0) + (a - 1.0) * cos_w0 + two_sqrt_a_alpha),
                -2.0 * a * ((a - 1.0) + (a + 1.0) * cos_w0),
                a * ((a + 1.0) + (a - 1.0) * cos_w0 - two_sqrt_a_alpha),
                (a + 1.0) - (a - 1.0) * cos_w0 + two_sqrt_a_alpha,
                2.0 * ((a - 1.0) - (a + 1.0) * cos_w0),
                (a + 1.0) - (a - 1.0) * cos_w0 - two_sqrt_a_alpha,
            )
        }
    };
    let inv_a0 = 1.0 / a0.abs().max(1e-12) * a0.signum();
    (
        b0 * inv_a0,
        b1 * inv_a0,
        b2 * inv_a0,
        a1 * inv_a0,
        a2 * inv_a0,
    )
}

/// 8 バンドパラメトリック EQ の合成周波数応答 `|H(e^{jω})|`（dB）を任意の周波数配列で厳密評価する
pub fn compute_eq_frequency_response_db(
    cfg: &ParametricEq8Config,
    sample_rate: f32,
    freqs_hz: &[f32],
) -> Vec<f32> {
    if !cfg.enabled {
        return vec![0.0; freqs_hz.len()];
    }
    let sr = f64::from(sample_rate.max(8000.0));
    let coeffs: Vec<(f64, f64, f64, f64, f64)> = cfg
        .bands
        .iter()
        .filter(|b| b.enabled)
        .map(|b| compute_rbj_biquad_coeffs(b, sample_rate))
        .collect();

    freqs_hz
        .iter()
        .map(|&f| {
            let w = 2.0 * std::f64::consts::PI * f64::from(f.clamp(10.0, sample_rate * 0.49)) / sr;
            let cw = w.cos();
            let sw = w.sin();
            let c2w = (2.0 * w).cos();
            let s2w = (2.0 * w).sin();
            let mut total_db = 0.0f64;
            for &(b0, b1, b2, a1, a2) in &coeffs {
                let nr = b0 + b1 * cw + b2 * c2w;
                let ni = -(b1 * sw + b2 * s2w);
                let dr = 1.0 + a1 * cw + a2 * c2w;
                let di = -(a1 * sw + a2 * s2w);
                let mag_sq = (nr * nr + ni * ni) / (dr * dr + di * di).max(1e-18);
                total_db += 10.0 * mag_sq.max(1e-12).log10();
            }
            total_db.clamp(-48.0, 36.0) as f32
        })
        .collect()
}

/// STFT 位相ボコーダー（Phase Vocoder）タイムストレッチ＆ピッチシフト設定
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PhaseVocoderConfig {
    #[serde(default)]
    pub enabled: bool,
    /// 時間伸縮率 (0.5 = 2倍速, 1.0 = 等倍, 2.0 = 0.5倍速・ピッチ維持)
    #[serde(default = "default_one_f32")]
    pub time_stretch_ratio: f32,
    /// ピッチシフト量（半音 -12.0..=+12.0）
    #[serde(default)]
    pub pitch_shift_semitones: f32,
    /// フォルマント保護（声質維持）を有効化
    #[serde(default = "default_true")]
    pub preserve_formants: bool,
    /// FFT ウィンドウサイズ（512 / 1024 / 2048）
    #[serde(default = "default_fft_size")]
    pub fft_size: usize,
}

fn default_fft_size() -> usize {
    1024
}

impl Default for PhaseVocoderConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            time_stretch_ratio: 1.0,
            pitch_shift_semitones: 0.0,
            preserve_formants: true,
            fft_size: default_fft_size(),
        }
    }
}

/// サイドチェイン対応コンプレッサー設定
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SidechainCompConfig {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub source_layer_index: usize,
    #[serde(default = "default_target_audio_layer")]
    pub target_layer_index: usize,
    #[serde(default = "default_sc_thresh")]
    pub threshold_db: f32,
    #[serde(default = "default_sc_ratio")]
    pub ratio: f32,
    #[serde(default = "default_sc_attack")]
    pub attack_ms: f32,
    #[serde(default = "default_sc_release")]
    pub release_ms: f32,
    #[serde(default = "default_sc_knee")]
    pub knee_db: f32,
}

fn default_target_audio_layer() -> usize {
    3
}
fn default_sc_thresh() -> f32 {
    -20.0
}
fn default_sc_ratio() -> f32 {
    4.0
}
fn default_sc_attack() -> f32 {
    10.0
}
fn default_sc_release() -> f32 {
    140.0
}
fn default_sc_knee() -> f32 {
    6.0
}

impl Default for SidechainCompConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            source_layer_index: 0,
            target_layer_index: default_target_audio_layer(),
            threshold_db: default_sc_thresh(),
            ratio: default_sc_ratio(),
            attack_ms: default_sc_attack(),
            release_ms: default_sc_release(),
            knee_db: default_sc_knee(),
        }
    }
}

/// v12.0 #67: 統合プロ DAW ミキサー設定（シーン単位）
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ProDawConfig {
    #[serde(default)]
    pub eq8: ParametricEq8Config,
    #[serde(default)]
    pub phase_vocoder: PhaseVocoderConfig,
    #[serde(default)]
    pub sidechain_comp: SidechainCompConfig,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AafClipRef {
    pub item_id: ItemId,
    pub name: String,
    pub start_sec: f64,
    pub duration_sec: f64,
    pub source_offset_sec: f64,
    pub asset_path: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AafTrackManifest {
    pub layer_index: usize,
    pub track_name: String,
    pub volume: f32,
    pub muted: bool,
    pub stem_wav_filename: String,
    pub clips: Vec<AafClipRef>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AafStemPackageManifest {
    pub format: String,
    pub project_name: String,
    pub scene_name: String,
    pub sample_rate: u32,
    pub fps: f64,
    pub total_duration_sec: f64,
    pub pro_daw: ProDawConfig,
    pub tracks: Vec<AafTrackManifest>,
}

/// Pro Tools / Audition 互換のマルチトラック STEM ＋ AAF 相当マニフェスト構造を構築する
pub fn build_aaf_stem_manifest(
    project: &Project,
    scene_id: SceneId,
) -> Result<AafStemPackageManifest, String> {
    let scene = project
        .scene(scene_id)
        .ok_or_else(|| "scene not found".to_string())?;
    let mut tracks = Vec::new();
    for (idx, layer) in scene.layers.iter().enumerate() {
        let mut clips = Vec::new();
        for item in &layer.items {
            match &item.kind {
                ItemKind::Audio {
                    asset_id,
                    source_offset,
                    ..
                }
                | ItemKind::Video {
                    asset_id,
                    source_offset,
                    ..
                } => {
                    let path = project.asset(*asset_id).and_then(|a| {
                        a.relative_path
                            .as_ref()
                            .or(a.fallback_absolute_path.as_ref())
                            .map(|p| p.to_string_lossy().to_string())
                    });
                    clips.push(AafClipRef {
                        item_id: item.id,
                        name: item.name.clone(),
                        start_sec: item.start.as_seconds(),
                        duration_sec: item.duration.as_seconds(),
                        source_offset_sec: source_offset.as_seconds(),
                        asset_path: path,
                    });
                }
                _ => {}
            }
        }
        let safe_slug: String = layer
            .name
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
            .collect();
        tracks.push(AafTrackManifest {
            layer_index: idx,
            track_name: layer.name.clone(),
            volume: layer.volume,
            muted: layer.muted,
            stem_wav_filename: format!("stem_{idx:02}_{safe_slug}.wav"),
            clips,
        });
    }

    Ok(AafStemPackageManifest {
        format: "AAF-Interchange-JSON/1.2".into(),
        project_name: project.name.clone(),
        scene_name: scene.name.clone(),
        sample_rate: project.settings.audio_sample_rate,
        fps: scene.fps.as_f64(),
        total_duration_sec: scene.total_duration().as_seconds(),
        pro_daw: scene.pro_daw.clone(),
        tracks,
    })
}

pub fn build_aaf_stem_manifest_json(
    project: &Project,
    scene_id: SceneId,
) -> Result<String, String> {
    let manifest = build_aaf_stem_manifest(project, scene_id)?;
    serde_json::to_string_pretty(&manifest).map_err(|e| format!("AAF JSON serialize failed: {e}"))
}

pub fn build_aaf_stem_manifest_xml(project: &Project, scene_id: SceneId) -> Result<String, String> {
    let m = build_aaf_stem_manifest(project, scene_id)?;
    let mut xml = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<AafComposition name=\"{}\" sampleRate=\"{}\" fps=\"{:.3}\" durationSec=\"{:.3}\">\n",
        m.scene_name.replace('&', "&amp;").replace('"', "&quot;"),
        m.sample_rate,
        m.fps,
        m.total_duration_sec
    );
    for tr in &m.tracks {
        xml.push_str(&format!(
            "  <AudioTrack index=\"{}\" name=\"{}\" volume=\"{:.3}\" muted=\"{}\" stemWav=\"{}\">\n",
            tr.layer_index,
            tr.track_name.replace('&', "&amp;").replace('"', "&quot;"),
            tr.volume,
            tr.muted,
            tr.stem_wav_filename
        ));
        for c in &tr.clips {
            xml.push_str(&format!(
                "    <Clip name=\"{}\" startSec=\"{:.4}\" durationSec=\"{:.4}\" sourceOffsetSec=\"{:.4}\"/>\n",
                c.name.replace('&', "&amp;").replace('"', "&quot;"),
                c.start_sec,
                c.duration_sec,
                c.source_offset_sec
            ));
        }
        xml.push_str("  </AudioTrack>\n");
    }
    xml.push_str("</AafComposition>\n");
    Ok(xml)
}

// ============================================================================
// #68: 高度タイポグラフィ ＆ モーショングラフィックス 2.0（縦書き/ルビ・禁則・リピーター）
// ============================================================================

/// ルビ＆縦中横トークン（`<rb>漢字<rt>かんじ</rt></rb>` / `｜漢字《かんじ》` / 2桁数字自動縦中横）
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VerticalRubyToken {
    pub base: String,
    pub ruby: Option<String>,
    pub is_tatechuyoko: bool,
    pub is_newline: bool,
}

/// `<rb>漢字<rt>かんじ</rt></rb>` および青空文庫形式 `｜漢字《かんじ》` を解析してトークン列へ展開する
pub fn parse_ruby_markup(input: &str, tatechuyoko_enabled: bool) -> Vec<VerticalRubyToken> {
    let mut tokens = Vec::new();
    let chars: Vec<char> = input.chars().collect();
    let mut i = 0usize;

    while i < chars.len() {
        if chars[i] == '\n' {
            tokens.push(VerticalRubyToken {
                base: String::new(),
                ruby: None,
                is_tatechuyoko: false,
                is_newline: true,
            });
            i += 1;
            continue;
        }
        // HTML 風 <rb>親<rt>ルビ</rt></rb>
        if starts_with_chars(&chars[i..], &['<', 'r', 'b', '>'])
            && let Some((base, ruby, consumed)) = parse_html_ruby_tag(&chars[i..])
        {
            tokens.push(VerticalRubyToken {
                base,
                ruby: Some(ruby),
                is_tatechuyoko: false,
                is_newline: false,
            });
            i += consumed;
            continue;
        }
        // 青空文庫風 ｜親《ルビ》 or |親《ルビ》
        if (chars[i] == '｜' || chars[i] == '|')
            && let Some((base, ruby, consumed)) = parse_aozora_ruby(&chars[i..])
        {
            tokens.push(VerticalRubyToken {
                base,
                ruby: Some(ruby),
                is_tatechuyoko: false,
                is_newline: false,
            });
            i += consumed;
            continue;
        }
        // 自動縦中横（2桁の連続 ASCII 数字、例: "20", "12" — 3桁以上は縦並べ）
        if tatechuyoko_enabled && chars[i].is_ascii_digit() {
            let mut j = i;
            while j < chars.len() && chars[j].is_ascii_digit() {
                j += 1;
            }
            let digit_len = j - i;
            if digit_len == 2 {
                let s: String = chars[i..j].iter().collect();
                tokens.push(VerticalRubyToken {
                    base: s,
                    ruby: None,
                    is_tatechuyoko: true,
                    is_newline: false,
                });
                i = j;
                continue;
            }
        }

        tokens.push(VerticalRubyToken {
            base: chars[i].to_string(),
            ruby: None,
            is_tatechuyoko: false,
            is_newline: false,
        });
        i += 1;
    }
    tokens
}

fn starts_with_chars(slice: &[char], pat: &[char]) -> bool {
    slice.len() >= pat.len() && &slice[..pat.len()] == pat
}

fn parse_html_ruby_tag(slice: &[char]) -> Option<(String, String, usize)> {
    let s: String = slice.iter().collect();
    let rest = s.strip_prefix("<rb>")?;
    let rt_pos = rest.find("<rt>")?;
    let base = rest[..rt_pos].to_string();
    let after_rt = &rest[rt_pos + 4..];
    let rt_end = after_rt.find("</rt></rb>")?;
    let ruby = after_rt[..rt_end].to_string();
    let consumed_bytes = 4 + rt_pos + 4 + rt_end + 10;
    let consumed_chars = s[..consumed_bytes].chars().count();
    if base.is_empty() {
        return None;
    }
    Some((base, ruby, consumed_chars))
}

fn parse_aozora_ruby(slice: &[char]) -> Option<(String, String, usize)> {
    let s: String = slice.iter().collect();
    let mut it = s.chars();
    let first = it.next()?;
    let rest = &s[first.len_utf8()..];
    let open = rest.find('《')?;
    let base = rest[..open].to_string();
    let after_open = &rest[open + '《'.len_utf8()..];
    let close = after_open.find('》')?;
    let ruby = after_open[..close].to_string();
    if base.is_empty() || base.contains('\n') {
        return None;
    }
    let consumed_bytes = first.len_utf8() + open + '《'.len_utf8() + close + '》'.len_utf8();
    Some((base, ruby, s[..consumed_bytes].chars().count()))
}

/// JIS X 4051 行頭禁則文字（行の先頭に置いてはならない約物・小書き仮名）
#[inline]
pub fn is_kinsoku_line_start_prohibited(ch: char) -> bool {
    matches!(
        ch,
        '、' | '。'
            | '，'
            | '．'
            | '！'
            | '？'
            | '）'
            | '」'
            | '』'
            | '】'
            | '〉'
            | '》'
            | '〕'
            | 'ー'
            | 'ぁ'
            | 'ぃ'
            | 'ぅ'
            | 'ぇ'
            | 'ぉ'
            | 'っ'
            | 'ゃ'
            | 'ゅ'
            | 'ょ'
            | 'ァ'
            | 'ィ'
            | 'ゥ'
            | 'ェ'
            | 'ォ'
            | 'ッ'
            | 'ャ'
            | 'ュ'
            | 'ョ'
            | ','
            | '.'
            | '!'
            | '?'
            | ')'
    )
}

/// JIS X 4051 行末禁則文字（行の末尾に孤立させてはならない開き括弧）
#[inline]
pub fn is_kinsoku_line_end_prohibited(ch: char) -> bool {
    matches!(
        ch,
        '（' | '「' | '『' | '【' | '〈' | '《' | '〔' | '(' | '['
    )
}

/// 縦書き時に時計回り 90° 回転すべき約物・長音符・括弧類
#[inline]
pub fn needs_vertical_glyph_rotation(ch: char) -> bool {
    matches!(
        ch,
        'ー' | '－'
            | '—'
            | '―'
            | '〜'
            | '～'
            | '（'
            | '）'
            | '「'
            | '」'
            | '『'
            | '』'
            | '【'
            | '】'
            | '〈'
            | '〉'
            | '《'
            | '》'
            | '〔'
            | '〕'
            | '…'
            | '‥'
            | '：'
            | '；'
            | '('
            | ')'
            | '['
            | ']'
            | '-'
    )
}

/// v12.0 #68: 縦書き・ルビ・縦中横・JIS 禁則処理設定（`TimelineItem::vertical_typography`）
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VerticalTypographyConfig {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default = "default_true")]
    pub tatechuyoko_enabled: bool,
    #[serde(default = "default_ruby_scale")]
    pub ruby_scale: f32,
    #[serde(default = "default_ruby_offset")]
    pub ruby_offset_em: f32,
    #[serde(default = "default_char_spacing")]
    pub char_spacing_em: f32,
    #[serde(default = "default_col_spacing")]
    pub column_spacing_em: f32,
    #[serde(default = "default_max_chars_col")]
    pub max_chars_per_column: usize,
    #[serde(default = "default_true")]
    pub kinsoku_enabled: bool,
    #[serde(default = "default_true")]
    pub rotate_punctuation: bool,
}

fn default_ruby_scale() -> f32 {
    0.45
}
fn default_ruby_offset() -> f32 {
    0.66
}
fn default_char_spacing() -> f32 {
    1.08
}
fn default_col_spacing() -> f32 {
    1.65
}
fn default_max_chars_col() -> usize {
    14
}

impl Default for VerticalTypographyConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            tatechuyoko_enabled: true,
            ruby_scale: default_ruby_scale(),
            ruby_offset_em: default_ruby_offset(),
            char_spacing_em: default_char_spacing(),
            column_spacing_em: default_col_spacing(),
            max_chars_per_column: default_max_chars_col(),
            kinsoku_enabled: true,
            rotate_punctuation: true,
        }
    }
}

/// 縦書き組版済みグリフ 1 個の配置情報
#[derive(Debug, Clone, PartialEq)]
pub struct VerticalGlyphPlacement {
    pub text: String,
    pub x: f32,
    pub y: f32,
    pub font_size: f32,
    pub rotate_90_cw: bool,
    pub is_ruby: bool,
    pub column_index: usize,
}

/// 右→左の縦書き列レイアウト＋JIS 禁則処理＋縦中横＋ルビ右側自動配置を計算し、`(配置列, 総幅, 総高さ)` を返す
pub fn layout_vertical_ruby_columns(
    input: &str,
    font_size: f32,
    cfg: &VerticalTypographyConfig,
) -> (Vec<VerticalGlyphPlacement>, f32, f32) {
    let fs = font_size.clamp(8.0, 320.0);
    let max_rows = cfg.max_chars_per_column.clamp(3, 64);
    let row_step = fs * cfg.char_spacing_em.clamp(0.8, 2.2);
    let col_step = fs * cfg.column_spacing_em.clamp(1.1, 3.2);
    let ruby_fs = (fs * cfg.ruby_scale.clamp(0.30, 0.65)).max(6.0);
    let ruby_dx = fs * cfg.ruby_offset_em.clamp(0.45, 1.1);

    let tokens = parse_ruby_markup(input, cfg.tatechuyoko_enabled);
    // トークンを縦列（右から左）へ割り付け（JIS 行頭/行末禁則対応）
    let mut columns: Vec<Vec<VerticalRubyToken>> = vec![Vec::new()];
    let mut cur_units = 0usize;

    for tok in tokens {
        if tok.is_newline {
            columns.push(Vec::new());
            cur_units = 0;
            continue;
        }
        let tok_units = if tok.is_tatechuyoko {
            1
        } else {
            tok.base.chars().count().max(1)
        };
        let first_ch = tok.base.chars().next().unwrap_or(' ');

        // 行末禁則: 開き括弧がちょうど列の最終文字になるなら次列へ押し出す
        if cfg.kinsoku_enabled
            && cur_units > 0
            && cur_units + tok_units == max_rows
            && is_kinsoku_line_end_prohibited(first_ch)
        {
            columns.push(Vec::new());
            cur_units = 0;
        }

        // 列長超過時の折り返し（行頭禁則文字はぶら下げで現列末尾に収める）
        if cur_units > 0 && cur_units + tok_units > max_rows {
            if cfg.kinsoku_enabled && tok_units == 1 && is_kinsoku_line_start_prohibited(first_ch) {
                // ぶら下げ処理: 現列の末尾に配置
            } else {
                columns.push(Vec::new());
                cur_units = 0;
            }
        }

        if let Some(col) = columns.last_mut() {
            col.push(tok);
            cur_units += tok_units;
        }
    }

    let col_count = columns.len().max(1);
    let margin = fs * 0.75;
    let total_w = margin * 2.0 + (col_count as f32 - 1.0) * col_step + fs + ruby_dx + ruby_fs;
    let mut max_y = margin + row_step;
    let mut out = Vec::new();

    for (col_idx, col) in columns.iter().enumerate() {
        // 日本語縦書きは右列 (col_idx = 0) から左へ進む
        let col_x = margin + ((col_count - 1 - col_idx) as f32) * col_step;
        let mut cursor_y = margin;

        for tok in col {
            if tok.is_tatechuyoko {
                out.push(VerticalGlyphPlacement {
                    text: tok.base.clone(),
                    x: col_x,
                    y: cursor_y,
                    font_size: fs * 0.82,
                    rotate_90_cw: false,
                    is_ruby: false,
                    column_index: col_idx,
                });
                cursor_y += row_step;
            } else {
                let base_start_y = cursor_y;
                let base_chars: Vec<char> = tok.base.chars().collect();
                for &ch in &base_chars {
                    out.push(VerticalGlyphPlacement {
                        text: ch.to_string(),
                        x: col_x,
                        y: cursor_y,
                        font_size: fs,
                        rotate_90_cw: cfg.rotate_punctuation && needs_vertical_glyph_rotation(ch),
                        is_ruby: false,
                        column_index: col_idx,
                    });
                    cursor_y += row_step;
                }
                if let Some(ref ruby_str) = tok.ruby {
                    let rchars: Vec<char> = ruby_str.chars().collect();
                    if !rchars.is_empty() {
                        let base_span = (cursor_y - base_start_y).max(row_step);
                        let ruby_step = (ruby_fs * 1.05).min(base_span / rchars.len() as f32);
                        let ruby_total_h = ruby_step * rchars.len() as f32;
                        let ruby_y0 = base_start_y + (base_span - ruby_total_h) * 0.5;
                        for (ri, &rch) in rchars.iter().enumerate() {
                            out.push(VerticalGlyphPlacement {
                                text: rch.to_string(),
                                x: col_x + ruby_dx,
                                y: ruby_y0 + ri as f32 * ruby_step,
                                font_size: ruby_fs,
                                rotate_90_cw: cfg.rotate_punctuation
                                    && needs_vertical_glyph_rotation(rch),
                                is_ruby: true,
                                column_index: col_idx,
                            });
                        }
                    }
                }
            }
            if cursor_y > max_y {
                max_y = cursor_y;
            }
        }
    }

    (out, total_w.max(fs * 2.0), (max_y + margin).max(fs * 2.0))
}

/// `VectorShape` 向けプロシージャル幾何学リピーター配置パターン
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RepeaterPattern {
    Linear,
    #[default]
    Radial,
    Grid,
    Spiral,
}

impl RepeaterPattern {
    pub const ALL: &'static [Self] = &[Self::Linear, Self::Radial, Self::Grid, Self::Spiral];

    pub fn display_name(self) -> &'static str {
        match self {
            Self::Linear => "➡ リニア (Linear)",
            Self::Radial => "✳ 放射状 (Radial)",
            Self::Grid => "▦ グリッド (Grid)",
            Self::Spiral => "🌀 螺旋 (Spiral)",
        }
    }
}

/// v12.0 #68: `VectorShape` プロシージャル幾何学リピーター設定
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ShapeRepeaterConfig {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub pattern: RepeaterPattern,
    /// コピー総数 (1..=48)
    #[serde(default = "default_rep_copies")]
    pub copies: u32,
    #[serde(default = "default_rep_off_x")]
    pub offset_x: f32,
    #[serde(default)]
    pub offset_y: f32,
    /// Radial / Spiral 用の基本半径 (px)
    #[serde(default = "default_rep_radius")]
    pub radius_px: f32,
    /// Grid 用の列数
    #[serde(default = "default_rep_grid_cols")]
    pub grid_cols: u32,
    #[serde(default = "default_rep_rot_step")]
    pub rotation_step_deg: f32,
    /// コピーごとのスケール減衰 (0.5..=1.2, 1.0 で等倍)
    #[serde(default = "default_rep_scale_decay")]
    pub scale_decay: f32,
    /// コピーごとの不透明度減衰 (0.5..=1.0)
    #[serde(default = "default_rep_opacity_decay")]
    pub opacity_decay: f32,
    /// コピーごとの遅延出現アニメ（秒）
    #[serde(default = "default_rep_delay")]
    pub delay_sec_per_copy: f32,
    /// Spiral 時の 1 コピーあたり半径増分 (px)
    #[serde(default = "default_rep_spiral_growth")]
    pub spiral_growth_px: f32,
}

fn default_rep_copies() -> u32 {
    8
}
fn default_rep_off_x() -> f32 {
    48.0
}
fn default_rep_radius() -> f32 {
    90.0
}
fn default_rep_grid_cols() -> u32 {
    4
}
fn default_rep_rot_step() -> f32 {
    15.0
}
fn default_rep_scale_decay() -> f32 {
    0.94
}
fn default_rep_opacity_decay() -> f32 {
    0.92
}
fn default_rep_delay() -> f32 {
    0.06
}
fn default_rep_spiral_growth() -> f32 {
    14.0
}

impl Default for ShapeRepeaterConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            pattern: RepeaterPattern::Radial,
            copies: default_rep_copies(),
            offset_x: default_rep_off_x(),
            offset_y: 0.0,
            radius_px: default_rep_radius(),
            grid_cols: default_rep_grid_cols(),
            rotation_step_deg: default_rep_rot_step(),
            scale_decay: default_rep_scale_decay(),
            opacity_decay: default_rep_opacity_decay(),
            delay_sec_per_copy: default_rep_delay(),
            spiral_growth_px: default_rep_spiral_growth(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RepeaterInstanceTransform {
    pub index: u32,
    pub dx: f32,
    pub dy: f32,
    pub rotation_deg: f32,
    pub scale: f32,
    pub opacity: f32,
}

/// 指定ローカル時刻におけるシェイプリピーター全コピーの変換行列パラメータを評価する
pub fn evaluate_shape_repeater_instances(
    cfg: &ShapeRepeaterConfig,
    local_time_sec: f32,
) -> Vec<RepeaterInstanceTransform> {
    let n = cfg.copies.clamp(1, 48);
    let cols = cfg.grid_cols.clamp(1, 16);
    let delay = cfg.delay_sec_per_copy.clamp(0.0, 2.0);
    let t = local_time_sec.max(0.0);
    let mut out = Vec::with_capacity(n as usize);

    for i in 0..n {
        let fi = i as f32;
        let appear = if delay <= 1e-4 {
            1.0
        } else {
            ((t - fi * delay) / 0.18).clamp(0.0, 1.0)
        };
        if appear <= 0.001 {
            continue;
        }
        // イーズアウト出現
        let ease = 1.0 - (1.0 - appear) * (1.0 - appear);
        let (dx, dy, rot) = match cfg.pattern {
            RepeaterPattern::Linear => (
                fi * cfg.offset_x,
                fi * cfg.offset_y,
                fi * cfg.rotation_step_deg,
            ),
            RepeaterPattern::Radial => {
                let ang = 2.0 * PI * fi / n as f32;
                (
                    ang.cos() * cfg.radius_px * ease,
                    ang.sin() * cfg.radius_px * ease,
                    ang.to_degrees() + fi * cfg.rotation_step_deg,
                )
            }
            RepeaterPattern::Grid => {
                let c = (i % cols) as f32;
                let r = (i / cols) as f32;
                let rows = n.div_ceil(cols) as f32;
                let cx = (cols as f32 - 1.0) * 0.5;
                let cy = (rows - 1.0) * 0.5;
                (
                    (c - cx) * cfg.offset_x.max(20.0),
                    (r - cy) * cfg.offset_y.abs().max(cfg.offset_x.abs().max(20.0)),
                    fi * cfg.rotation_step_deg,
                )
            }
            RepeaterPattern::Spiral => {
                let ang = fi * 0.65;
                let rad = (cfg.radius_px * 0.3 + fi * cfg.spiral_growth_px) * ease;
                (
                    ang.cos() * rad,
                    ang.sin() * rad,
                    ang.to_degrees() + fi * cfg.rotation_step_deg,
                )
            }
        };
        let scale =
            (cfg.scale_decay.clamp(0.5, 1.25).powf(fi) * (0.35 + 0.65 * ease)).clamp(0.08, 4.0);
        let opacity = (cfg.opacity_decay.clamp(0.4, 1.0).powf(fi) * ease).clamp(0.0, 1.0);
        out.push(RepeaterInstanceTransform {
            index: i,
            dx,
            dy,
            rotation_deg: rot,
            scale,
            opacity,
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::project::ProjectSettings;

    #[test]
    fn hdr_pq_st2084_and_hlg_roundtrip_and_dolby_vision_xml_are_exact() {
        for &nits in &[0.005f32, 10.0, 100.0, 203.0, 1000.0, 4000.0, 10_000.0] {
            let pq = linear_nits_to_pq_st2084(nits);
            let back = pq_st2084_to_linear_nits(pq);
            let tol = (nits * 0.002).max(0.005);
            assert!(
                (back - nits).abs() <= tol,
                "PQ roundtrip mismatch at {nits} nit: got {back}"
            );
        }
        for &e in &[0.0f32, 0.02, 1.0 / 12.0, 0.25, 0.6, 1.0] {
            let h = linear_to_hlg_arib_b67(e);
            let back = hlg_arib_b67_to_linear(h);
            assert!(
                (back - e).abs() < 1e-3,
                "HLG roundtrip failed at {e}: {back}"
            );
        }

        let pixels = vec![[0.5, 0.5, 0.5], [4.0, 2.0, 1.0], [8.0, 6.0, 2.0]];
        let report = analyze_hdr_luminance_from_linear_rgb(&pixels, 203.0);
        assert!(report.max_cll_nits >= 1600);
        assert!(report.max_fall_nits > 0 && report.max_fall_nits <= report.max_cll_nits);
        assert!(report.pct_pixels_over_1000_nits > 30.0);

        let proj = Project::new("HdrTest", ProjectSettings::default());
        let cfg = HdrMasteringConfig {
            enabled: true,
            standard: HdrStandard::DolbyVisionCompatible,
            mastering_peak_nits: 4000.0,
            ..HdrMasteringConfig::default()
        };
        let xml = export_dolby_vision_compatible_xml(
            &proj.name,
            proj.active_scene().unwrap(),
            &cfg,
            &report,
        );
        assert!(xml.contains("<DolbyVisionMetadata"));
        assert!(xml.contains("<MaxCLL>"));
        assert!(xml.contains("Level2"));
        let args = build_ffmpeg_hdr_mastering_args(&cfg, &report);
        assert!(args.iter().any(|a| a == "smpte2084"));
        assert!(args.iter().any(|a| a.contains("max-cll=")));
    }

    #[test]
    fn power_window_color_warper_and_film_print_2383_behave_accurately() {
        let pw = PowerWindowGrade::default();
        let center_mask = evaluate_power_window_mask(&pw, 0.5, 0.5, [0.0, 0.0]);
        let corner_mask = evaluate_power_window_mask(&pw, 0.02, 0.02, [0.0, 0.0]);
        assert!(center_mask > 0.95);
        assert!(corner_mask < 0.05);

        let warper = ColorWarperGrid::from_preset(ColorWarperPreset::TealOrangeCinema);
        let (dh, sat_m) = warper.sample_warp(240.0, 0.8);
        assert!(dh < -5.0, "blue should shift toward teal, got {dh}");
        assert!(sat_m > 1.0);

        let film = FilmPrintConfig {
            stock: FilmPrintStock::Kodak2383D65,
            strength: 1.0,
            density_contrast: 1.1,
            warmth: 0.1,
        };
        let graded = apply_film_print_stock_rgb([0.5, 0.45, 0.4], &film);
        assert!(graded[0] > graded[2]);
        assert!((0.0..=1.0).contains(&graded[0]));
    }

    #[test]
    fn pro_daw_8band_eq_frequency_response_and_aaf_manifest_work() {
        let mut eq = ParametricEq8Config {
            enabled: true,
            ..ParametricEq8Config::default()
        };
        eq.bands[4].freq_hz = 1000.0;
        eq.bands[4].gain_db = 9.0;
        let resp = compute_eq_frequency_response_db(&eq, 48_000.0, &[100.0, 1000.0, 10_000.0]);
        assert!(
            resp[1] > 8.0,
            "expected +9dB boost at 1kHz, got {}",
            resp[1]
        );
        assert!(resp[0].abs() < 1.5);

        let proj = Project::new("DawTest", ProjectSettings::default());
        let json_str = build_aaf_stem_manifest_json(&proj, proj.active_scene_id).unwrap();
        let xml_str = build_aaf_stem_manifest_xml(&proj, proj.active_scene_id).unwrap();
        assert!(json_str.contains("AAF-Interchange-JSON/1.2"));
        assert!(xml_str.contains("<AafComposition"));
    }

    #[test]
    fn vertical_typography_ruby_kinsoku_tatechuyoko_and_repeater_work() {
        let text = "<rb>映像<rt>えいぞう</rt></rb>制作20年！\n｜字幕《じまく》テスト。";
        let cfg = VerticalTypographyConfig {
            enabled: true,
            max_chars_per_column: 5,
            ..VerticalTypographyConfig::default()
        };
        let tokens = parse_ruby_markup(text, true);
        assert!(
            tokens
                .iter()
                .any(|t| t.base == "映像" && t.ruby.as_deref() == Some("えいぞう"))
        );
        assert!(tokens.iter().any(|t| t.base == "20" && t.is_tatechuyoko));
        assert!(
            tokens
                .iter()
                .any(|t| t.base == "字幕" && t.ruby.as_deref() == Some("じまく"))
        );

        let (glyphs, w, h) = layout_vertical_ruby_columns(text, 40.0, &cfg);
        assert!(w > 80.0 && h > 100.0);
        assert!(glyphs.iter().any(|g| g.is_ruby));
        assert!(glyphs.iter().any(|g| g.text == "20" && !g.rotate_90_cw));
        // 禁則: '。' は行頭に孤立せず直前文字と同じ列へぶら下がること
        let period = glyphs.iter().find(|g| g.text == "。").unwrap();
        let to = glyphs.iter().find(|g| g.text == "ト").unwrap();
        assert_eq!(period.column_index, to.column_index);

        let rep_cfg = ShapeRepeaterConfig {
            enabled: true,
            pattern: RepeaterPattern::Spiral,
            copies: 10,
            delay_sec_per_copy: 0.05,
            ..ShapeRepeaterConfig::default()
        };
        let early = evaluate_shape_repeater_instances(&rep_cfg, 0.12);
        let full = evaluate_shape_repeater_instances(&rep_cfg, 2.0);
        assert!(early.len() < full.len());
        assert_eq!(full.len(), 10);
    }
}

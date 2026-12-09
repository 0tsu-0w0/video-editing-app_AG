//! v23.0 コアモジュール（#109〜#112）
//!
//! - **#109**: Apple Vision Pro / Spatial Video（MV-HEVC / Stereo Side-by-Side 視差＆コンフォートゾーン自動最適化）
//! - **#110**: OpenColorIO v2（`.ocio`）＆ ACES 2.0 Output Transform（JMh 知覚色域圧縮 / DRT）ネイティブエンジン
//! - **#111**: オフライン 4-Stem 音楽分離ミキサー（Vocals / Drums / Bass / Other）＆ ビート同期リミックスエンジン
//! - **#112**: プロ映画ラボ：アナログ 16mm/35mm/65mm フィルムグレイン・ハレーション・ゲートウィーブ物理シミュレータ
//!
//! Pure Rust・ゼロ `unsafe`・追加外部依存ゼロ・完全オフライン決定論実装。

use serde::{Deserialize, Serialize};

use crate::registry::sha256_hex;

/// クロスプラットフォーム決定論用 f32 量子化（1e-4 精度）
#[inline]
pub fn q32_v230(v: f32) -> f32 {
    if !v.is_finite() {
        return 0.0;
    }
    (v * 10_000.0).round() / 10_000.0
}

/// クロスプラットフォーム決定論用 f64 量子化（1e-6 精度）
#[inline]
pub fn q64_v230(v: f64) -> f64 {
    if !v.is_finite() {
        return 0.0;
    }
    (v * 1_000_000.0).round() / 1_000_000.0
}

// ============================================================================
// #109: Apple Vision Pro / Spatial Video（MV-HEVC / Stereo 視差＆コンフォート最適化）
// ============================================================================

/// ステレオ 3D 出力レイアウト
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum StereoProjectionLayout {
    /// 左右並列（Full/Half Side-by-Side）
    #[default]
    SideBySide,
    /// 上下並列（Over-Under / Top-Bottom）
    OverUnder,
    /// 赤青アナグリフ確認用プレビュー
    AnaglyphRedCyan,
    /// Apple Vision Pro MV-HEVC (`vexu` / `hfov` / `stri` メタデータ準拠)
    MvHevcSpatial,
}

impl StereoProjectionLayout {
    pub fn label(self) -> &'static str {
        match self {
            Self::SideBySide => "Side-by-Side (SBS)",
            Self::OverUnder => "Over-Under (OU)",
            Self::AnaglyphRedCyan => "Anaglyph Red/Cyan",
            Self::MvHevcSpatial => "MV-HEVC Spatial (Vision Pro)",
        }
    }
}

/// v23.0 #109: Spatial Video / ステレオ 3D シーン設定
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SpatialStereoMvHevcConfig {
    /// ステレオ合成およびコンフォート最適化を有効化
    #[serde(default)]
    pub enabled: bool,
    /// 出力レイアウト
    #[serde(default)]
    pub layout: StereoProjectionLayout,
    /// 瞳孔間距離（IPD, mm: 標準 63.5mm）
    #[serde(default = "default_ipd_mm")]
    pub ipd_mm: f32,
    /// 水平視野角（degrees: Apple Spatial 標準 63.4°）
    #[serde(default = "default_hfov_deg")]
    pub horizontal_fov_deg: f32,
    /// 収束距離（meters: ゼロ視差面）
    #[serde(default = "default_convergence_m")]
    pub convergence_distance_m: f32,
    /// 最前面被写体距離（meters）
    #[serde(default = "default_near_plane_m")]
    pub near_subject_m: f32,
    /// 最背面背景距離（meters）
    #[serde(default = "default_far_plane_m")]
    pub far_subject_m: f32,
    /// 許容最大視差角（degrees: VR 酔い防止基準 1.5°）
    #[serde(default = "default_max_comfort_deg")]
    pub max_comfort_disparity_deg: f32,
    /// コンフォートゾーン超過時に自動視差クランプを適用
    #[serde(default = "default_true_v230")]
    pub auto_clamp_comfort_zone: bool,
    /// プレビューへ視差ヒートマップ＆セーフウィンドウ HUD を重畳
    #[serde(default = "default_true_v230")]
    pub show_disparity_hud: bool,
    /// 右眼の最大水平視差ピクセル強度（合成用）
    #[serde(default = "default_disparity_px")]
    pub disparity_strength_px: f32,
}

fn default_ipd_mm() -> f32 {
    63.5
}
fn default_hfov_deg() -> f32 {
    63.4
}
fn default_convergence_m() -> f32 {
    2.2
}
fn default_near_plane_m() -> f32 {
    1.1
}
fn default_far_plane_m() -> f32 {
    12.0
}
fn default_max_comfort_deg() -> f32 {
    1.5
}
fn default_true_v230() -> bool {
    true
}
fn default_disparity_px() -> f32 {
    14.0
}

impl Default for SpatialStereoMvHevcConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            layout: StereoProjectionLayout::SideBySide,
            ipd_mm: default_ipd_mm(),
            horizontal_fov_deg: default_hfov_deg(),
            convergence_distance_m: default_convergence_m(),
            near_subject_m: default_near_plane_m(),
            far_subject_m: default_far_plane_m(),
            max_comfort_disparity_deg: default_max_comfort_deg(),
            auto_clamp_comfort_zone: true,
            show_disparity_hud: true,
            disparity_strength_px: default_disparity_px(),
        }
    }
}

/// Spatial Video コンフォートゾーン診断レポート
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SpatialComfortZoneReport {
    pub layout: StereoProjectionLayout,
    pub frame_width: u32,
    pub frame_height: u32,
    /// 近景交差視差角（負値・deg）
    pub near_disparity_deg: f32,
    /// 遠景非交差視差角（正値・deg）
    pub far_disparity_deg: f32,
    /// 総合視差レンジ（deg）
    pub total_disparity_range_deg: f32,
    /// コンフォートゾーン基準を満たしているか
    pub comfort_zone_passed: bool,
    /// 自動クランプ後に推奨される安全 IPD（mm）
    pub recommended_ipd_mm: f32,
    /// 自動クランプ後に推奨されるピクセルシフト量
    pub clamped_disparity_px: f32,
    /// MV-HEVC (`vexu`/`hfov`/`stri`) 準拠メタデータ JSON
    pub mv_hevc_metadata_json: String,
    /// メタデータ決定論 SHA-256
    pub metadata_sha256: String,
}

/// #109: 両眼視差角・Vergence-Accommodation コンフォートゾーンを解析し、必要なら自動クランプ値を算出
pub fn analyze_spatial_video_comfort_zone(
    cfg: &SpatialStereoMvHevcConfig,
    frame_width: u32,
    frame_height: u32,
) -> SpatialComfortZoneReport {
    let w = frame_width.max(16);
    let h = frame_height.max(16);
    let ipd_m = (cfg.ipd_mm.clamp(45.0, 80.0)) * 0.001;
    let conv = cfg.convergence_distance_m.clamp(0.4, 50.0);
    let near = cfg.near_subject_m.clamp(0.25, conv);
    let far = cfg.far_subject_m.clamp(conv, 200.0);
    let hfov = cfg.horizontal_fov_deg.clamp(25.0, 130.0);
    let max_comfort = cfg.max_comfort_disparity_deg.clamp(0.5, 4.0);

    // 輻輳角 (radians): 2 * atan((IPD / 2) / distance)
    let vergence = |dist_m: f32| -> f32 { 2.0 * ((0.5 * ipd_m) / dist_m).atan().to_degrees() };
    let v_conv = vergence(conv);
    let v_near = vergence(near);
    let v_far = vergence(far);

    // 交差視差（画面より手前）と非交差視差（画面より奥）
    let near_disparity_deg = q32_v230(-(v_near - v_conv).abs());
    let far_disparity_deg = q32_v230((v_conv - v_far).abs());
    let total_range = q32_v230(near_disparity_deg.abs() + far_disparity_deg.abs());
    let max_single = near_disparity_deg.abs().max(far_disparity_deg.abs());
    let passed = max_single <= max_comfort && total_range <= max_comfort * 1.8;

    let scale_factor = if !passed && cfg.auto_clamp_comfort_zone && max_single > 1e-4 {
        (max_comfort / max_single).clamp(0.25, 1.0)
    } else {
        1.0
    };
    let recommended_ipd_mm = q32_v230((cfg.ipd_mm * scale_factor).clamp(45.0, 80.0));

    // ピクセル換算視差
    let px_per_deg = (w as f32) / hfov;
    let raw_px = cfg.disparity_strength_px.clamp(0.0, 64.0);
    let max_safe_px = (max_comfort * px_per_deg).min(w as f32 * 0.035);
    let clamped_disparity_px = if cfg.auto_clamp_comfort_zone {
        q32_v230(raw_px.min(max_safe_px))
    } else {
        q32_v230(raw_px)
    };

    let mv_hevc_metadata_json = build_mv_hevc_spatial_metadata_json(
        cfg,
        w,
        h,
        recommended_ipd_mm,
        clamped_disparity_px,
        passed,
    );
    let metadata_sha256 = sha256_hex(mv_hevc_metadata_json.as_bytes());

    SpatialComfortZoneReport {
        layout: cfg.layout,
        frame_width: w,
        frame_height: h,
        near_disparity_deg,
        far_disparity_deg,
        total_disparity_range_deg: total_range,
        comfort_zone_passed: passed,
        recommended_ipd_mm,
        clamped_disparity_px,
        mv_hevc_metadata_json,
        metadata_sha256,
    }
}

/// Apple MV-HEVC (`vexu` / `hfov` / `stri` / `eyes`) 互換メタデータ JSON を決定論生成
pub fn build_mv_hevc_spatial_metadata_json(
    cfg: &SpatialStereoMvHevcConfig,
    width: u32,
    height: u32,
    recommended_ipd_mm: f32,
    clamped_disparity_px: f32,
    comfort_passed: bool,
) -> String {
    let hfov_millideg = (cfg.horizontal_fov_deg.clamp(25.0, 130.0) * 1000.0).round() as u32;
    let baseline_micrometers = (recommended_ipd_mm * 1000.0).round() as u32;
    let disparity_adj = ((clamped_disparity_px / (width.max(1) as f32)) * 10_000.0).round() as i32;
    format!(
        concat!(
            "{{\"codec\":\"hvc1.2.4.L150.B0\",\"profile\":\"MV-HEVC-Stereo\",",
            "\"layout\":\"{}\",\"width\":{},\"height\":{},",
            "\"vexu\":{{\"stri\":{{\"has_left_eye\":true,\"has_right_eye\":true,\"hero_eye\":\"left\"}},",
            "\"hfov_millideg\":{},\"baseline_um\":{},\"horizontal_disparity_adjustment\":{}}},",
            "\"comfort_zone_passed\":{}}}"
        ),
        cfg.layout.label(),
        width,
        height,
        hfov_millideg,
        baseline_micrometers,
        disparity_adj,
        comfort_passed
    )
}

// ============================================================================
// #110: OpenColorIO v2 (`.ocio`) ＆ ACES 2.0 Output Transform (JMh / DRT)
// ============================================================================

/// ACES 2.0 出力ターゲットデバイス
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Aces20OutputDevice {
    /// SDR Rec.709 100 nit（放送・Web 標準）
    #[default]
    SdrRec709_100nit,
    /// HDR10 PQ 1000 nit（配信・OLED マスタリング）
    HdrPq1000nit,
    /// HDR10 PQ 4000 nit（シネマ HDR マスタリング）
    HdrPq4000nit,
    /// DCI-P3 D65 48 nit（劇場プロジェクタ）
    DciP3D65_48nit,
    /// Rec.2020 HLG 1000 nit（4K/8K 放送）
    Rec2020Hlg1000nit,
}

impl Aces20OutputDevice {
    pub fn label(self) -> &'static str {
        match self {
            Self::SdrRec709_100nit => "ACES 2.0 Output - Rec.709 (100 nit)",
            Self::HdrPq1000nit => "ACES 2.0 Output - Rec.2020 ST2084 (1000 nit)",
            Self::HdrPq4000nit => "ACES 2.0 Output - Rec.2020 ST2084 (4000 nit)",
            Self::DciP3D65_48nit => "ACES 2.0 Output - P3-D65 (48 nit)",
            Self::Rec2020Hlg1000nit => "ACES 2.0 Output - Rec.2020 HLG (1000 nit)",
        }
    }

    pub fn peak_nits(self) -> f32 {
        match self {
            Self::SdrRec709_100nit => 100.0,
            Self::HdrPq1000nit => 1000.0,
            Self::HdrPq4000nit => 4000.0,
            Self::DciP3D65_48nit => 48.0,
            Self::Rec2020Hlg1000nit => 1000.0,
        }
    }
}

/// v23.0 #110: OpenColorIO v2 & ACES 2.0 シーン設定
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Aces20ColorConfig {
    /// ACES 2.0 DRT ＆ OCIO v2 パスを有効化
    #[serde(default)]
    pub enabled: bool,
    /// 出力ターゲット
    #[serde(default)]
    pub output_device: Aces20OutputDevice,
    /// ワーキングカラースペース名（既定: `ACEScg`）
    #[serde(default = "default_working_space")]
    pub working_space: String,
    /// 露出補正（EV stops）
    #[serde(default)]
    pub exposure_ev: f32,
    /// JMh 知覚色域圧縮強度（0.0〜1.0: ネオン色飛び防止）
    #[serde(default = "default_gamut_compress")]
    pub jmh_gamut_compress: f32,
    /// ハイライトロールオフ・ニー（0.2〜1.0）
    #[serde(default = "default_highlight_rolloff")]
    pub highlight_rolloff: f32,
    /// 周辺光環境補正（Surround: 0.85=Dark, 0.92=Dim, 1.0=Average）
    #[serde(default = "default_surround_gamma")]
    pub surround_gamma: f32,
    /// OCIO v2 ルック名（任意）
    #[serde(default = "default_ocio_look")]
    pub active_look: String,
    /// プレビューへ OCIO v2 / ACES 2.0 ステータス HUD を表示
    #[serde(default = "default_true_v230")]
    pub show_ocio_hud: bool,
}

fn default_working_space() -> String {
    "ACEScg".to_string()
}
fn default_gamut_compress() -> f32 {
    0.72
}
fn default_highlight_rolloff() -> f32 {
    0.65
}
fn default_surround_gamma() -> f32 {
    0.92
}
fn default_ocio_look() -> String {
    "ACES_2_0_Filmic_Neutral".to_string()
}

impl Default for Aces20ColorConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            output_device: Aces20OutputDevice::SdrRec709_100nit,
            working_space: default_working_space(),
            exposure_ev: 0.0,
            jmh_gamut_compress: default_gamut_compress(),
            highlight_rolloff: default_highlight_rolloff(),
            surround_gamma: default_surround_gamma(),
            active_look: default_ocio_look(),
            show_ocio_hud: true,
        }
    }
}

/// OCIO v2 コンフィグ解析・往復検証レポート
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OcioV2ProfileReport {
    pub ocio_profile_version: String,
    pub working_space: String,
    pub output_view: String,
    pub active_look: String,
    pub peak_nits: f32,
    pub color_space_count: usize,
    pub roundtrip_exact: bool,
    /// 18% ミドルグレー（0.18）の ACES 2.0 DRT 出力値
    pub mid_grey_output: f32,
    /// 16.0 リニア高輝度（4 stops over）のハイライトロールオフ出力値
    pub highlight_16x_output: f32,
    /// 高彩度シアン `[0.02, 4.0, 4.5]` の色域圧縮後最大値
    pub neon_gamut_compressed_max: f32,
    pub ocio_yaml_sha256: String,
}

/// #110: Pure-Rust ACES 2.0 JMh（Hellwig-CAM 風）知覚色域圧縮＋トーンマッピングを 1 ピクセルへ適用
pub fn evaluate_aces20_drt_pixel(
    r: f32,
    g: f32,
    b: f32,
    cfg: &Aces20ColorConfig,
) -> (f32, f32, f32) {
    let gain = 2.0_f32.powf(cfg.exposure_ev.clamp(-6.0, 6.0));
    let mut lr = (r * gain).max(0.0);
    let mut lg = (g * gain).max(0.0);
    let mut lb = (b * gain).max(0.0);

    // 1. JMh 風アクロマティック基準色域圧縮（高彩度ネオンのクリッピング回避）
    let compress = cfg.jmh_gamut_compress.clamp(0.0, 1.0);
    let achromatic = lr.max(lg).max(lb);
    if achromatic > 1e-6 && compress > 0.0 {
        let compress_ch = |c: f32| -> f32 {
            let dist = ((achromatic - c) / achromatic).max(0.0);
            let thresh = 0.815;
            if dist <= thresh {
                c
            } else {
                let excess = dist - thresh;
                let compressed = thresh + (excess / (1.0 + excess * (1.2 + 2.4 * compress)));
                (achromatic * (1.0 - compressed)).max(0.0)
            }
        };
        lr = compress_ch(lr);
        lg = compress_ch(lg);
        lb = compress_ch(lb);
    }

    // 2. ACES 2.0 Michaelis-Menten 風知覚トーンカーブ（ターゲット Peak Nits 連動）
    let peak_scale = (cfg.output_device.peak_nits() / 100.0).powf(0.22);
    let rolloff = cfg.highlight_rolloff.clamp(0.2, 1.0);
    let surround = cfg.surround_gamma.clamp(0.75, 1.15);
    let y = (0.2126 * lr + 0.7152 * lg + 0.0722 * lb).max(1e-6);

    // 知覚輝度 J' を滑らかにロールオフ
    let m = (y / (y + 0.62 * rolloff * peak_scale)).powf(surround);
    let luma_ratio = (m / y).min(4.0);

    // ハイライト付近での自然な脱彩（Path-to-White）
    let desat = (m * m * 0.28 * compress).clamp(0.0, 0.45);
    let tr = (lr * luma_ratio * (1.0 - desat) + m * desat).clamp(0.0, 1.0);
    let tg = (lg * luma_ratio * (1.0 - desat) + m * desat).clamp(0.0, 1.0);
    let tb = (lb * luma_ratio * (1.0 - desat) + m * desat).clamp(0.0, 1.0);

    (q32_v230(tr), q32_v230(tg), q32_v230(tb))
}

/// #110: Pure-Rust OpenColorIO v2 (`.ocio`) コンフィグテキストを決定論出力
pub fn export_ocio_v2_config(cfg: &Aces20ColorConfig) -> String {
    let mut out = String::with_capacity(1024);
    out.push_str("ocio_profile_version: 2.3\n\n");
    out.push_str(&format!(
        "name: VideoEditingApp_ACES20_{}\n",
        cfg.working_space.replace(' ', "_")
    ));
    out.push_str("description: Pure-Rust ACES 2.0 Output Transform (JMh DRT) config\n\n");
    out.push_str("roles:\n");
    out.push_str(&format!("  scene_linear: {}\n", cfg.working_space));
    out.push_str(&format!("  rendering: {}\n", cfg.working_space));
    out.push_str("  color_picking: sRGB - Texture\n\n");
    out.push_str("displays:\n");
    out.push_str("  StudioReference:\n");
    out.push_str(&format!(
        "    - !<View> {{name: \"{}\", colorspace: \"{}\"}}\n",
        cfg.output_device.label(),
        cfg.output_device.label()
    ));
    out.push_str("\nlooks:\n");
    out.push_str(&format!("  - !<Look>\n    name: {}\n", cfg.active_look));
    out.push_str(&format!("    process_space: {}\n", cfg.working_space));
    out.push_str(&format!(
        "    # exposure_ev={:.4} jmh_gamut_compress={:.4} highlight_rolloff={:.4} surround_gamma={:.4}\n",
        q32_v230(cfg.exposure_ev),
        q32_v230(cfg.jmh_gamut_compress),
        q32_v230(cfg.highlight_rolloff),
        q32_v230(cfg.surround_gamma),
    ));
    out.push_str("\ncolorspaces:\n");
    out.push_str(&format!(
        "  - !<ColorSpace>\n    name: {}\n    family: ACES\n    bitdepth: 32f\n",
        cfg.working_space
    ));
    out.push_str(
        "  - !<ColorSpace>\n    name: sRGB - Texture\n    family: Utility\n    bitdepth: 16f\n",
    );
    out.push_str(&format!(
        "  - !<ColorSpace>\n    name: \"{}\"\n    family: Output\n    bitdepth: 32f\n",
        cfg.output_device.label()
    ));
    out
}

/// #110: `.ocio` v2 コンフィグ文字列から主要プロファイル情報をパース
pub fn parse_ocio_v2_config(text: &str) -> Result<(String, String, String, usize), String> {
    let mut version = String::new();
    let mut working_space = String::new();
    let mut look_name = String::new();
    let mut colorspace_count = 0usize;
    let mut in_look = false;

    for raw_line in text.lines() {
        let line = raw_line.trim();
        if let Some(rest) = line.strip_prefix("ocio_profile_version:") {
            version = rest.trim().to_string();
        } else if let Some(rest) = line.strip_prefix("scene_linear:") {
            working_space = rest.trim().to_string();
        } else if line == "- !<Look>" {
            in_look = true;
        } else if in_look && let Some(rest) = line.strip_prefix("name:") {
            look_name = rest.trim().to_string();
            in_look = false;
        } else if line == "- !<ColorSpace>" {
            colorspace_count += 1;
        }
    }

    if version.is_empty() || working_space.is_empty() || colorspace_count == 0 {
        return Err("Invalid OCIO v2 config: missing version, scene_linear, or colorspaces".into());
    }
    Ok((version, working_space, look_name, colorspace_count))
}

/// #110: `.ocio` エクスポート＆再パース往復＋ACES 2.0 DRT 主要点評価を一括検証
pub fn verify_ocio_v2_roundtrip(cfg: &Aces20ColorConfig) -> OcioV2ProfileReport {
    let yaml = export_ocio_v2_config(cfg);
    let sha = sha256_hex(yaml.as_bytes());
    let parsed = parse_ocio_v2_config(&yaml);
    let (ocio_profile_version, working_space, active_look, color_space_count, roundtrip_exact) =
        match parsed {
            Ok((ver, ws, lk, cnt)) => {
                let exact = ws == cfg.working_space && lk == cfg.active_look && cnt >= 3;
                (ver, ws, lk, cnt, exact)
            }
            Err(_) => (
                "invalid".into(),
                cfg.working_space.clone(),
                cfg.active_look.clone(),
                0,
                false,
            ),
        };

    let (mg_r, mg_g, mg_b) = evaluate_aces20_drt_pixel(0.18, 0.18, 0.18, cfg);
    let mid_grey_output = q32_v230((mg_r + mg_g + mg_b) / 3.0);
    let (hi_r, hi_g, hi_b) = evaluate_aces20_drt_pixel(16.0, 16.0, 16.0, cfg);
    let highlight_16x_output = q32_v230((hi_r + hi_g + hi_b) / 3.0);
    let (nr, ng, nb) = evaluate_aces20_drt_pixel(0.02, 4.0, 4.5, cfg);
    let neon_gamut_compressed_max = q32_v230(nr.max(ng).max(nb));

    OcioV2ProfileReport {
        ocio_profile_version,
        working_space,
        output_view: cfg.output_device.label().to_string(),
        active_look,
        peak_nits: cfg.output_device.peak_nits(),
        color_space_count,
        roundtrip_exact,
        mid_grey_output,
        highlight_16x_output,
        neon_gamut_compressed_max,
        ocio_yaml_sha256: sha,
    }
}

// ============================================================================
// #111: オフライン 4-Stem 音楽分離ミキサー（Vocals/Drums/Bass/Other）
// ============================================================================

/// 4-Stem リミックスプリセット
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum StemRemixPreset {
    #[default]
    OriginalMix,
    /// ボーカル抜きカラオケ／ナレーション背景用
    KaraokeVocalCut,
    /// ドラム＆ベース強調（MV・音ハメ向け）
    DrumAndBassBoost,
    /// アンビエント・インストゥルメンタル
    AmbientInstrumental,
    /// 会話ダッキング用ベッド（ボーカル帯域抑制・低域整音）
    DialogueDuckBed,
}

impl StemRemixPreset {
    pub fn label(self) -> &'static str {
        match self {
            Self::OriginalMix => "Original Mix",
            Self::KaraokeVocalCut => "Karaoke / Vocal Cut",
            Self::DrumAndBassBoost => "Drum & Bass Boost",
            Self::AmbientInstrumental => "Ambient Instrumental",
            Self::DialogueDuckBed => "Dialogue Duck Bed",
        }
    }

    pub fn stem_gains(self) -> (f32, f32, f32, f32) {
        match self {
            Self::OriginalMix => (1.0, 1.0, 1.0, 1.0),
            Self::KaraokeVocalCut => (0.05, 1.0, 1.0, 1.05),
            Self::DrumAndBassBoost => (0.75, 1.35, 1.30, 0.85),
            Self::AmbientInstrumental => (0.0, 0.45, 0.80, 1.25),
            Self::DialogueDuckBed => (0.15, 0.70, 0.85, 0.90),
        }
    }
}

/// v23.0 #111: オフライン 4-Stem 音楽分離ミキサー設定
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MusicStemMixerConfig {
    /// 4-Stem 分離ミキサーを有効化
    #[serde(default)]
    pub enabled: bool,
    /// プリセット
    #[serde(default)]
    pub preset: StemRemixPreset,
    /// ボーカルゲイン（0.0〜2.0）
    #[serde(default = "default_one_v230")]
    pub vocals_gain: f32,
    /// ドラム（パーカッシブ）ゲイン（0.0〜2.0）
    #[serde(default = "default_one_v230")]
    pub drums_gain: f32,
    /// ベース（低域）ゲイン（0.0〜2.0）
    #[serde(default = "default_one_v230")]
    pub bass_gain: f32,
    /// その他（ハーモニック＆サイド）ゲイン（0.0〜2.0）
    #[serde(default = "default_one_v230")]
    pub other_gain: f32,
    /// ターゲット BPM（ビート同期ゲート/トランジェント解析用）
    #[serde(default = "default_bpm_v230")]
    pub target_bpm: f32,
    /// 出力リミッター上限（dBFS, 既定 -1.0 dBFS）
    #[serde(default = "default_limiter_db")]
    pub limiter_ceiling_db: f32,
    /// プレビューへ 4-Stem レベルメーター HUD を表示
    #[serde(default = "default_true_v230")]
    pub show_stem_hud: bool,
}

fn default_one_v230() -> f32 {
    1.0
}
fn default_bpm_v230() -> f32 {
    120.0
}
fn default_limiter_db() -> f32 {
    -1.0
}

impl Default for MusicStemMixerConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            preset: StemRemixPreset::OriginalMix,
            vocals_gain: 1.0,
            drums_gain: 1.0,
            bass_gain: 1.0,
            other_gain: 1.0,
            target_bpm: default_bpm_v230(),
            limiter_ceiling_db: default_limiter_db(),
            show_stem_hud: true,
        }
    }
}

/// 4-Stem 分離・再合成レポート
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StemSeparationReport {
    pub sample_rate_hz: u32,
    pub frame_count: usize,
    pub vocals_rms: f32,
    pub drums_rms: f32,
    pub bass_rms: f32,
    pub other_rms: f32,
    pub remixed_peak_db: f32,
    pub limiter_engaged: bool,
    pub remixed_pcm_sha256: String,
}

/// 4-Stem 分離＋再合成結果
#[derive(Debug, Clone, PartialEq)]
pub struct StemRemixOutput {
    /// 再合成ステレオインターリーブ PCM（L, R, L, R...）
    pub stereo_pcm: Vec<f32>,
    pub report: StemSeparationReport,
}

/// #111: Pure-Rust オフライン 4-Stem 分離（Lowpass Bass + Mid Vocal Band + Transient Percussive Drums + Residual Other）＆ リミッター付再合成
pub fn separate_and_remix_4_stems(
    stereo_input: &[f32],
    sample_rate_hz: u32,
    cfg: &MusicStemMixerConfig,
) -> StemRemixOutput {
    let sr = sample_rate_hz.clamp(8_000, 192_000);
    let frames = stereo_input.len() / 2;
    let mut out = Vec::with_capacity(frames * 2);

    // 1次 IIR フィルタ係数（Bass < 220Hz, Vocal 220Hz..3.4kHz Mid-centered, Drums transient）
    let dt = 1.0 / (sr as f32);
    let rc_bass = 1.0 / (2.0 * std::f32::consts::PI * 220.0);
    let alpha_bass = dt / (rc_bass + dt);

    let rc_vocal_hi = 1.0 / (2.0 * std::f32::consts::PI * 3400.0);
    let alpha_vocal_hi = dt / (rc_vocal_hi + dt);

    let rc_env_fast = 1.0 / (2.0 * std::f32::consts::PI * 45.0);
    let alpha_env_fast = dt / (rc_env_fast + dt);
    let rc_env_slow = 1.0 / (2.0 * std::f32::consts::PI * 6.0);
    let alpha_env_slow = dt / (rc_env_slow + dt);

    let mut bass_l = 0.0_f32;
    let mut bass_r = 0.0_f32;
    let mut mid_lp = 0.0_f32;
    let mut env_fast = 0.0_f32;
    let mut env_slow = 0.0_f32;

    let mut sum_v = 0.0_f64;
    let mut sum_d = 0.0_f64;
    let mut sum_b = 0.0_f64;
    let mut sum_o = 0.0_f64;

    let g_v = cfg.vocals_gain.clamp(0.0, 2.0);
    let g_d = cfg.drums_gain.clamp(0.0, 2.0);
    let g_b = cfg.bass_gain.clamp(0.0, 2.0);
    let g_o = cfg.other_gain.clamp(0.0, 2.0);

    let ceiling_lin = 10.0_f32.powf(cfg.limiter_ceiling_db.clamp(-12.0, -0.1) / 20.0);
    let mut peak_abs = 0.0_f32;
    let mut limiter_engaged = false;

    let mut digest_bytes = Vec::with_capacity(frames.min(1024) * 4);

    for i in 0..frames {
        let l = stereo_input[i * 2];
        let r = stereo_input[i * 2 + 1];

        // 1. Bass stem (low-pass < 220Hz)
        bass_l += alpha_bass * (l - bass_l);
        bass_r += alpha_bass * (r - bass_r);
        let rem_l = l - bass_l;
        let rem_r = r - bass_r;

        // 2. Mid/Side 分解でセンター定位ボーカル帯域（220Hz〜3.4kHz）抽出
        let mid = 0.5 * (rem_l + rem_r);
        let side = 0.5 * (rem_l - rem_r);
        mid_lp += alpha_vocal_hi * (mid - mid_lp);

        // 3. HPSS 風トランジェント検出（Fast vs Slow エンベロープ差分）で Drums 分離
        let inst_mag = rem_l.abs().max(rem_r.abs());
        env_fast += alpha_env_fast * (inst_mag - env_fast);
        env_slow += alpha_env_slow * (inst_mag - env_slow);
        let perc_ratio = if env_fast > env_slow * 1.12 && env_fast > 1e-4 {
            ((env_fast - env_slow) / (env_fast + 1e-5)).clamp(0.0, 0.85)
        } else {
            0.0
        };

        let drum_l = rem_l * perc_ratio;
        let drum_r = rem_r * perc_ratio;

        // ボーカルはパーカッション成分を除いたセンター中域
        let vocal_m = mid_lp * (1.0 - perc_ratio);
        let vocal_l = vocal_m;
        let vocal_r = vocal_m;

        // 残余（高域＋サイドステレオ成分）= Other（完全再構成性を保持）
        let other_l = rem_l - drum_l - vocal_l + side * 0.0;
        let other_r = rem_r - drum_r - vocal_r + side * 0.0;

        sum_v += f64::from(vocal_l * vocal_l + vocal_r * vocal_r) * 0.5;
        sum_d += f64::from(drum_l * drum_l + drum_r * drum_r) * 0.5;
        sum_b += f64::from(bass_l * bass_l + bass_r * bass_r) * 0.5;
        sum_o += f64::from(other_l * other_l + other_r * other_r) * 0.5;

        let mut mix_l = vocal_l * g_v + drum_l * g_d + bass_l * g_b + other_l * g_o;
        let mut mix_r = vocal_r * g_v + drum_r * g_d + bass_r * g_b + other_r * g_o;

        if mix_l.abs() > ceiling_lin {
            limiter_engaged = true;
            mix_l = mix_l.signum() * ceiling_lin;
        }
        if mix_r.abs() > ceiling_lin {
            limiter_engaged = true;
            mix_r = mix_r.signum() * ceiling_lin;
        }
        peak_abs = peak_abs.max(mix_l.abs()).max(mix_r.abs());

        out.push(mix_l);
        out.push(mix_r);

        if i < 1024 {
            let ql = (mix_l * 16_384.0).round() as i16;
            let qr = (mix_r * 16_384.0).round() as i16;
            digest_bytes.extend_from_slice(&ql.to_le_bytes());
            digest_bytes.extend_from_slice(&qr.to_le_bytes());
        }
    }

    let denom = (frames.max(1)) as f64;
    let vocals_rms = q32_v230((sum_v / denom).sqrt() as f32);
    let drums_rms = q32_v230((sum_d / denom).sqrt() as f32);
    let bass_rms = q32_v230((sum_b / denom).sqrt() as f32);
    let other_rms = q32_v230((sum_o / denom).sqrt() as f32);
    let remixed_peak_db = if peak_abs > 1e-6 {
        q32_v230(20.0 * peak_abs.log10())
    } else {
        -120.0
    };

    StemRemixOutput {
        stereo_pcm: out,
        report: StemSeparationReport {
            sample_rate_hz: sr,
            frame_count: frames,
            vocals_rms,
            drums_rms,
            bass_rms,
            other_rms,
            remixed_peak_db,
            limiter_engaged,
            remixed_pcm_sha256: sha256_hex(&digest_bytes),
        },
    }
}

// ============================================================================
// #112: プロ映画ラボ：アナログ 16mm/35mm/65mm フィルムグレイン・ハレーション・ゲートウィーブ
// ============================================================================

/// フィルムストック物理エミュレーション種別
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum FilmStockEmulation {
    /// Kodak Vision3 500T 5219（35mm 映画標準タングステン）
    #[default]
    Kodak5219_500T,
    /// Kodak Vision3 250D 5207（35mm デイライト）
    Kodak5207_250D,
    /// Fujifilm Eterna 500（柔らかな緑〜シアン階調）
    FujiEterna500,
    /// Ilford HP5 Plus 400（16mm モノクロ・粗粒子）
    IlfordHp5Mono,
    /// IMAX 65mm 250D（超微粒子・広ダイナミックレンジ）
    Imax65mm250D,
}

impl FilmStockEmulation {
    pub fn label(self) -> &'static str {
        match self {
            Self::Kodak5219_500T => "Kodak Vision3 500T (35mm)",
            Self::Kodak5207_250D => "Kodak Vision3 250D (35mm)",
            Self::FujiEterna500 => "Fujifilm Eterna 500 (35mm)",
            Self::IlfordHp5Mono => "Ilford HP5+ 400 (16mm B&W)",
            Self::Imax65mm250D => "IMAX 65mm 250D",
        }
    }

    pub fn gauge_mm(self) -> u32 {
        match self {
            Self::IlfordHp5Mono => 16,
            Self::Imax65mm250D => 65,
            _ => 35,
        }
    }

    /// 乳剤 3 層 (R/G/B) 相対粒子サイズ倍率
    pub fn emulsion_grain_ratios(self) -> (f32, f32, f32) {
        match self {
            Self::Kodak5219_500T => (1.05, 0.92, 1.28),
            Self::Kodak5207_250D => (0.88, 0.80, 1.08),
            Self::FujiEterna500 => (0.98, 0.86, 1.18),
            Self::IlfordHp5Mono => (1.45, 1.45, 1.45),
            Self::Imax65mm250D => (0.48, 0.44, 0.58),
        }
    }
}

/// v23.0 #112: プロ映画ラボ（フィルム物理シミュレータ）設定
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FilmPrintLabConfig {
    /// フィルムラボ物理パスを有効化
    #[serde(default)]
    pub enabled: bool,
    /// フィルムストック種別
    #[serde(default)]
    pub stock: FilmStockEmulation,
    /// 銀塩グレイン強度（0.0〜1.0）
    #[serde(default = "default_grain_amount")]
    pub grain_amount: f32,
    /// 赤層ハレーション拡散強度（0.0〜1.0）
    #[serde(default = "default_halation_amount")]
    pub halation_amount: f32,
    /// フィルムゲート微振動振幅（ピクセル: 0.0〜4.0）
    #[serde(default = "default_gate_weave_px")]
    pub gate_weave_px: f32,
    /// 光学ビネット（周辺減光 0.0〜0.6）
    #[serde(default = "default_vignette_v230")]
    pub optical_vignette: f32,
    /// 決定論乱数シード
    #[serde(default = "default_film_seed")]
    pub deterministic_seed: u64,
    /// プレビューへフィルムゲージ＆乳剤 HUD を表示
    #[serde(default = "default_true_v230")]
    pub show_lab_hud: bool,
}

fn default_grain_amount() -> f32 {
    0.35
}
fn default_halation_amount() -> f32 {
    0.42
}
fn default_gate_weave_px() -> f32 {
    0.85
}
fn default_vignette_v230() -> f32 {
    0.18
}
fn default_film_seed() -> u64 {
    230_5219
}

impl Default for FilmPrintLabConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            stock: FilmStockEmulation::Kodak5219_500T,
            grain_amount: default_grain_amount(),
            halation_amount: default_halation_amount(),
            gate_weave_px: default_gate_weave_px(),
            optical_vignette: default_vignette_v230(),
            deterministic_seed: default_film_seed(),
            show_lab_hud: true,
        }
    }
}

/// フィルムラボ フレーム物理メトリクスレポート
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FilmLabMetricsReport {
    pub stock_label: String,
    pub gauge_mm: u32,
    pub frame_index: u64,
    pub gate_weave_dx_px: f32,
    pub gate_weave_dy_px: f32,
    pub effective_grain_rms: f32,
    pub halation_red_spread_radius_px: f32,
    pub is_monochrome: bool,
    pub lab_profile_sha256: String,
}

/// フレーム番号とシードから決定論的なフィルムゲート微振動（dx, dy）を算出
pub fn compute_film_gate_weave_offset(cfg: &FilmPrintLabConfig, frame_index: u64) -> (f32, f32) {
    let amp = cfg.gate_weave_px.clamp(0.0, 4.0);
    if amp <= 1e-5 {
        return (0.0, 0.0);
    }
    let t = (frame_index as f64) * 0.37 + ((cfg.deterministic_seed % 997) as f64) * 0.013;
    // 機械的スプロケット周期＋低周波揺らぎ
    let dx = ((t * 1.13).sin() * 0.65 + (t * 2.71).cos() * 0.35) as f32 * amp;
    let dy = ((t * 0.89 + 0.7).cos() * 0.60 + (t * 2.19).sin() * 0.40) as f32 * amp;
    (q32_v230(dx), q32_v230(dy))
}

/// #112: 指定フレームにおけるフィルム物理メトリクスを算出
pub fn compute_film_lab_frame_metrics(
    cfg: &FilmPrintLabConfig,
    frame_index: u64,
) -> FilmLabMetricsReport {
    let (dx, dy) = compute_film_gate_weave_offset(cfg, frame_index);
    let (gr, gg, gb) = cfg.stock.emulsion_grain_ratios();
    let avg_ratio = (gr + gg + gb) / 3.0;
    let effective_grain_rms = q32_v230(cfg.grain_amount.clamp(0.0, 1.0) * avg_ratio * 0.085);
    let gauge = cfg.stock.gauge_mm();
    let halation_radius =
        q32_v230(cfg.halation_amount.clamp(0.0, 1.0) * (35.0 / (gauge as f32)) * 4.5);
    let is_mono = cfg.stock == FilmStockEmulation::IlfordHp5Mono;

    let sig = format!(
        "{}|{}|{}|{:.4}|{:.4}|{:.4}|{:.4}",
        cfg.stock.label(),
        gauge,
        frame_index,
        dx,
        dy,
        effective_grain_rms,
        halation_radius
    );
    FilmLabMetricsReport {
        stock_label: cfg.stock.label().to_string(),
        gauge_mm: gauge,
        frame_index,
        gate_weave_dx_px: dx,
        gate_weave_dy_px: dy,
        effective_grain_rms,
        halation_red_spread_radius_px: halation_radius,
        is_monochrome: is_mono,
        lab_profile_sha256: sha256_hex(sig.as_bytes()),
    }
}

impl SpatialStereoMvHevcConfig {
    pub fn sanitize(&mut self) {
        self.ipd_mm = q32_v230(self.ipd_mm.clamp(45.0, 80.0));
        self.horizontal_fov_deg = q32_v230(self.horizontal_fov_deg.clamp(25.0, 130.0));
        self.convergence_distance_m = q32_v230(self.convergence_distance_m.clamp(0.4, 50.0));
        self.near_subject_m =
            q32_v230(self.near_subject_m.clamp(0.25, self.convergence_distance_m));
        self.far_subject_m = q32_v230(self.far_subject_m.clamp(self.convergence_distance_m, 200.0));
        self.max_comfort_disparity_deg = q32_v230(self.max_comfort_disparity_deg.clamp(0.5, 4.0));
        self.disparity_strength_px = q32_v230(self.disparity_strength_px.clamp(0.0, 64.0));
    }
}

impl Aces20ColorConfig {
    pub fn sanitize(&mut self) {
        if self.working_space.trim().is_empty() {
            self.working_space = default_working_space();
        }
        if self.active_look.trim().is_empty() {
            self.active_look = default_ocio_look();
        }
        self.exposure_ev = q32_v230(self.exposure_ev.clamp(-6.0, 6.0));
        self.jmh_gamut_compress = q32_v230(self.jmh_gamut_compress.clamp(0.0, 1.0));
        self.highlight_rolloff = q32_v230(self.highlight_rolloff.clamp(0.2, 1.0));
        self.surround_gamma = q32_v230(self.surround_gamma.clamp(0.75, 1.15));
    }
}

impl MusicStemMixerConfig {
    pub fn sanitize(&mut self) {
        self.vocals_gain = q32_v230(self.vocals_gain.clamp(0.0, 2.0));
        self.drums_gain = q32_v230(self.drums_gain.clamp(0.0, 2.0));
        self.bass_gain = q32_v230(self.bass_gain.clamp(0.0, 2.0));
        self.other_gain = q32_v230(self.other_gain.clamp(0.0, 2.0));
        self.target_bpm = q32_v230(self.target_bpm.clamp(40.0, 240.0));
        self.limiter_ceiling_db = q32_v230(self.limiter_ceiling_db.clamp(-12.0, -0.1));
    }
}

impl FilmPrintLabConfig {
    pub fn sanitize(&mut self) {
        self.grain_amount = q32_v230(self.grain_amount.clamp(0.0, 1.0));
        self.halation_amount = q32_v230(self.halation_amount.clamp(0.0, 1.0));
        self.gate_weave_px = q32_v230(self.gate_weave_px.clamp(0.0, 4.0));
        self.optical_vignette = q32_v230(self.optical_vignette.clamp(0.0, 0.6));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn v230_spatial_video_comfort_zone_clamps_extreme_near_disparity_and_emits_mv_hevc() {
        let safe_cfg = SpatialStereoMvHevcConfig {
            enabled: true,
            layout: StereoProjectionLayout::MvHevcSpatial,
            near_subject_m: 1.5,
            convergence_distance_m: 2.4,
            far_subject_m: 10.0,
            ..Default::default()
        };
        let safe_rep = analyze_spatial_video_comfort_zone(&safe_cfg, 1920, 1080);
        assert!(safe_rep.comfort_zone_passed);
        assert!(safe_rep.mv_hevc_metadata_json.contains("MV-HEVC-Stereo"));
        assert_eq!(safe_rep.metadata_sha256.len(), 64);

        // 極端に近すぎる被写体 → コンフォートゾーン超過を検知して IPD とピクセル視差を安全クランプ
        let extreme_cfg = SpatialStereoMvHevcConfig {
            enabled: true,
            near_subject_m: 0.45,
            convergence_distance_m: 3.0,
            far_subject_m: 25.0,
            disparity_strength_px: 48.0,
            auto_clamp_comfort_zone: true,
            ..Default::default()
        };
        let extreme_rep = analyze_spatial_video_comfort_zone(&extreme_cfg, 1920, 1080);
        assert!(!extreme_rep.comfort_zone_passed);
        assert!(extreme_rep.recommended_ipd_mm < extreme_cfg.ipd_mm);
        assert!(extreme_rep.clamped_disparity_px < extreme_cfg.disparity_strength_px);
    }

    #[test]
    fn v230_aces20_ocio_v2_roundtrip_and_jmh_drt_preserve_mid_grey_and_compress_neon() {
        let cfg = Aces20ColorConfig {
            enabled: true,
            output_device: Aces20OutputDevice::HdrPq1000nit,
            ..Default::default()
        };
        let rep = verify_ocio_v2_roundtrip(&cfg);
        assert!(rep.roundtrip_exact);
        assert_eq!(rep.ocio_profile_version, "2.3");
        assert_eq!(rep.color_space_count, 3);
        assert!(rep.mid_grey_output > 0.1 && rep.mid_grey_output < 0.55);
        assert!(rep.highlight_16x_output > rep.mid_grey_output && rep.highlight_16x_output <= 1.0);
        assert!(rep.neon_gamut_compressed_max <= 1.0);
        assert_eq!(rep.ocio_yaml_sha256.len(), 64);
    }

    #[test]
    fn v230_music_stem_mixer_separates_4_stems_and_applies_vocal_cut_deterministically() {
        let sr = 48_000u32;
        let frames = 2400usize; // 50ms
        let mut stereo = Vec::with_capacity(frames * 2);
        for i in 0..frames {
            let t = (i as f32) / (sr as f32);
            // Bass 80Hz + Center Vocal 880Hz + Side Synth 5000Hz + Impulse Drum
            let bass = 0.35 * (2.0 * std::f32::consts::PI * 80.0 * t).sin();
            let vocal = 0.35 * (2.0 * std::f32::consts::PI * 880.0 * t).sin();
            let side = 0.20 * (2.0 * std::f32::consts::PI * 5000.0 * t).sin();
            let drum = if i % 600 < 12 { 0.45 } else { 0.0 };
            stereo.push(bass + vocal + side + drum);
            stereo.push(bass + vocal - side + drum);
        }

        let orig = separate_and_remix_4_stems(
            &stereo,
            sr,
            &MusicStemMixerConfig {
                enabled: true,
                ..Default::default()
            },
        );
        let karaoke = separate_and_remix_4_stems(
            &stereo,
            sr,
            &MusicStemMixerConfig {
                enabled: true,
                preset: StemRemixPreset::KaraokeVocalCut,
                vocals_gain: 0.0,
                drums_gain: 1.0,
                bass_gain: 1.0,
                other_gain: 1.0,
                ..Default::default()
            },
        );
        assert!(orig.report.bass_rms > 0.05);
        assert!(orig.report.vocals_rms > 0.05);
        assert!(orig.report.drums_rms > 0.01);
        assert_ne!(
            orig.report.remixed_pcm_sha256,
            karaoke.report.remixed_pcm_sha256
        );
        assert!(karaoke.report.remixed_peak_db <= -0.9);
    }

    #[test]
    fn v230_film_print_lab_metrics_are_deterministic_and_respect_gauge_difference() {
        let cfg_16 = FilmPrintLabConfig {
            enabled: true,
            stock: FilmStockEmulation::IlfordHp5Mono,
            ..Default::default()
        };
        let cfg_65 = FilmPrintLabConfig {
            enabled: true,
            stock: FilmStockEmulation::Imax65mm250D,
            ..Default::default()
        };
        let m16_a = compute_film_lab_frame_metrics(&cfg_16, 42);
        let m16_b = compute_film_lab_frame_metrics(&cfg_16, 42);
        let m65 = compute_film_lab_frame_metrics(&cfg_65, 42);
        assert_eq!(m16_a, m16_b);
        assert!(m16_a.is_monochrome);
        assert!(!m65.is_monochrome);
        assert!(m16_a.effective_grain_rms > m65.effective_grain_rms);
        assert!(m16_a.halation_red_spread_radius_px > m65.halation_red_spread_radius_px);
    }
}

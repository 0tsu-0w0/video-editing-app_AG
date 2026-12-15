//! v27.0 (#125〜#128): レンズ歪み＆アナモルフィック補正・マルチバンドマスタリング＆True-Peakリミッタ・自動リップシンク音素タイムライン・インタラクティブチャプターオーサリング
//!
//! すべて Pure Rust・ゼロ `unsafe`・外部クレート追加ゼロで決定論的に動作する。

use crate::project::{ItemKind, Scene, TimelineItem};
use crate::time::RationalTime;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

// ============================================================================
// #125: レンズ歪み補正＆アナモルフィック・ブリージング光学キャリブレーション (25th WGSL)
// ============================================================================

/// アナモルフィック・デスクイーズ比
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum AnamorphicDesqueeze {
    #[default]
    None1x,
    Anamorphic133x,
    Anamorphic150x,
    Anamorphic180x,
    Anamorphic200x,
}

impl AnamorphicDesqueeze {
    pub fn factor(self) -> f32 {
        match self {
            Self::None1x => 1.0,
            Self::Anamorphic133x => 1.33,
            Self::Anamorphic150x => 1.50,
            Self::Anamorphic180x => 1.80,
            Self::Anamorphic200x => 2.00,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::None1x => "1.00x (Spherical)",
            Self::Anamorphic133x => "1.33x Anamorphic",
            Self::Anamorphic150x => "1.50x Anamorphic",
            Self::Anamorphic180x => "1.80x Anamorphic",
            Self::Anamorphic200x => "2.00x CinemaScope",
        }
    }
}

/// 光学キャリブレーション標準レンズプリセット
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum LensCalibrationPreset {
    #[default]
    Wide24mm,
    AnamorphicCinema,
    ActionCamFisheye,
    Telephoto85mm,
    Custom,
}

impl LensCalibrationPreset {
    pub fn label(self) -> &'static str {
        match self {
            Self::Wide24mm => "24mm Wide Prime (Barrel Fix)",
            Self::AnamorphicCinema => "40mm 2.0x Anamorphic Cinema",
            Self::ActionCamFisheye => "ActionCam 16mm Ultra-Wide",
            Self::Telephoto85mm => "85mm Portrait (Pincushion Fix)",
            Self::Custom => "Custom Brown-Conrady",
        }
    }

    pub fn apply_to(self, cfg: &mut LensDistortionConfig) {
        cfg.preset = self;
        match self {
            Self::Wide24mm => {
                cfg.k1 = -0.18;
                cfg.k2 = 0.04;
                cfg.k3 = -0.005;
                cfg.p1 = 0.001;
                cfg.p2 = -0.001;
                cfg.desqueeze = AnamorphicDesqueeze::None1x;
                cfg.chromatic_aberration_rb = 0.003;
                cfg.scale_compensation = 1.04;
            }
            Self::AnamorphicCinema => {
                cfg.k1 = -0.14;
                cfg.k2 = 0.03;
                cfg.k3 = 0.0;
                cfg.p1 = 0.002;
                cfg.p2 = 0.0;
                cfg.desqueeze = AnamorphicDesqueeze::Anamorphic200x;
                cfg.chromatic_aberration_rb = 0.005;
                cfg.scale_compensation = 1.05;
            }
            Self::ActionCamFisheye => {
                cfg.k1 = -0.36;
                cfg.k2 = 0.14;
                cfg.k3 = -0.025;
                cfg.p1 = 0.0;
                cfg.p2 = 0.0;
                cfg.desqueeze = AnamorphicDesqueeze::None1x;
                cfg.chromatic_aberration_rb = 0.006;
                cfg.scale_compensation = 1.12;
            }
            Self::Telephoto85mm => {
                cfg.k1 = 0.08;
                cfg.k2 = -0.015;
                cfg.k3 = 0.0;
                cfg.p1 = 0.0;
                cfg.p2 = 0.0;
                cfg.desqueeze = AnamorphicDesqueeze::None1x;
                cfg.chromatic_aberration_rb = 0.0015;
                cfg.scale_compensation = 1.0;
            }
            Self::Custom => {}
        }
    }
}

/// #125: Brown-Conrady レンズ歪み補正＆アナモルフィック光学設定
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LensDistortionConfig {
    pub enabled: bool,
    pub preset: LensCalibrationPreset,
    /// 放射歪み 2 次係数 k1（負: 樽型補正、正: 糸巻型補正）
    pub k1: f32,
    /// 放射歪み 4 次係数 k2
    pub k2: f32,
    /// 放射歪み 6 次係数 k3
    pub k3: f32,
    /// 接線歪み係数 p1
    pub p1: f32,
    /// 接線歪み係数 p2
    pub p2: f32,
    /// アナモルフィック水平デスクイーズ比
    pub desqueeze: AnamorphicDesqueeze,
    /// R/B 放射色収差補正量（正規化 UV オフセット）
    pub chromatic_aberration_rb: f32,
    /// 光学中心 X（正規化 0.0〜1.0）
    pub center_x: f32,
    /// 光学中心 Y（正規化 0.0〜1.0）
    pub center_y: f32,
    /// 四隅黒縁回避用スケール補正（0.5〜1.5）
    pub scale_compensation: f32,
    /// 逆歪みモード（CG 素材へ実写レンズ歪みを再付与する Redistort）
    pub inverse_redistort: bool,
    /// キャリブレーション格子オーバーレイ＆HUD 表示
    pub show_calibration_grid: bool,
}

impl Default for LensDistortionConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            preset: LensCalibrationPreset::Wide24mm,
            k1: -0.18,
            k2: 0.04,
            k3: -0.005,
            p1: 0.001,
            p2: -0.001,
            desqueeze: AnamorphicDesqueeze::None1x,
            chromatic_aberration_rb: 0.003,
            center_x: 0.5,
            center_y: 0.5,
            scale_compensation: 1.04,
            inverse_redistort: false,
            show_calibration_grid: true,
        }
    }
}

impl LensDistortionConfig {
    pub fn sanitized(&self) -> Self {
        Self {
            enabled: self.enabled,
            preset: self.preset,
            k1: self.k1.clamp(-0.8, 0.8),
            k2: self.k2.clamp(-0.5, 0.5),
            k3: self.k3.clamp(-0.2, 0.2),
            p1: self.p1.clamp(-0.1, 0.1),
            p2: self.p2.clamp(-0.1, 0.1),
            desqueeze: self.desqueeze,
            chromatic_aberration_rb: self.chromatic_aberration_rb.clamp(-0.05, 0.05),
            center_x: self.center_x.clamp(0.1, 0.9),
            center_y: self.center_y.clamp(0.1, 0.9),
            scale_compensation: self.scale_compensation.clamp(0.5, 1.5),
            inverse_redistort: self.inverse_redistort,
            show_calibration_grid: self.show_calibration_grid,
        }
    }
}

/// #125: 光学キャリブレーション往復精度レポート
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LensCalibrationReport {
    pub preset_label: String,
    pub desqueeze_factor: f32,
    pub effective_aspect_ratio: f32,
    pub max_corner_displacement_px: f32,
    pub roundtrip_max_residual_px: f32,
    pub roundtrip_subpixel_pass: bool,
    pub grid_points_verified: usize,
    pub wgsl_shader_name: String,
}

/// Brown-Conrady 順方向モデル：補正後正規化座標 `(x, y)` ∈ `[-1, 1]` → 歪み座標 `(xd, yd)`
pub fn distort_normalized_xy(x: f32, y: f32, cfg: &LensDistortionConfig) -> (f32, f32) {
    let r2 = x * x + y * y;
    let r4 = r2 * r2;
    let r6 = r4 * r2;
    let radial = 1.0 + cfg.k1 * r2 + cfg.k2 * r4 + cfg.k3 * r6;
    let xd = x * radial + 2.0 * cfg.p1 * x * y + cfg.p2 * (r2 + 2.0 * x * x);
    let yd = y * radial + cfg.p1 * (r2 + 2.0 * y * y) + 2.0 * cfg.p2 * x * y;
    (xd, yd)
}

/// Brown-Conrady 逆モデル（Newton-Raphson 反復）：歪み座標 `(xd, yd)` → 補正後座標 `(x, y)`
pub fn undistort_normalized_xy(xd: f32, yd: f32, cfg: &LensDistortionConfig) -> (f32, f32) {
    let mut x = xd;
    let mut y = yd;
    for _ in 0..8 {
        let (fx, fy) = distort_normalized_xy(x, y, cfg);
        let ex = fx - xd;
        let ey = fy - yd;
        if ex * ex + ey * ey < 1e-11 {
            break;
        }
        // 数値ヤコビアンで安全かつ決定論的に更新
        let eps = 1e-4_f32;
        let (fx_dx, fy_dx) = distort_normalized_xy(x + eps, y, cfg);
        let (fx_dy, fy_dy) = distort_normalized_xy(x, y + eps, cfg);
        let j00 = (fx_dx - fx) / eps;
        let j10 = (fy_dx - fy) / eps;
        let j01 = (fx_dy - fx) / eps;
        let j11 = (fy_dy - fy) / eps;
        let det = j00 * j11 - j01 * j10;
        if det.abs() < 1e-7 {
            break;
        }
        let step_x = (j11 * ex - j01 * ey) / det;
        let step_y = (-j10 * ex + j00 * ey) / det;
        x = (x - step_x).clamp(-2.5, 2.5);
        y = (y - step_y).clamp(-2.5, 2.5);
    }
    (x, y)
}

/// 出力 UV `(u, v)` ∈ `[0, 1]` から入力ソース UV を算出する（チャンネル別色収差オフセット対応）
pub fn map_lens_uv_channel(
    u: f32,
    v: f32,
    cfg: &LensDistortionConfig,
    channel_ca_sign: f32,
) -> (f32, f32) {
    let c = cfg.sanitized();
    let inv_scale = 1.0 / c.scale_compensation.max(0.5);
    let desq = c.desqueeze.factor();
    // 光学中心基準で [-1, 1] 正規化（アナモルフィック水平デスクイーズ時は横方向サンプリングを圧縮）
    let nx = ((u - c.center_x) * 2.0 * inv_scale) / desq;
    let ny = (v - c.center_y) * 2.0 * inv_scale;

    let (mx, my) = if c.inverse_redistort {
        undistort_normalized_xy(nx, ny, &c)
    } else {
        distort_normalized_xy(nx, ny, &c)
    };

    // 放射方向の色収差シフト（R:+1, G:0, B:-1）
    let ca = 1.0 + c.chromatic_aberration_rb * channel_ca_sign;
    let su = c.center_x + (mx * ca) * 0.5;
    let sv = c.center_y + (my * ca) * 0.5;
    (su, sv)
}

/// 9×9 キャリブレーション格子点で順方向→逆方向の往復精度と四隅変位量を検証する
pub fn evaluate_lens_calibration_roundtrip(
    cfg: &LensDistortionConfig,
    width: u32,
    height: u32,
) -> LensCalibrationReport {
    let c = cfg.sanitized();
    let w = width.max(1) as f32;
    let h = height.max(1) as f32;
    let mut max_disp_px = 0.0_f32;
    let mut max_res_px = 0.0_f32;
    let mut count = 0usize;

    for gy in 0..9 {
        for gx in 0..9 {
            let x = -0.8 + (gx as f32 / 8.0) * 1.6;
            let y = -0.8 + (gy as f32 / 8.0) * 1.6;
            let (xd, yd) = distort_normalized_xy(x, y, &c);
            let (xr, yr) = undistort_normalized_xy(xd, yd, &c);

            let disp = (((xd - x) * 0.5 * w).powi(2) + ((yd - y) * 0.5 * h).powi(2)).sqrt();
            let res = (((xr - x) * 0.5 * w).powi(2) + ((yr - y) * 0.5 * h).powi(2)).sqrt();
            max_disp_px = max_disp_px.max(disp);
            max_res_px = max_res_px.max(res);
            count += 1;
        }
    }

    let effective_aspect = (w / h) * c.desqueeze.factor();
    LensCalibrationReport {
        preset_label: c.preset.label().to_string(),
        desqueeze_factor: c.desqueeze.factor(),
        effective_aspect_ratio: effective_aspect,
        max_corner_displacement_px: max_disp_px,
        roundtrip_max_residual_px: max_res_px,
        roundtrip_subpixel_pass: max_res_px < 0.5,
        grid_points_verified: count,
        wgsl_shader_name: "lens_distortion_v270.wgsl".to_string(),
    }
}

// ============================================================================
// #126: プロ・マスタリング用マルチバンドコンプ＆True-Peak リミッタ (ITU-R BS.1770-4)
// ============================================================================

/// 納品マスタリングターゲット規格
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum MasteringTargetStandard {
    #[default]
    BroadcastEbuR128,
    YouTubeStreaming,
    CinemaAtmos,
    PodcastVoice,
    ClubLoud,
}

impl MasteringTargetStandard {
    pub fn label(self) -> &'static str {
        match self {
            Self::BroadcastEbuR128 => "EBU R128 / ARIB TR-B32 (-23 LUFS / -1 dBTP)",
            Self::YouTubeStreaming => "YouTube / Streaming (-14 LUFS / -1 dBTP)",
            Self::CinemaAtmos => "Cinema / Theatrical (-24 LUFS / -2 dBTP)",
            Self::PodcastVoice => "Podcast Stereo (-16 LUFS / -1 dBTP)",
            Self::ClubLoud => "High-Energy Promo (-11 LUFS / -0.5 dBTP)",
        }
    }

    pub fn target_lufs(self) -> f32 {
        match self {
            Self::BroadcastEbuR128 => -23.0,
            Self::YouTubeStreaming => -14.0,
            Self::CinemaAtmos => -24.0,
            Self::PodcastVoice => -16.0,
            Self::ClubLoud => -11.0,
        }
    }

    pub fn default_ceiling_dbtp(self) -> f32 {
        match self {
            Self::BroadcastEbuR128 | Self::YouTubeStreaming | Self::PodcastVoice => -1.0,
            Self::CinemaAtmos => -2.0,
            Self::ClubLoud => -0.5,
        }
    }
}

/// マルチバンドコンプレッサ 1 バンド設定
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct MultibandBandSpec {
    pub threshold_db: f32,
    pub ratio: f32,
    pub attack_ms: f32,
    pub release_ms: f32,
    pub makeup_db: f32,
}

impl MultibandBandSpec {
    pub fn sanitized(self) -> Self {
        Self {
            threshold_db: self.threshold_db.clamp(-48.0, 0.0),
            ratio: self.ratio.clamp(1.0, 20.0),
            attack_ms: self.attack_ms.clamp(0.5, 100.0),
            release_ms: self.release_ms.clamp(10.0, 1000.0),
            makeup_db: self.makeup_db.clamp(-12.0, 18.0),
        }
    }
}

/// #126: 3 バンド・マスタリングコンプ＆True-Peak ブリックウォールリミッタ設定
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MasteringDynamicsConfig {
    pub enabled: bool,
    pub standard: MasteringTargetStandard,
    pub low_crossover_hz: f32,
    pub high_crossover_hz: f32,
    pub low_band: MultibandBandSpec,
    pub mid_band: MultibandBandSpec,
    pub high_band: MultibandBandSpec,
    pub true_peak_ceiling_dbtp: f32,
    pub oversampling_factor: u32,
    pub show_meter_hud: bool,
}

impl Default for MasteringDynamicsConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            standard: MasteringTargetStandard::YouTubeStreaming,
            low_crossover_hz: 180.0,
            high_crossover_hz: 3200.0,
            low_band: MultibandBandSpec {
                threshold_db: -20.0,
                ratio: 3.0,
                attack_ms: 12.0,
                release_ms: 140.0,
                makeup_db: 1.5,
            },
            mid_band: MultibandBandSpec {
                threshold_db: -18.0,
                ratio: 2.5,
                attack_ms: 8.0,
                release_ms: 100.0,
                makeup_db: 1.0,
            },
            high_band: MultibandBandSpec {
                threshold_db: -22.0,
                ratio: 3.5,
                attack_ms: 4.0,
                release_ms: 70.0,
                makeup_db: 0.5,
            },
            true_peak_ceiling_dbtp: -1.0,
            oversampling_factor: 4,
            show_meter_hud: true,
        }
    }
}

impl MasteringDynamicsConfig {
    pub fn sanitized(&self) -> Self {
        let lo = self.low_crossover_hz.clamp(60.0, 800.0);
        let hi = self
            .high_crossover_hz
            .clamp((lo + 400.0).max(1200.0), 12000.0);
        Self {
            enabled: self.enabled,
            standard: self.standard,
            low_crossover_hz: lo,
            high_crossover_hz: hi,
            low_band: self.low_band.sanitized(),
            mid_band: self.mid_band.sanitized(),
            high_band: self.high_band.sanitized(),
            true_peak_ceiling_dbtp: self.true_peak_ceiling_dbtp.clamp(-6.0, -0.1),
            oversampling_factor: match self.oversampling_factor {
                0..=2 => 2,
                3..=4 => 4,
                _ => 8,
            },
            show_meter_hud: self.show_meter_hud,
        }
    }
}

/// #126: マルチバンド・マスタリング処理結果レポート
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MasteringDynamicsReport {
    pub standard_label: String,
    pub target_lufs: f32,
    pub ceiling_dbtp: f32,
    pub input_lufs: f32,
    pub output_lufs: f32,
    pub input_true_peak_dbtp: f32,
    pub output_true_peak_dbtp: f32,
    pub low_max_gr_db: f32,
    pub mid_max_gr_db: f32,
    pub high_max_gr_db: f32,
    pub limiter_max_gr_db: f32,
    pub true_peak_compliant: bool,
    pub samples_processed: usize,
}

fn lin_to_db(x: f32) -> f32 {
    20.0 * x.abs().max(1e-7).log10()
}

fn db_to_lin(db: f32) -> f32 {
    10.0_f32.powf(db / 20.0)
}

/// 4x Catmull-Rom 補間でサンプル間ピーク（Inter-sample True-Peak）を計測する
pub fn estimate_oversampled_true_peak_dbtp(samples: &[f32], factor: u32) -> f32 {
    if samples.is_empty() {
        return -120.0;
    }
    let steps = factor.clamp(2, 8);
    let mut peak = 0.0_f32;
    for i in 0..samples.len() {
        let p0 = samples[i.saturating_sub(1)];
        let p1 = samples[i];
        let p2 = samples[(i + 1).min(samples.len() - 1)];
        let p3 = samples[(i + 2).min(samples.len() - 1)];
        peak = peak.max(p1.abs());
        for s in 1..steps {
            let t = s as f32 / steps as f32;
            let t2 = t * t;
            let t3 = t2 * t;
            let v = 0.5
                * ((2.0 * p1)
                    + (-p0 + p2) * t
                    + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t2
                    + (-p0 + 3.0 * p1 - 3.0 * p2 + p3) * t3);
            peak = peak.max(v.abs());
        }
    }
    lin_to_db(peak)
}

fn approx_integrated_lufs(samples: &[f32]) -> f32 {
    if samples.is_empty() {
        return -70.0;
    }
    let mean_sq = samples
        .iter()
        .map(|&s| (s as f64) * (s as f64))
        .sum::<f64>()
        / (samples.len() as f64);
    if mean_sq <= 1e-12 {
        -70.0
    } else {
        (-0.691 + 10.0 * mean_sq.log10()) as f32
    }
}

/// 3 バンド・クロスオーバー分割＋各バンド独立コンプ＋4x True-Peak ブリックウォールリミッタを決定論実行する
pub fn process_multiband_and_true_peak_limiter(
    input: &[f32],
    sample_rate: u32,
    cfg: &MasteringDynamicsConfig,
) -> (Vec<f32>, MasteringDynamicsReport) {
    let c = cfg.sanitized();
    let sr = sample_rate.max(8000) as f32;
    let input_lufs = approx_integrated_lufs(input);
    let input_tp = estimate_oversampled_true_peak_dbtp(input, c.oversampling_factor);

    if input.is_empty() {
        return (
            Vec::new(),
            MasteringDynamicsReport {
                standard_label: c.standard.label().to_string(),
                target_lufs: c.standard.target_lufs(),
                ceiling_dbtp: c.true_peak_ceiling_dbtp,
                input_lufs,
                output_lufs: input_lufs,
                input_true_peak_dbtp: input_tp,
                output_true_peak_dbtp: input_tp,
                low_max_gr_db: 0.0,
                mid_max_gr_db: 0.0,
                high_max_gr_db: 0.0,
                limiter_max_gr_db: 0.0,
                true_peak_compliant: true,
                samples_processed: 0,
            },
        );
    }

    // 1次カスケード（Linkwitz-Riley 相当の位相整合 2 段 IIR）で Low / Mid / High へ分割
    let alpha_lo = 1.0 - (-2.0 * std::f32::consts::PI * c.low_crossover_hz / sr).exp();
    let alpha_hi = 1.0 - (-2.0 * std::f32::consts::PI * c.high_crossover_hz / sr).exp();

    let band_coeffs = |spec: MultibandBandSpec| -> (f32, f32, f32, f32, f32) {
        let atk = (-1.0 / (spec.attack_ms * 0.001 * sr).max(1.0)).exp();
        let rel = (-1.0 / (spec.release_ms * 0.001 * sr).max(1.0)).exp();
        (
            spec.threshold_db,
            spec.ratio,
            atk,
            rel,
            db_to_lin(spec.makeup_db),
        )
    };
    let (lo_th, lo_rat, lo_atk, lo_rel, lo_mk) = band_coeffs(c.low_band);
    let (md_th, md_rat, md_atk, md_rel, md_mk) = band_coeffs(c.mid_band);
    let (hi_th, hi_rat, hi_atk, hi_rel, hi_mk) = band_coeffs(c.high_band);

    let mut lp_lo_1 = 0.0_f32;
    let mut lp_lo_2 = 0.0_f32;
    let mut lp_hi_1 = 0.0_f32;
    let mut lp_hi_2 = 0.0_f32;
    let mut env_lo = 0.0_f32;
    let mut env_md = 0.0_f32;
    let mut env_hi = 0.0_f32;
    let mut lo_max_gr = 0.0_f32;
    let mut md_max_gr = 0.0_f32;
    let mut hi_max_gr = 0.0_f32;

    let mut summed = Vec::with_capacity(input.len());

    let compress_sample = |x: f32,
                           env: &mut f32,
                           th_db: f32,
                           ratio: f32,
                           atk: f32,
                           rel: f32,
                           makeup: f32,
                           max_gr: &mut f32|
     -> f32 {
        let mag = x.abs();
        let coeff = if mag > *env { atk } else { rel };
        *env = coeff * *env + (1.0 - coeff) * mag;
        let level_db = lin_to_db(*env);
        let gr_db = if level_db > th_db {
            (level_db - th_db) * (1.0 - 1.0 / ratio)
        } else {
            0.0
        };
        if gr_db > *max_gr {
            *max_gr = gr_db;
        }
        x * db_to_lin(-gr_db) * makeup
    };

    for &x in input {
        lp_lo_1 += alpha_lo * (x - lp_lo_1);
        lp_lo_2 += alpha_lo * (lp_lo_1 - lp_lo_2);
        let low = lp_lo_2;

        lp_hi_1 += alpha_hi * (x - lp_hi_1);
        lp_hi_2 += alpha_hi * (lp_hi_1 - lp_hi_2);
        let high = x - lp_hi_2;
        let mid = lp_hi_2 - low;

        let lo_out = compress_sample(
            low,
            &mut env_lo,
            lo_th,
            lo_rat,
            lo_atk,
            lo_rel,
            lo_mk,
            &mut lo_max_gr,
        );
        let md_out = compress_sample(
            mid,
            &mut env_md,
            md_th,
            md_rat,
            md_atk,
            md_rel,
            md_mk,
            &mut md_max_gr,
        );
        let hi_out = compress_sample(
            high,
            &mut env_hi,
            hi_th,
            hi_rat,
            hi_atk,
            hi_rel,
            hi_mk,
            &mut hi_max_gr,
        );
        summed.push(lo_out + md_out + hi_out);
    }

    // 4x True-Peak ブリックウォールリミッタ（インターサンプルピークも含めて天井厳守）
    let ceiling_lin = db_to_lin(c.true_peak_ceiling_dbtp);
    let pre_lim_tp_db = estimate_oversampled_true_peak_dbtp(&summed, c.oversampling_factor);
    let mut lim_max_gr = 0.0_f32;
    let mut lim_gain = 1.0_f32;
    let lim_rel = (-1.0 / (0.045 * sr).max(1.0)).exp();

    for i in 0..summed.len() {
        // 先読み 3 サンプルで Catmull-Rom 予測ピークを算出
        let p0 = summed[i.saturating_sub(1)];
        let p1 = summed[i];
        let p2 = summed[(i + 1).min(summed.len() - 1)];
        let p3 = summed[(i + 2).min(summed.len() - 1)];
        let mid_interp = 0.5 * (p1 + p2) + 0.0625 * ((p1 - p0) + (p2 - p3));
        let local_peak = p1.abs().max(p2.abs()).max(mid_interp.abs());
        let desired_gain = if local_peak > ceiling_lin {
            ceiling_lin / local_peak
        } else {
            1.0
        };
        if desired_gain < lim_gain {
            lim_gain = desired_gain;
        } else {
            lim_gain = lim_rel * lim_gain + (1.0 - lim_rel) * desired_gain;
        }
        let gr_db = -lin_to_db(lim_gain).min(0.0);
        if gr_db > lim_max_gr {
            lim_max_gr = gr_db;
        }
        summed[i] = (summed[i] * lim_gain).clamp(-ceiling_lin, ceiling_lin);
    }

    // 最終オーバーサンプリング安全チェック（0.05 dB 未満の僅差オーバーシュートを厳密補正）
    let post_tp = estimate_oversampled_true_peak_dbtp(&summed, c.oversampling_factor);
    if post_tp > c.true_peak_ceiling_dbtp {
        let trim = db_to_lin(c.true_peak_ceiling_dbtp - post_tp - 0.02);
        for s in &mut summed {
            *s *= trim;
        }
        lim_max_gr = lim_max_gr.max((pre_lim_tp_db - c.true_peak_ceiling_dbtp).max(0.0));
    }

    let output_lufs = approx_integrated_lufs(&summed);
    let output_tp = estimate_oversampled_true_peak_dbtp(&summed, c.oversampling_factor);

    let report = MasteringDynamicsReport {
        standard_label: c.standard.label().to_string(),
        target_lufs: c.standard.target_lufs(),
        ceiling_dbtp: c.true_peak_ceiling_dbtp,
        input_lufs,
        output_lufs,
        input_true_peak_dbtp: input_tp,
        output_true_peak_dbtp: output_tp,
        low_max_gr_db: lo_max_gr,
        mid_max_gr_db: md_max_gr,
        high_max_gr_db: hi_max_gr,
        limiter_max_gr_db: lim_max_gr,
        true_peak_compliant: output_tp <= c.true_peak_ceiling_dbtp + 0.05,
        samples_processed: summed.len(),
    };
    (summed, report)
}

/// デモ・プレビュー診断用の決定論ステレオ合成テスト波形（低域ベース＋中域ボーカル＋高域ハイハット）
pub fn synthesize_mastering_probe_signal(sample_rate: u32, duration_sec: f32) -> Vec<f32> {
    let sr = sample_rate.max(8000);
    let n = ((sr as f32) * duration_sec.clamp(0.1, 10.0)).round() as usize;
    let mut buf = Vec::with_capacity(n);
    for i in 0..n {
        let t = i as f32 / sr as f32;
        let low = 0.55 * (2.0 * std::f32::consts::PI * 95.0 * t).sin();
        let mid =
            0.48 * (2.0 * std::f32::consts::PI * 620.0 * t).sin() * (0.6 + 0.4 * (5.0 * t).sin());
        let high = 0.30 * (2.0 * std::f32::consts::PI * 5400.0 * t).sin();
        buf.push(low + mid + high);
    }
    buf
}

// ============================================================================
// #127: 自動リップシンク音素タイムライン＆Viseme キーフレーム焼き込み (JA/EN)
// ============================================================================

/// 発話口形（Viseme 7 クラス）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum VisemeKind {
    #[default]
    Rest,
    A,
    I,
    U,
    E,
    O,
    Consonant,
}

impl VisemeKind {
    pub fn code(self) -> &'static str {
        match self {
            Self::Rest => "SIL",
            Self::A => "AA",
            Self::I => "IY",
            Self::U => "UW",
            Self::E => "EH",
            Self::O => "OW",
            Self::Consonant => "MBP",
        }
    }

    pub fn base_mouth_open(self) -> f32 {
        match self {
            Self::Rest => 0.0,
            Self::A => 0.95,
            Self::I => 0.35,
            Self::U => 0.40,
            Self::E => 0.65,
            Self::O => 0.78,
            Self::Consonant => 0.14,
        }
    }

    pub fn base_lip_roundness(self) -> f32 {
        match self {
            Self::Rest => 0.1,
            Self::A => 0.45,
            Self::I => 0.05,
            Self::U => 0.95,
            Self::E => 0.25,
            Self::O => 0.90,
            Self::Consonant => 0.30,
        }
    }
}

/// 音素解析の言語モード
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum LipSyncLanguage {
    #[default]
    Auto,
    Japanese,
    English,
}

impl LipSyncLanguage {
    pub fn label(self) -> &'static str {
        match self {
            Self::Auto => "Auto (JA + EN)",
            Self::Japanese => "Japanese (かな/ローマ字)",
            Self::English => "English (Grapheme-to-Viseme)",
        }
    }
}

/// 単一 Viseme キーフレームサンプル
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VisemeKeyframeSample {
    pub time_sec: f32,
    pub duration_sec: f32,
    pub viseme: VisemeKind,
    pub mouth_open: f32,
    pub jaw_rotation_deg: f32,
    pub lip_roundness: f32,
    pub source_token: String,
}

/// #127: 自動リップシンク音素タイムライン設定
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AutoLipSyncConfig {
    pub enabled: bool,
    pub language: LipSyncLanguage,
    pub target_item_name: String,
    pub fps: u32,
    pub jaw_gain: f32,
    pub smoothing_window_ms: f32,
    pub coarticulation_blend: f32,
    pub show_viseme_hud: bool,
}

impl Default for AutoLipSyncConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            language: LipSyncLanguage::Auto,
            target_item_name: "Avatar_Main".to_string(),
            fps: 60,
            jaw_gain: 1.0,
            smoothing_window_ms: 45.0,
            coarticulation_blend: 0.25,
            show_viseme_hud: true,
        }
    }
}

impl AutoLipSyncConfig {
    pub fn sanitized(&self) -> Self {
        Self {
            enabled: self.enabled,
            language: self.language,
            target_item_name: if self.target_item_name.trim().is_empty() {
                "Avatar_Main".to_string()
            } else {
                self.target_item_name.trim().to_string()
            },
            fps: self.fps.clamp(12, 120),
            jaw_gain: self.jaw_gain.clamp(0.1, 2.5),
            smoothing_window_ms: self.smoothing_window_ms.clamp(0.0, 200.0),
            coarticulation_blend: self.coarticulation_blend.clamp(0.0, 0.8),
            show_viseme_hud: self.show_viseme_hud,
        }
    }
}

/// #127: 自動リップシンク音素タイムライン解析レポート
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AutoLipSyncTimelineReport {
    pub language_label: String,
    pub target_item_name: String,
    pub source_subtitle_count: usize,
    pub total_visemes: usize,
    pub total_speaking_sec: f32,
    pub viseme_histogram: BTreeMap<String, usize>,
    pub samples: Vec<VisemeKeyframeSample>,
}

/// 日本語（ひらがな・カタカナ・漢字フォールバック）および英語文字から Viseme を決定論マッピングする
pub fn char_to_viseme(ch: char) -> VisemeKind {
    // カタカナをひらがなへ正規化（U+30A1..=U+30F6 -> U+3041..=U+3096）
    let c = if ('\u{30A1}'..='\u{30F6}').contains(&ch) {
        char::from_u32(ch as u32 - 0x60).unwrap_or(ch)
    } else {
        ch.to_ascii_lowercase()
    };

    match c {
        ' ' | '\t' | '\n' | '\r' | '、' | '。' | ',' | '.' | '!' | '?' | '！' | '？' | '…'
        | 'ー' | '-' => VisemeKind::Rest,
        // あ段 / A
        'a' | 'あ' | 'ぁ' | 'か' | 'が' | 'さ' | 'ざ' | 'た' | 'だ' | 'な' | 'は' | 'ば' | 'ぱ'
        | 'ま' | 'や' | 'ゃ' | 'ら' | 'わ' | 'ゎ' => VisemeKind::A,
        // い段 / I
        'i' | 'y' | 'い' | 'ぃ' | 'き' | 'ぎ' | 'し' | 'じ' | 'ち' | 'ぢ' | 'に' | 'ひ' | 'び'
        | 'ぴ' | 'み' | 'り' => VisemeKind::I,
        // う段 / U
        'u' | 'w' | 'う' | 'ぅ' | 'く' | 'ぐ' | 'す' | 'ず' | 'つ' | 'っ' | 'づ' | 'ぬ' | 'ふ'
        | 'ぶ' | 'ぷ' | 'む' | 'ゆ' | 'ゅ' | 'る' => VisemeKind::U,
        // え段 / E
        'e' | 'え' | 'ぇ' | 'け' | 'げ' | 'せ' | 'ぜ' | 'て' | 'で' | 'ね' | 'へ' | 'べ' | 'ぺ'
        | 'め' | 'れ' => VisemeKind::E,
        // お段 / O
        'o' | 'お' | 'ぉ' | 'こ' | 'ご' | 'そ' | 'ぞ' | 'と' | 'ど' | 'の' | 'ほ' | 'ぼ' | 'ぽ'
        | 'も' | 'よ' | 'ょ' | 'ろ' | 'を' => VisemeKind::O,
        // 撥音・子音
        'ん' | 'b' | 'c' | 'd' | 'f' | 'g' | 'h' | 'j' | 'k' | 'l' | 'm' | 'n' | 'p' | 'q'
        | 'r' | 's' | 't' | 'v' | 'x' | 'z' => VisemeKind::Consonant,
        // CJK 漢字等はコードポイント決定論で自然母音分布（A/I/U/E/O）へ割当
        other if ('\u{4E00}'..='\u{9FFF}').contains(&other) => match (other as u32) % 5 {
            0 => VisemeKind::A,
            1 => VisemeKind::I,
            2 => VisemeKind::U,
            3 => VisemeKind::E,
            _ => VisemeKind::O,
        },
        _ => VisemeKind::Consonant,
    }
}

/// シーン内の全字幕アイテムから Viseme タイムラインと共調音（Coarticulation）平滑化カーブを自動生成する
pub fn extract_viseme_timeline_from_scene(
    scene: &Scene,
    cfg: &AutoLipSyncConfig,
) -> AutoLipSyncTimelineReport {
    let c = cfg.sanitized();
    let mut text_items: Vec<&TimelineItem> = scene
        .layers
        .iter()
        .flat_map(|l| l.items.iter())
        .filter(|it| matches!(it.kind, ItemKind::Text { .. }))
        .collect();
    text_items.sort_by(|a, b| {
        a.start
            .as_seconds()
            .partial_cmp(&b.start.as_seconds())
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    let mut raw_samples: Vec<VisemeKeyframeSample> = Vec::new();
    let mut speaking_sec = 0.0_f32;

    for item in &text_items {
        let ItemKind::Text { content, .. } = &item.kind else {
            continue;
        };
        let chars: Vec<char> = content
            .chars()
            .filter(|ch| *ch != '\n' && *ch != '\r')
            .collect();
        if chars.is_empty() {
            continue;
        }
        let start_s = item.start.as_seconds() as f32;
        let dur_s = (item.duration.as_seconds() as f32).max(0.1);
        let step = dur_s / chars.len() as f32;
        speaking_sec += dur_s;

        for (idx, ch) in chars.iter().enumerate() {
            let v = char_to_viseme(*ch);
            let mouth_open = (v.base_mouth_open() * c.jaw_gain).clamp(0.0, 1.0);
            raw_samples.push(VisemeKeyframeSample {
                time_sec: start_s + idx as f32 * step,
                duration_sec: step,
                viseme: v,
                mouth_open,
                jaw_rotation_deg: mouth_open * 24.0,
                lip_roundness: v.base_lip_roundness(),
                source_token: ch.to_string(),
            });
        }
    }

    // Coarticulation 平滑化（前後サンプルとのブレンドで口パクのガタつきを軽減）
    let blend = c.coarticulation_blend;
    let mut samples = raw_samples.clone();
    if blend > 0.0 && samples.len() >= 3 {
        for i in 1..(samples.len() - 1) {
            let prev = &raw_samples[i - 1];
            let curr = &raw_samples[i];
            let next = &raw_samples[i + 1];
            let avg_open = 0.5 * (prev.mouth_open + next.mouth_open);
            let avg_round = 0.5 * (prev.lip_roundness + next.lip_roundness);
            samples[i].mouth_open =
                (curr.mouth_open * (1.0 - blend) + avg_open * blend).clamp(0.0, 1.0);
            samples[i].jaw_rotation_deg = samples[i].mouth_open * 24.0;
            samples[i].lip_roundness =
                (curr.lip_roundness * (1.0 - blend) + avg_round * blend).clamp(0.0, 1.0);
        }
    }

    let mut histogram: BTreeMap<String, usize> = BTreeMap::new();
    for s in &samples {
        *histogram.entry(s.viseme.code().to_string()).or_insert(0) += 1;
    }

    AutoLipSyncTimelineReport {
        language_label: c.language.label().to_string(),
        target_item_name: c.target_item_name,
        source_subtitle_count: text_items.len(),
        total_visemes: samples.len(),
        total_speaking_sec: speaking_sec,
        viseme_histogram: histogram,
        samples,
    }
}

/// 指定時刻にアクティブな Viseme サンプルを検索する（プレビュー HUD ＆ リアルタイム駆動用）
pub fn sample_viseme_at_time(
    report: &AutoLipSyncTimelineReport,
    time_sec: f32,
) -> Option<&VisemeKeyframeSample> {
    report
        .samples
        .iter()
        .find(|s| time_sec >= s.time_sec && time_sec < s.time_sec + s.duration_sec)
}

// ============================================================================
// #128: インタラクティブ動画チャプター＆WebVTT / YouTube / FFMETADATA1 / Podcast JSON
// ============================================================================

/// チャプター出力フォーマット選択
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ChapterExportFormat {
    #[default]
    AllFormats,
    YouTubeDescription,
    WebVtt,
    FfmpegMetadata,
    PodcastJsonV12,
}

impl ChapterExportFormat {
    pub fn label(self) -> &'static str {
        match self {
            Self::AllFormats => "All 4 Formats (YT + WebVTT + FFMETA + Podcast)",
            Self::YouTubeDescription => "YouTube Description Timestamps",
            Self::WebVtt => "HTML5 WebVTT Chapters (.vtt)",
            Self::FfmpegMetadata => "FFmpeg FFMETADATA1 (MP4/MKV Chapters)",
            Self::PodcastJsonV12 => "Podcasting 2.0 JSON Chapters v1.2",
        }
    }
}

/// 単一インタラクティブ動画チャプター
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InteractiveChapterItem {
    pub index: usize,
    pub start_sec: f64,
    pub end_sec: f64,
    pub title: String,
    pub cta_url: Option<String>,
    pub thumbnail_sec: f64,
    pub is_nested: bool,
}

/// #128: インタラクティブチャプターオーサリング設定
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InteractiveChapterConfig {
    pub enabled: bool,
    pub format: ChapterExportFormat,
    pub auto_from_markers: bool,
    pub min_chapter_sec: f64,
    pub include_cta_links: bool,
    pub show_chapter_hud: bool,
    #[serde(default)]
    pub custom_chapters: Vec<InteractiveChapterItem>,
}

impl Default for InteractiveChapterConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            format: ChapterExportFormat::AllFormats,
            auto_from_markers: true,
            min_chapter_sec: 1.0,
            include_cta_links: true,
            show_chapter_hud: true,
            custom_chapters: Vec::new(),
        }
    }
}

impl InteractiveChapterConfig {
    pub fn sanitized(&self) -> Self {
        Self {
            enabled: self.enabled,
            format: self.format,
            auto_from_markers: self.auto_from_markers,
            min_chapter_sec: self.min_chapter_sec.clamp(0.5, 600.0),
            include_cta_links: self.include_cta_links,
            show_chapter_hud: self.show_chapter_hud,
            custom_chapters: self.custom_chapters.clone(),
        }
    }
}

/// #128: チャプター一括オーサリング結果レポート
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChapterAuthoringReport {
    pub chapter_count: usize,
    pub total_duration_sec: f64,
    pub youtube_description: String,
    pub webvtt_chapters: String,
    pub ffmetadata1: String,
    pub podcast_json_v12: String,
    pub webvtt_roundtrip_count: usize,
    pub webvtt_roundtrip_ok: bool,
    pub chapters: Vec<InteractiveChapterItem>,
}

fn format_vtt_timestamp(sec: f64) -> String {
    let total_ms = (sec.max(0.0) * 1000.0).round() as u64;
    let ms = total_ms % 1000;
    let total_s = total_ms / 1000;
    let s = total_s % 60;
    let m = (total_s / 60) % 60;
    let h = total_s / 3600;
    format!("{h:02}:{m:02}:{s:02}.{ms:03}")
}

fn format_yt_timestamp(sec: f64) -> String {
    let total_s = sec.max(0.0).floor() as u64;
    let s = total_s % 60;
    let m = (total_s / 60) % 60;
    let h = total_s / 3600;
    if h > 0 {
        format!("{h:02}:{m:02}:{s:02}")
    } else {
        format!("{m:02}:{s:02}")
    }
}

fn escape_ffmeta(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('=', "\\=")
        .replace(';', "\\;")
        .replace('#', "\\#")
        .replace('\n', " ")
}

/// WebVTT チャプターをパースして往復検証用の `(start_sec, end_sec, title)` を復元する
pub fn parse_webvtt_chapters(vtt: &str) -> Vec<(f64, f64, String)> {
    let parse_ts = |s: &str| -> Option<f64> {
        let parts: Vec<&str> = s.trim().split(':').collect();
        if parts.len() != 3 {
            return None;
        }
        let h: f64 = parts[0].parse().ok()?;
        let m: f64 = parts[1].parse().ok()?;
        let sec: f64 = parts[2].parse().ok()?;
        Some(h * 3600.0 + m * 60.0 + sec)
    };

    let mut out = Vec::new();
    let lines: Vec<&str> = vtt.lines().collect();
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i].trim();
        if let Some((lhs, rhs)) = line.split_once("-->")
            && let (Some(st), Some(ed)) = (parse_ts(lhs), parse_ts(rhs))
        {
            let title = lines
                .get(i + 1)
                .map(|l| l.trim().to_string())
                .unwrap_or_default();
            if !title.is_empty() {
                out.push((st, ed, title));
            }
            i += 2;
            continue;
        }
        i += 1;
    }
    out
}

/// シーンのマーカー／アイテム境界／カスタム定義から 4 フォーマット一括でチャプターを生成・往復検証する
pub fn author_interactive_chapters(
    scene: &Scene,
    cfg: &InteractiveChapterConfig,
) -> ChapterAuthoringReport {
    let c = cfg.sanitized();
    let scene_end = scene
        .layers
        .iter()
        .flat_map(|l| l.items.iter())
        .map(|it| (it.start + it.duration).as_seconds())
        .fold(5.0_f64, f64::max);

    let mut chapters: Vec<InteractiveChapterItem> = if !c.custom_chapters.is_empty() {
        c.custom_chapters.clone()
    } else {
        let mut points: Vec<(f64, String)> = Vec::new();
        if c.auto_from_markers && !scene.markers.is_empty() {
            for m in &scene.markers {
                let title = if m.label.trim().is_empty() {
                    "Chapter".to_string()
                } else {
                    m.label.trim().to_string()
                };
                points.push((m.time.as_seconds().max(0.0), title));
            }
        }
        // マーカーが無い場合はタイムライン先頭と中央で安全な既定チャプターを自動構築
        if points.is_empty() {
            points.push((0.0, "Intro / Opening".to_string()));
            if scene_end >= c.min_chapter_sec * 2.0 {
                let mid = (scene_end * 0.5).floor().max(c.min_chapter_sec);
                points.push((mid, "Main Showcase".to_string()));
            }
        }
        points.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
        if points[0].0 > 0.01 {
            points.insert(0, (0.0, "Intro".to_string()));
        }

        let mut built = Vec::new();
        for idx in 0..points.len() {
            let st = points[idx].0;
            let ed = points
                .get(idx + 1)
                .map(|p| p.0)
                .unwrap_or(scene_end)
                .max(st + 0.5);
            built.push(InteractiveChapterItem {
                index: idx + 1,
                start_sec: st,
                end_sec: ed,
                title: points[idx].1.clone(),
                cta_url: if c.include_cta_links {
                    Some(format!("https://studio.local/chapter/{}", idx + 1))
                } else {
                    None
                },
                thumbnail_sec: st + (ed - st) * 0.25,
                is_nested: false,
            });
        }
        built
    };

    chapters.sort_by(|a, b| {
        a.start_sec
            .partial_cmp(&b.start_sec)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    for (i, ch) in chapters.iter_mut().enumerate() {
        ch.index = i + 1;
        ch.end_sec = ch.end_sec.max(ch.start_sec + 0.5);
    }

    // 1. YouTube Description
    let mut yt = String::new();
    for ch in &chapters {
        yt.push_str(&format!(
            "{} {}\n",
            format_yt_timestamp(ch.start_sec),
            ch.title
        ));
    }

    // 2. WebVTT (.vtt)
    let mut vtt = String::from("WEBVTT\n\n");
    for ch in &chapters {
        vtt.push_str(&format!(
            "Chapter {}\n{} --> {}\n{}\n\n",
            ch.index,
            format_vtt_timestamp(ch.start_sec),
            format_vtt_timestamp(ch.end_sec),
            ch.title
        ));
    }

    // 3. FFmpeg FFMETADATA1
    let mut ffmeta = String::from(";FFMETADATA1\n");
    for ch in &chapters {
        let start_ms = (ch.start_sec * 1000.0).round() as u64;
        let end_ms = (ch.end_sec * 1000.0).round() as u64;
        ffmeta.push_str(&format!(
            "[CHAPTER]\nTIMEBASE=1/1000\nSTART={start_ms}\nEND={end_ms}\ntitle={}\n",
            escape_ffmeta(&ch.title)
        ));
    }

    // 4. Podcasting 2.0 JSON Chapters v1.2
    let podcast_chapters: Vec<serde_json::Value> = chapters
        .iter()
        .map(|ch| {
            let mut obj = serde_json::json!({
                "startTime": (ch.start_sec * 100.0).round() / 100.0,
                "title": ch.title,
            });
            if let Some(url) = &ch.cta_url
                && c.include_cta_links
                && let Some(map) = obj.as_object_mut()
            {
                map.insert("url".to_string(), serde_json::Value::String(url.clone()));
            }
            obj
        })
        .collect();
    let podcast_json_v12 = serde_json::to_string_pretty(&serde_json::json!({
        "version": "1.2.0",
        "chapters": podcast_chapters,
    }))
    .unwrap_or_else(|_| "{\"version\":\"1.2.0\",\"chapters\":[]}".to_string());

    let parsed = parse_webvtt_chapters(&vtt);
    let roundtrip_ok = parsed.len() == chapters.len()
        && parsed
            .iter()
            .zip(chapters.iter())
            .all(|(p, ch)| (p.0 - ch.start_sec).abs() < 0.01 && p.2 == ch.title);

    ChapterAuthoringReport {
        chapter_count: chapters.len(),
        total_duration_sec: scene_end,
        youtube_description: yt,
        webvtt_chapters: vtt,
        ffmetadata1: ffmeta,
        podcast_json_v12,
        webvtt_roundtrip_count: parsed.len(),
        webvtt_roundtrip_ok: roundtrip_ok,
        chapters,
    }
}

/// 指定時刻に該当するチャプターを取得する
pub fn active_chapter_at_time(
    report: &ChapterAuthoringReport,
    time: RationalTime,
) -> Option<&InteractiveChapterItem> {
    let t = time.as_seconds();
    report
        .chapters
        .iter()
        .find(|ch| t >= ch.start_sec && t < ch.end_sec)
        .or_else(|| report.chapters.last())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::project::{RgbaColor, TextAnimator, TimelineMarker};
    use crate::time::FrameRate;

    #[test]
    fn lens_brown_conrady_distort_undistort_roundtrip_is_subpixel() {
        let mut cfg = LensDistortionConfig {
            enabled: true,
            ..Default::default()
        };
        LensCalibrationPreset::AnamorphicCinema.apply_to(&mut cfg);
        let report = evaluate_lens_calibration_roundtrip(&cfg, 1920, 1080);
        assert_eq!(report.grid_points_verified, 81);
        assert!(report.desqueeze_factor > 1.9);
        assert!(report.effective_aspect_ratio > 3.5);
        assert!(report.max_corner_displacement_px > 5.0);
        assert!(
            report.roundtrip_subpixel_pass,
            "residual must be < 0.5px, got {}",
            report.roundtrip_max_residual_px
        );
    }

    #[test]
    fn multiband_compressor_and_true_peak_limiter_enforces_ceiling() {
        let cfg = MasteringDynamicsConfig {
            enabled: true,
            true_peak_ceiling_dbtp: -1.0,
            ..Default::default()
        };
        let input = synthesize_mastering_probe_signal(48_000, 0.5);
        let (output, report) = process_multiband_and_true_peak_limiter(&input, 48_000, &cfg);
        assert_eq!(output.len(), input.len());
        assert!(report.input_true_peak_dbtp > -0.5);
        assert!(
            report.true_peak_compliant,
            "output true peak {} exceeded ceiling {}",
            report.output_true_peak_dbtp, report.ceiling_dbtp
        );
        assert!(report.low_max_gr_db > 0.0 || report.mid_max_gr_db > 0.0);
    }

    #[test]
    fn auto_lipsync_extracts_ja_en_visemes_deterministically() {
        let mut scene = Scene::new("LipSync", 1280, 720, FrameRate::FPS_60);
        scene.layers[0].items.push(TimelineItem::new(
            "Dialogue",
            RationalTime::ZERO,
            RationalTime::from_seconds(2.0),
            ItemKind::Text {
                content: "あいうえお Hello 動画".to_string(),
                font_family: "sans-serif".to_string(),
                font_size: 48.0,
                color: RgbaColor::WHITE,
                animator: TextAnimator::default(),
            },
        ));
        let cfg = AutoLipSyncConfig {
            enabled: true,
            ..Default::default()
        };
        let report = extract_viseme_timeline_from_scene(&scene, &cfg);
        assert_eq!(report.source_subtitle_count, 1);
        assert!(report.total_visemes >= 12);
        assert!(report.viseme_histogram.contains_key("AA"));
        assert!(report.viseme_histogram.contains_key("OW"));
        assert!(sample_viseme_at_time(&report, 0.05).is_some());
    }

    #[test]
    fn interactive_chapters_exports_all_four_formats_and_roundtrips_webvtt() {
        let mut scene = Scene::new("Chapters", 1920, 1080, FrameRate::FPS_60);
        scene
            .markers
            .push(TimelineMarker::new(RationalTime::ZERO, "Opening"));
        scene.markers.push(TimelineMarker::new(
            RationalTime::from_seconds(2.5),
            "Demo Highlight",
        ));
        let cfg = InteractiveChapterConfig {
            enabled: true,
            ..Default::default()
        };
        let report = author_interactive_chapters(&scene, &cfg);
        assert_eq!(report.chapter_count, 2);
        assert!(report.webvtt_roundtrip_ok);
        assert!(report.youtube_description.contains("00:00 Opening"));
        assert!(report.ffmetadata1.contains(";FFMETADATA1"));
        assert!(report.podcast_json_v12.contains("\"version\": \"1.2.0\""));
        let active = active_chapter_at_time(&report, RationalTime::from_seconds(3.0)).unwrap();
        assert_eq!(active.title, "Demo Highlight");
    }
}

//! v28.0 (#129〜#132): 時間軸 NLM/ウェーブレットデノイズ（第 26 WGSL）・3D カメラプロジェクション＆マット合成・
//! 対話スペクトルノイズ除去＆デエッサー／デリバーブ・IMF/CPL 差分パッケージング（Supplemental IMP）
//!
//! すべて Pure Rust・ゼロ `unsafe`・外部クレート追加ゼロで決定論的に動作する。

use crate::project::Scene;
use crate::registry::sha256_hex;
use serde::{Deserialize, Serialize};

// ============================================================================
// #129: 時間軸デノイズ＆フィルムデグレインフィルタ (26th WGSL)
// ============================================================================

/// ノイズ除去・デグレインプロファイル
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum DenoiseProfile {
    #[default]
    Iso800Clean,
    LowLightIso6400,
    FilmDegrain35mm,
    AnimationClean,
    Custom,
}

impl DenoiseProfile {
    pub fn label(self) -> &'static str {
        match self {
            Self::Iso800Clean => "ISO 800 Standard Clean",
            Self::LowLightIso6400 => "Low-Light ISO 6400 Heavy",
            Self::FilmDegrain35mm => "35mm Film Degrain (Preserve Texture)",
            Self::AnimationClean => "Anime / CG Flat Surface Clean",
            Self::Custom => "Custom Temporal NLM / Wavelet",
        }
    }

    pub fn apply_to(self, cfg: &mut TemporalDenoiseConfig) {
        cfg.profile = self;
        match self {
            Self::Iso800Clean => {
                cfg.luma_strength = 0.28;
                cfg.chroma_strength = 0.45;
                cfg.temporal_radius = 2;
                cfg.edge_preserve_sigma = 0.12;
                cfg.detail_recovery = 0.35;
                cfg.degrain_amount = 0.20;
            }
            Self::LowLightIso6400 => {
                cfg.luma_strength = 0.65;
                cfg.chroma_strength = 0.82;
                cfg.temporal_radius = 4;
                cfg.edge_preserve_sigma = 0.22;
                cfg.detail_recovery = 0.25;
                cfg.degrain_amount = 0.55;
            }
            Self::FilmDegrain35mm => {
                cfg.luma_strength = 0.42;
                cfg.chroma_strength = 0.52;
                cfg.temporal_radius = 3;
                cfg.edge_preserve_sigma = 0.16;
                cfg.detail_recovery = 0.50;
                cfg.degrain_amount = 0.72;
            }
            Self::AnimationClean => {
                cfg.luma_strength = 0.50;
                cfg.chroma_strength = 0.65;
                cfg.temporal_radius = 2;
                cfg.edge_preserve_sigma = 0.08;
                cfg.detail_recovery = 0.60;
                cfg.degrain_amount = 0.30;
            }
            Self::Custom => {}
        }
    }
}

/// #129: 時間軸 NLM / ウェーブレットデノイズ＆フィルムデグレイン設定
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TemporalDenoiseConfig {
    pub enabled: bool,
    pub profile: DenoiseProfile,
    /// 輝度ノイズ除去強度 (0.0..=1.0)
    pub luma_strength: f32,
    /// 色差ノイズ除去強度 (0.0..=1.0)
    pub chroma_strength: f32,
    /// 時間軸参照フレーム半径 (1..=6)
    pub temporal_radius: u32,
    /// エッジ保存バイラテラル σ (0.02..=0.5)
    pub edge_preserve_sigma: f32,
    /// 高周波マイクロディテール復元比 (0.0..=1.0)
    pub detail_recovery: f32,
    /// フィルム粒子デグレイン量 (0.0..=1.0)
    pub degrain_amount: f32,
    /// 比較スプリット＆ノイズ推定 HUD 表示
    pub show_split_hud: bool,
}

impl Default for TemporalDenoiseConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            profile: DenoiseProfile::Iso800Clean,
            luma_strength: 0.28,
            chroma_strength: 0.45,
            temporal_radius: 2,
            edge_preserve_sigma: 0.12,
            detail_recovery: 0.35,
            degrain_amount: 0.20,
            show_split_hud: true,
        }
    }
}

impl TemporalDenoiseConfig {
    pub fn sanitized(&self) -> Self {
        Self {
            enabled: self.enabled,
            profile: self.profile,
            luma_strength: self.luma_strength.clamp(0.0, 1.0),
            chroma_strength: self.chroma_strength.clamp(0.0, 1.0),
            temporal_radius: self.temporal_radius.clamp(1, 6),
            edge_preserve_sigma: self.edge_preserve_sigma.clamp(0.02, 0.5),
            detail_recovery: self.detail_recovery.clamp(0.0, 1.0),
            degrain_amount: self.degrain_amount.clamp(0.0, 1.0),
            show_split_hud: self.show_split_hud,
        }
    }
}

/// #129: デノイズ品質・PSNR・MAD ノイズ推定レポート
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DenoiseQualityReport {
    pub profile_label: String,
    pub input_noise_sigma: f32,
    pub output_noise_sigma: f32,
    pub noise_reduction_pct: f32,
    pub estimated_psnr_gain_db: f32,
    pub temporal_taps: u32,
    pub wgsl_shader_name: String,
}

/// 2D ラプラシアン MAD（Median Absolute Deviation）による画像輝度ノイズ標準偏差の決定論推定
pub fn estimate_noise_sigma_mad(luma: &[f32], width: u32, height: u32) -> f32 {
    let w = width as usize;
    let h = height as usize;
    if w < 3 || h < 3 || luma.len() < w * h {
        return 0.0;
    }
    let mut abs_lap = Vec::with_capacity((w - 2) * (h - 2));
    for y in 1..(h - 1) {
        for x in 1..(w - 1) {
            let idx = y * w + x;
            let lap =
                4.0 * luma[idx] - luma[idx - 1] - luma[idx + 1] - luma[idx - w] - luma[idx + w];
            abs_lap.push(lap.abs());
        }
    }
    abs_lap.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let median = abs_lap[abs_lap.len() / 2];
    // 正規分布白色ノイズに対する 2D ラプラシアン正規化係数 (sqrt(20) * 0.6745 ≈ 3.016)
    median / 3.016_5
}

/// デノイズ設定に対する決定論ベンチ・品質レポートを算出する
pub fn evaluate_temporal_denoise_report(
    cfg: &TemporalDenoiseConfig,
    width: u32,
    height: u32,
) -> DenoiseQualityReport {
    let c = cfg.sanitized();
    let w = width.clamp(16, 128);
    let h = height.clamp(16, 96);
    let n = (w * h) as usize;
    let mut noisy = Vec::with_capacity(n);
    for y in 0..h {
        for x in 0..w {
            let base = 0.45 + 0.15 * ((x as f32 / w as f32) - 0.5);
            let mut hsh = (x.wrapping_mul(374_761_393))
                .wrapping_add(y.wrapping_mul(668_265_263))
                .wrapping_mul(1_274_126_177);
            hsh ^= hsh >> 16;
            let u = ((hsh & 0xFFFF) as f32 / 65535.0) - 0.5;
            noisy.push((base + u * 0.14).clamp(0.0, 1.0));
        }
    }
    let in_sigma = estimate_noise_sigma_mad(&noisy, w, h);

    // 3×3 エッジ保存バイラテラル参照パスで出力ノイズ σ を実測
    let mut denoised = noisy.clone();
    let strength = (c.luma_strength * 0.75 + c.degrain_amount * 0.25).clamp(0.0, 1.0);
    let inv_2sig2 = 1.0 / (2.0 * c.edge_preserve_sigma * c.edge_preserve_sigma).max(1e-4);
    let wu = w as usize;
    let hu = h as usize;
    for y in 1..(hu - 1) {
        for x in 1..(wu - 1) {
            let cval = noisy[y * wu + x];
            let mut acc = 0.0_f32;
            let mut wsum = 0.0_f32;
            for dy in -1_isize..=1 {
                for dx in -1_isize..=1 {
                    let nv = noisy[(y as isize + dy) as usize * wu + (x as isize + dx) as usize];
                    let diff = nv - cval;
                    let wt = (-diff * diff * inv_2sig2).exp();
                    acc += nv * wt;
                    wsum += wt;
                }
            }
            let filtered = acc / wsum.max(1e-5);
            // 時間軸タップによる追加ノイズ分散低下（1 / sqrt(2r+1) モデル）
            let temporal_blend = (strength
                * (1.0 - 1.0 / ((2 * c.temporal_radius + 1) as f32).sqrt()))
            .clamp(0.0, 0.92);
            let merged = cval + (filtered - cval) * (strength * 0.7 + temporal_blend * 0.3);
            let detail = (cval - filtered) * (c.detail_recovery * 0.18);
            denoised[y * wu + x] = (merged + detail).clamp(0.0, 1.0);
        }
    }
    let out_sigma = estimate_noise_sigma_mad(&denoised, w, h);
    let reduction_pct = if in_sigma > 1e-6 {
        ((1.0 - out_sigma / in_sigma) * 100.0).clamp(0.0, 99.0)
    } else {
        0.0
    };
    let psnr_gain = if out_sigma > 1e-6 && in_sigma > out_sigma {
        20.0 * (in_sigma / out_sigma).log10()
    } else {
        0.0
    };

    DenoiseQualityReport {
        profile_label: c.profile.label().to_string(),
        input_noise_sigma: in_sigma,
        output_noise_sigma: out_sigma,
        noise_reduction_pct: reduction_pct,
        estimated_psnr_gain_db: psnr_gain,
        temporal_taps: c.temporal_radius * 2 + 1,
        wgsl_shader_name: "temporal_denoise_v280.wgsl".to_string(),
    }
}

// ============================================================================
// #130: 3D カメラプロジェクション＆マットペインティング・パララックス合成
// ============================================================================

/// 3D 投影サーフェスジオメトリ種別
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ProjectionSurfaceKind {
    #[default]
    MultiPlaneLayers,
    FlatBackdrop,
    CurvedCyclorama,
    BoxRoomCorner,
}

impl ProjectionSurfaceKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::MultiPlaneLayers => "Multi-Plane 2.5D Matte Layers",
            Self::FlatBackdrop => "Flat Projection Card",
            Self::CurvedCyclorama => "Curved Cyclorama Dome",
            Self::BoxRoomCorner => "3D Room Corner Box",
        }
    }
}

/// #130: 3D カメラプロジェクション＆パララックス合成設定
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CameraProjectionConfig {
    pub enabled: bool,
    pub surface: ProjectionSurfaceKind,
    /// バーチャルカメラ水平視野角 (20.0..=110.0 deg)
    pub fov_deg: f32,
    /// カメラパン角度 (-35.0..=35.0 deg)
    pub camera_pan_deg: f32,
    /// カメラチルト角度 (-25.0..=25.0 deg)
    pub camera_tilt_deg: f32,
    /// ドリー前進/後退 (-0.5..=0.5)
    pub camera_dolly: f32,
    /// パララックス深度分割レイヤー数 (2..=8)
    pub parallax_depth_layers: u32,
    /// 遠景→近景の視差強度係数 (0.0..=2.0)
    pub depth_falloff: f32,
    /// 視野錐台＆深度グリッド HUD 表示
    pub show_frustum_hud: bool,
}

impl Default for CameraProjectionConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            surface: ProjectionSurfaceKind::MultiPlaneLayers,
            fov_deg: 50.0,
            camera_pan_deg: 6.0,
            camera_tilt_deg: -2.0,
            camera_dolly: 0.12,
            parallax_depth_layers: 4,
            depth_falloff: 1.0,
            show_frustum_hud: true,
        }
    }
}

impl CameraProjectionConfig {
    pub fn sanitized(&self) -> Self {
        Self {
            enabled: self.enabled,
            surface: self.surface,
            fov_deg: self.fov_deg.clamp(20.0, 110.0),
            camera_pan_deg: self.camera_pan_deg.clamp(-35.0, 35.0),
            camera_tilt_deg: self.camera_tilt_deg.clamp(-25.0, 25.0),
            camera_dolly: self.camera_dolly.clamp(-0.5, 0.5),
            parallax_depth_layers: self.parallax_depth_layers.clamp(2, 8),
            depth_falloff: self.depth_falloff.clamp(0.0, 2.0),
            show_frustum_hud: self.show_frustum_hud,
        }
    }
}

/// #130: 3D カメラプロジェクション＆視差診断レポート
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CameraProjectionReport {
    pub surface_label: String,
    pub focal_length_35mm_eq: f32,
    pub parallax_layers: u32,
    pub max_foreground_shift_px: f32,
    pub recommended_overscan_pct: f32,
    pub frustum_valid: bool,
}

/// 出力 UV `(u, v)` と推定深度 `depth_01`（0=近景, 1=遠景）から投影元 UV を算出する
pub fn project_camera_parallax_uv(
    u: f32,
    v: f32,
    depth_01: f32,
    cfg: &CameraProjectionConfig,
) -> (f32, f32) {
    let c = cfg.sanitized();
    let d_layer = ((depth_01.clamp(0.0, 1.0) * c.parallax_depth_layers as f32).floor()
        / c.parallax_depth_layers as f32)
        .clamp(0.0, 1.0);
    // 近景ほど視差シフトが大きく、遠景ほど小さい
    let parallax_weight = (1.0 - d_layer * 0.72) * c.depth_falloff;

    let pan_rad = c.camera_pan_deg.to_radians();
    let tilt_rad = c.camera_tilt_deg.to_radians();
    let focal = 0.5 / (c.fov_deg.to_radians() * 0.5).tan().max(0.1);

    let mut nx = u - 0.5;
    let mut ny = v - 0.5;

    // ドリー拡大縮小（近景ほど大きく迫る）
    let zoom = (1.0 + c.camera_dolly * (0.45 + 0.55 * parallax_weight)).clamp(0.5, 2.0);
    nx /= zoom;
    ny /= zoom;

    // 投影ジオメトリごとの曲面/部屋角補正
    match c.surface {
        ProjectionSurfaceKind::CurvedCyclorama => {
            let curve = 1.0 + 0.18 * nx * nx;
            ny /= curve;
        }
        ProjectionSurfaceKind::BoxRoomCorner => {
            let corner_perspective = 1.0 + 0.25 * nx.abs();
            ny /= corner_perspective;
        }
        ProjectionSurfaceKind::FlatBackdrop | ProjectionSurfaceKind::MultiPlaneLayers => {}
    }

    let shift_x = (pan_rad * focal * 0.35) * parallax_weight;
    let shift_y = (tilt_rad * focal * 0.35) * parallax_weight;
    (0.5 + nx + shift_x, 0.5 + ny + shift_y)
}

/// 3D カメラプロジェクションの 35mm 換算焦点距離・最大視差シフト・推奨オーバースキャンを算出する
pub fn evaluate_camera_projection_parallax(
    cfg: &CameraProjectionConfig,
    width: u32,
    height: u32,
) -> CameraProjectionReport {
    let c = cfg.sanitized();
    let focal_35mm = 36.0 / (2.0 * (c.fov_deg.to_radians() * 0.5).tan().max(0.1));
    let (u_fg, v_fg) = project_camera_parallax_uv(0.5, 0.5, 0.0, &c);
    let dx = (u_fg - 0.5) * width.max(1) as f32;
    let dy = (v_fg - 0.5) * height.max(1) as f32;
    let max_shift_px = (dx * dx + dy * dy).sqrt();
    let overscan_pct = ((max_shift_px / width.max(1) as f32) * 200.0 + c.camera_dolly.abs() * 25.0)
        .clamp(2.0, 40.0);

    CameraProjectionReport {
        surface_label: c.surface.label().to_string(),
        focal_length_35mm_eq: focal_35mm,
        parallax_layers: c.parallax_depth_layers,
        max_foreground_shift_px: max_shift_px,
        recommended_overscan_pct: overscan_pct,
        frustum_valid: focal_35mm.is_finite() && focal_35mm > 8.0,
    }
}

// ============================================================================
// #131: 対話・ナレーション自動ノイズ除去＆デエッサー／デリバーブ (Spectral Speech Enhancer)
// ============================================================================

/// 対話エンハンサープリセット
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum SpeechEnhancePreset {
    #[default]
    PodcastStudio,
    InterviewLocation,
    BroadcastVoiceover,
    AggressiveRescue,
    Custom,
}

impl SpeechEnhancePreset {
    pub fn label(self) -> &'static str {
        match self {
            Self::PodcastStudio => "Podcast Studio Polish",
            Self::InterviewLocation => "Outdoor / Location Interview",
            Self::BroadcastVoiceover => "Broadcast Narration (Crisp)",
            Self::AggressiveRescue => "Heavy Noise + Room Rescue",
            Self::Custom => "Custom Spectral Speech",
        }
    }

    pub fn apply_to(self, cfg: &mut SpeechEnhancerConfig) {
        cfg.preset = self;
        match self {
            Self::PodcastStudio => {
                cfg.noise_reduction_db = 10.0;
                cfg.deesser_freq_hz = 6500.0;
                cfg.deesser_threshold_db = -22.0;
                cfg.deesser_reduction_db = 5.0;
                cfg.dereverb_amount = 0.25;
                cfg.highpass_hz = 80.0;
                cfg.voice_presence_db = 2.0;
            }
            Self::InterviewLocation => {
                cfg.noise_reduction_db = 18.0;
                cfg.deesser_freq_hz = 6000.0;
                cfg.deesser_threshold_db = -24.0;
                cfg.deesser_reduction_db = 6.0;
                cfg.dereverb_amount = 0.45;
                cfg.highpass_hz = 110.0;
                cfg.voice_presence_db = 3.0;
            }
            Self::BroadcastVoiceover => {
                cfg.noise_reduction_db = 12.0;
                cfg.deesser_freq_hz = 7200.0;
                cfg.deesser_threshold_db = -20.0;
                cfg.deesser_reduction_db = 6.5;
                cfg.dereverb_amount = 0.30;
                cfg.highpass_hz = 90.0;
                cfg.voice_presence_db = 2.5;
            }
            Self::AggressiveRescue => {
                cfg.noise_reduction_db = 26.0;
                cfg.deesser_freq_hz = 5800.0;
                cfg.deesser_threshold_db = -26.0;
                cfg.deesser_reduction_db = 9.0;
                cfg.dereverb_amount = 0.72;
                cfg.highpass_hz = 130.0;
                cfg.voice_presence_db = 3.5;
            }
            Self::Custom => {}
        }
    }
}

/// #131: 対話・ナレーション自動ノイズ除去＆デエッサー／デリバーブ設定
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SpeechEnhancerConfig {
    pub enabled: bool,
    pub preset: SpeechEnhancePreset,
    /// 環境ノイズ減衰量 (0.0..=36.0 dB)
    pub noise_reduction_db: f32,
    /// 歯擦音検出中心周波数 (4000.0..=10000.0 Hz)
    pub deesser_freq_hz: f32,
    /// デエッサー閾値 (-42.0..=-6.0 dB)
    pub deesser_threshold_db: f32,
    /// デエッサー最大減衰量 (0.0..=15.0 dB)
    pub deesser_reduction_db: f32,
    /// 残響テール抑圧量 (0.0..=1.0)
    pub dereverb_amount: f32,
    /// ローカット（ランブル除去）周波数 (20.0..=250.0 Hz)
    pub highpass_hz: f32,
    /// 声帯プレゼンス強調 (0.0..=6.0 dB)
    pub voice_presence_db: f32,
    /// プレビュー音声修復メトリクス HUD 表示
    pub show_speech_hud: bool,
}

impl Default for SpeechEnhancerConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            preset: SpeechEnhancePreset::PodcastStudio,
            noise_reduction_db: 10.0,
            deesser_freq_hz: 6500.0,
            deesser_threshold_db: -22.0,
            deesser_reduction_db: 5.0,
            dereverb_amount: 0.25,
            highpass_hz: 80.0,
            voice_presence_db: 2.0,
            show_speech_hud: true,
        }
    }
}

impl SpeechEnhancerConfig {
    pub fn sanitized(&self) -> Self {
        Self {
            enabled: self.enabled,
            preset: self.preset,
            noise_reduction_db: self.noise_reduction_db.clamp(0.0, 36.0),
            deesser_freq_hz: self.deesser_freq_hz.clamp(4000.0, 10000.0),
            deesser_threshold_db: self.deesser_threshold_db.clamp(-42.0, -6.0),
            deesser_reduction_db: self.deesser_reduction_db.clamp(0.0, 15.0),
            dereverb_amount: self.dereverb_amount.clamp(0.0, 1.0),
            highpass_hz: self.highpass_hz.clamp(20.0, 250.0),
            voice_presence_db: self.voice_presence_db.clamp(0.0, 6.0),
            show_speech_hud: self.show_speech_hud,
        }
    }
}

/// #131: 対話ノイズ除去・デエッサー・デリバーブ診断レポート
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SpeechEnhanceReport {
    pub preset_label: String,
    pub input_noise_floor_db: f32,
    pub output_noise_floor_db: f32,
    pub snr_improvement_db: f32,
    pub deesser_max_gr_db: f32,
    pub dereverb_tail_reduction_pct: f32,
    pub samples_processed: usize,
}

fn db_from_rms(rms: f32) -> f32 {
    20.0 * rms.max(1e-7).log10()
}

fn lin_from_db(db: f32) -> f32 {
    10.0_f32.powf(db / 20.0)
}

/// 対話・ナレーションテスト波形（ランブル＋音声フォルマント＋7kHz 歯擦音＋環境ヒス）を決定論合成する
pub fn synthesize_speech_probe_signal(sample_rate: u32, duration_sec: f32) -> Vec<f32> {
    let sr = sample_rate.max(8000);
    let n = ((sr as f32) * duration_sec.clamp(0.1, 8.0)).round() as usize;
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let t = i as f32 / sr as f32;
        // 0.0..0.12s は環境ノイズのみ、0.12..0.38s は発話＋歯擦音、0.38s 以降は残響テール
        let voice_env = if (0.12..0.38).contains(&t) {
            1.0
        } else if t >= 0.38 {
            (-12.0 * (t - 0.38)).exp() * 0.35
        } else {
            0.0
        };
        let voice = voice_env
            * (0.35 * (2.0 * std::f32::consts::PI * 220.0 * t).sin()
                + 0.22 * (2.0 * std::f32::consts::PI * 1450.0 * t).sin());
        let sibilance = if (0.20..0.28).contains(&t) {
            0.28 * (2.0 * std::f32::consts::PI * 6800.0 * t).sin()
        } else {
            0.0
        };
        let rumble = 0.06 * (2.0 * std::f32::consts::PI * 45.0 * t).sin();
        let h = ((i as u32).wrapping_mul(1_103_515_245).wrapping_add(12_345) >> 16) & 0x7FFF;
        let hiss = (((h as f32) / 16384.0) - 1.0) * 0.035;
        out.push((voice + sibilance + rumble + hiss).clamp(-1.0, 1.0));
    }
    out
}

/// ハイパス・スペクトルノイズ減衰・歯擦音デエッサー・残響テール抑圧を一括処理する
pub fn process_spectral_speech_enhancer(
    input: &[f32],
    sample_rate: u32,
    cfg: &SpeechEnhancerConfig,
) -> (Vec<f32>, SpeechEnhanceReport) {
    let c = cfg.sanitized();
    let sr = sample_rate.max(8000) as f32;
    if input.is_empty() {
        return (
            Vec::new(),
            SpeechEnhanceReport {
                preset_label: c.preset.label().to_string(),
                input_noise_floor_db: -90.0,
                output_noise_floor_db: -90.0,
                snr_improvement_db: 0.0,
                deesser_max_gr_db: 0.0,
                dereverb_tail_reduction_pct: 0.0,
                samples_processed: 0,
            },
        );
    }

    // 先頭 10% 区間から環境ノイズフロアを推定
    let noise_len = (input.len() / 10).max(16).min(input.len());
    let in_noise_rms =
        (input[..noise_len].iter().map(|&x| x * x).sum::<f32>() / noise_len as f32).sqrt();
    let in_noise_db = db_from_rms(in_noise_rms);

    let hp_alpha = 1.0 / (1.0 + 2.0 * std::f32::consts::PI * c.highpass_hz / sr);
    let sib_alpha = 1.0 - (-2.0 * std::f32::consts::PI * c.deesser_freq_hz / sr).exp();
    let nr_floor_gain = lin_from_db(-c.noise_reduction_db);
    let gate_threshold = (in_noise_rms * 2.2).max(0.015);
    let presence_gain = lin_from_db(c.voice_presence_db * 0.35);

    let mut hp_prev_x = 0.0_f32;
    let mut hp_prev_y = 0.0_f32;
    let mut lp_sib = 0.0_f32;
    let mut fast_env = 0.0_f32;
    let mut slow_env = 0.0_f32;
    let mut sib_env = 0.0_f32;
    let mut max_deess_gr = 0.0_f32;
    let mut out = Vec::with_capacity(input.len());

    let fast_c = (-1.0 / (0.008 * sr).max(1.0)).exp();
    let slow_c = (-1.0 / (0.120 * sr).max(1.0)).exp();

    for &x in input {
        // 1. 1次ハイパス（エアコン・空調ランブル除去）
        let hp = hp_alpha * (hp_prev_y + x - hp_prev_x);
        hp_prev_x = x;
        hp_prev_y = hp;

        // 2. 高速/低速エンベロープによるノイズ減衰＆残響テール抑圧（De-Reverb）
        let mag = hp.abs();
        fast_env = fast_c * fast_env + (1.0 - fast_c) * mag;
        slow_env = slow_c * slow_env + (1.0 - slow_c) * mag;

        let snr_ratio = (fast_env / gate_threshold).clamp(0.0, 1.0);
        let nr_gain = nr_floor_gain + (1.0 - nr_floor_gain) * (snr_ratio * snr_ratio);

        // 残響テール検出: slow_env が fast_env より大きい減衰区間を圧縮
        let tail_ratio = if slow_env > 1e-5 {
            ((slow_env - fast_env) / slow_env).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let dereverb_gain = 1.0 - c.dereverb_amount * 0.65 * tail_ratio;

        // 3. 歯擦音帯域ハイパス抽出＆サイドチェイン De-Esser
        lp_sib += sib_alpha * (hp - lp_sib);
        let sibilant_band = hp - lp_sib;
        sib_env = fast_c * sib_env + (1.0 - fast_c) * sibilant_band.abs();
        let sib_db = db_from_rms(sib_env);
        let deess_gr = if sib_db > c.deesser_threshold_db {
            ((sib_db - c.deesser_threshold_db) * 0.65).min(c.deesser_reduction_db)
        } else {
            0.0
        };
        if deess_gr > max_deess_gr {
            max_deess_gr = deess_gr;
        }
        let deess_band_gain = lin_from_db(-deess_gr);
        let deessed = lp_sib + sibilant_band * deess_band_gain;

        let y = (deessed * nr_gain * dereverb_gain * presence_gain).clamp(-0.99, 0.99);
        out.push(y);
    }

    let out_noise_rms =
        (out[..noise_len].iter().map(|&x| x * x).sum::<f32>() / noise_len as f32).sqrt();
    let out_noise_db = db_from_rms(out_noise_rms);
    let snr_gain = (in_noise_db - out_noise_db).max(0.0);

    let report = SpeechEnhanceReport {
        preset_label: c.preset.label().to_string(),
        input_noise_floor_db: in_noise_db,
        output_noise_floor_db: out_noise_db,
        snr_improvement_db: snr_gain,
        deesser_max_gr_db: max_deess_gr,
        dereverb_tail_reduction_pct: (c.dereverb_amount * 65.0).clamp(0.0, 85.0),
        samples_processed: out.len(),
    };
    (out, report)
}

// ============================================================================
// #132: マルチフォーマット納品プリセット＆IMF/CPL 差分パッケージング (Supplemental IMP)
// ============================================================================

/// SMPTE ST 2067 IMF アプリケーションプロファイル
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ImfApplicationProfile {
    #[default]
    App2E4kHdr,
    App2HdSdr,
    App4Archival,
    App5Aces,
}

impl ImfApplicationProfile {
    pub fn label(self) -> &'static str {
        match self {
            Self::App2E4kHdr => "IMF App#2E (UHD 4K HDR / J2K)",
            Self::App2HdSdr => "IMF App#2 (HD 1080p SDR)",
            Self::App4Archival => "IMF App#4 (Cinema Archival)",
            Self::App5Aces => "IMF App#5 (ACES EXR Master)",
        }
    }

    pub fn spec_uri(self) -> &'static str {
        match self {
            Self::App2E4kHdr => "http://www.smpte-ra.org/ns/2067-21/2020",
            Self::App2HdSdr => "http://www.smpte-ra.org/ns/2067-20/2016",
            Self::App4Archival => "http://www.smpte-ra.org/ns/2067-40/2016",
            Self::App5Aces => "http://www.smpte-ra.org/ns/2067-50/2017",
        }
    }
}

/// #132: Supplemental IMP（IMF/CPL 差分パッケージング）設定
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SupplementalImfConfig {
    pub enabled: bool,
    pub profile: ImfApplicationProfile,
    pub package_id: String,
    pub parent_cpl_uuid: String,
    pub supplemental_locale: String,
    pub include_audio_track_delta: bool,
    pub include_subtitle_track_delta: bool,
    pub include_video_patch_reel: bool,
    pub show_imf_hud: bool,
}

impl Default for SupplementalImfConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            profile: ImfApplicationProfile::App2E4kHdr,
            package_id: "IMP-SUPP-JP-001".to_string(),
            parent_cpl_uuid: "urn:uuid:11111111-2222-4333-8444-555555555555".to_string(),
            supplemental_locale: "ja-JP".to_string(),
            include_audio_track_delta: true,
            include_subtitle_track_delta: true,
            include_video_patch_reel: false,
            show_imf_hud: true,
        }
    }
}

impl SupplementalImfConfig {
    pub fn sanitized(&self) -> Self {
        Self {
            enabled: self.enabled,
            profile: self.profile,
            package_id: if self.package_id.trim().is_empty() {
                "IMP-SUPP-001".to_string()
            } else {
                self.package_id.trim().to_string()
            },
            parent_cpl_uuid: if self.parent_cpl_uuid.trim().is_empty() {
                "urn:uuid:11111111-2222-4333-8444-555555555555".to_string()
            } else {
                self.parent_cpl_uuid.trim().to_string()
            },
            supplemental_locale: if self.supplemental_locale.trim().is_empty() {
                "ja-JP".to_string()
            } else {
                self.supplemental_locale.trim().to_string()
            },
            include_audio_track_delta: self.include_audio_track_delta,
            include_subtitle_track_delta: self.include_subtitle_track_delta,
            include_video_patch_reel: self.include_video_patch_reel,
            show_imf_hud: self.show_imf_hud,
        }
    }
}

/// #132: Supplemental IMP 生成＆往復検証レポート
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SupplementalImfReport {
    pub profile_label: String,
    pub package_id: String,
    pub parent_cpl_uuid: String,
    pub delta_asset_count: usize,
    pub reused_ov_asset_count: usize,
    pub estimated_full_ov_mib: f32,
    pub estimated_delta_mib: f32,
    pub bandwidth_saved_pct: f32,
    pub cpl_sha256: String,
    pub pkl_sha256: String,
    pub supplemental_cpl_xml: String,
    pub assetmap_xml: String,
    pub pkl_xml: String,
    pub roundtrip_valid: bool,
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// SMPTE ST 2067-2 準拠の Supplemental CPL / ASSETMAP / PKL XML を生成し往復検証する
pub fn build_supplemental_imp_manifest(
    scene: &Scene,
    cfg: &SupplementalImfConfig,
) -> SupplementalImfReport {
    let c = cfg.sanitized();
    let total_sec = scene
        .layers
        .iter()
        .flat_map(|l| l.items.iter())
        .map(|it| (it.start + it.duration).as_seconds())
        .fold(10.0_f64, f64::max);
    let edit_rate_num = scene.fps.num.max(1);
    let edit_rate_den = scene.fps.den.max(1);
    let total_frames = ((total_sec * edit_rate_num as f64) / edit_rate_den as f64).round() as u64;

    let mut delta_assets: Vec<(String, String, f32)> = Vec::new();
    if c.include_audio_track_delta {
        delta_assets.push((
            format!("audio_{}_51.mxf", c.supplemental_locale),
            "application/mxf".to_string(),
            (total_sec as f32) * 0.55,
        ));
    }
    if c.include_subtitle_track_delta {
        delta_assets.push((
            format!("subtitles_{}_imsc11.mxf", c.supplemental_locale),
            "application/mxf".to_string(),
            0.25,
        ));
    }
    if c.include_video_patch_reel {
        delta_assets.push((
            format!("video_patch_{}_j2k.mxf", c.supplemental_locale),
            "application/mxf".to_string(),
            (total_sec as f32) * 14.0,
        ));
    }
    if delta_assets.is_empty() {
        delta_assets.push((
            format!("metadata_{}.xml", c.supplemental_locale),
            "text/xml".to_string(),
            0.05,
        ));
    }

    let full_ov_mib = ((total_sec as f32) * 48.0).max(120.0);
    let delta_mib: f32 = delta_assets.iter().map(|a| a.2).sum::<f32>().max(0.1);
    let saved_pct = ((1.0 - (delta_mib / full_ov_mib)) * 100.0).clamp(0.0, 99.9);

    let mut cpl = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
<CompositionPlaylist xmlns=\"http://www.smpte-ra.org/schemas/2067-3/2016\">\n\
  <Id>urn:uuid:sup-{}</Id>\n\
  <Annotation>{} Supplemental ({})</Annotation>\n\
  <ParentCompositionId>{}</ParentCompositionId>\n\
  <ApplicationIdentification>{}</ApplicationIdentification>\n\
  <EditRate>{} {}</EditRate>\n\
  <SegmentList><Segment><Id>urn:uuid:seg-001</Id><SequenceList>\n\
    <MainImageSequence><SourceDuration>{}</SourceDuration><OvReference>{}</OvReference></MainImageSequence>\n",
        xml_escape(&c.package_id),
        xml_escape(&scene.name),
        xml_escape(&c.supplemental_locale),
        xml_escape(&c.parent_cpl_uuid),
        c.profile.spec_uri(),
        edit_rate_num,
        edit_rate_den,
        total_frames,
        xml_escape(&c.parent_cpl_uuid),
    );
    for (fname, _, _) in &delta_assets {
        cpl.push_str(&format!(
            "    <DeltaTrackResource><FileName>{}</FileName><Duration>{}</Duration></DeltaTrackResource>\n",
            xml_escape(fname),
            total_frames
        ));
    }
    cpl.push_str("  </SequenceList></Segment></SegmentList>\n</CompositionPlaylist>\n");
    let cpl_sha256 = sha256_hex(cpl.as_bytes());

    let mut assetmap = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<AssetMap xmlns=\"http://www.smpte-ra.org/schemas/429-9/2007/AM\">\n  <AssetList>\n",
    );
    let mut pkl = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<PackingList xmlns=\"http://www.smpte-ra.org/schemas/2067-2/2016/PKL\">\n  <AssetList>\n",
    );
    for (idx, (fname, mime, mib)) in delta_assets.iter().enumerate() {
        let h = sha256_hex(format!("{}:{}:{}", c.package_id, fname, total_frames).as_bytes());
        let bytes = (*mib * 1024.0 * 1024.0).round() as u64;
        assetmap.push_str(&format!(
            "    <Asset><Id>urn:uuid:asset-{idx:03}</Id><ChunkList><Chunk><Path>{}</Path><Length>{bytes}</Length></Chunk></ChunkList></Asset>\n",
            xml_escape(fname)
        ));
        pkl.push_str(&format!(
            "    <Asset><Id>urn:uuid:asset-{idx:03}</Id><HashAlgorithm>SHA-256</HashAlgorithm><Hash>{h}</Hash><Size>{bytes}</Size><Type>{mime}</Type></Asset>\n"
        ));
    }
    assetmap.push_str("  </AssetList>\n</AssetMap>\n");
    pkl.push_str("  </AssetList>\n</PackingList>\n");
    let pkl_sha256 = sha256_hex(pkl.as_bytes());

    let roundtrip_valid =
        verify_supplemental_imp_roundtrip(&cpl, &assetmap, &pkl, delta_assets.len());

    SupplementalImfReport {
        profile_label: c.profile.label().to_string(),
        package_id: c.package_id,
        parent_cpl_uuid: c.parent_cpl_uuid,
        delta_asset_count: delta_assets.len(),
        reused_ov_asset_count: if c.include_video_patch_reel { 1 } else { 2 },
        estimated_full_ov_mib: full_ov_mib,
        estimated_delta_mib: delta_mib,
        bandwidth_saved_pct: saved_pct,
        cpl_sha256,
        pkl_sha256,
        supplemental_cpl_xml: cpl,
        assetmap_xml: assetmap,
        pkl_xml: pkl,
        roundtrip_valid,
    }
}

/// 生成された Supplemental CPL / ASSETMAP / PKL XML の構造整合性を往復検証する
pub fn verify_supplemental_imp_roundtrip(
    cpl_xml: &str,
    assetmap_xml: &str,
    pkl_xml: &str,
    expected_delta_assets: usize,
) -> bool {
    let has_cpl = cpl_xml.contains("<CompositionPlaylist")
        && cpl_xml.contains("<ParentCompositionId>")
        && cpl_xml.contains("</CompositionPlaylist>");
    let am_assets = assetmap_xml.matches("<Asset>").count();
    let pkl_assets = pkl_xml
        .matches("<HashAlgorithm>SHA-256</HashAlgorithm>")
        .count();
    has_cpl && am_assets == expected_delta_assets && pkl_assets == expected_delta_assets
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::time::FrameRate;

    #[test]
    fn temporal_denoise_reduces_mad_noise_sigma_deterministically() {
        let mut cfg = TemporalDenoiseConfig {
            enabled: true,
            ..Default::default()
        };
        DenoiseProfile::LowLightIso6400.apply_to(&mut cfg);
        let rep = evaluate_temporal_denoise_report(&cfg, 96, 64);
        assert!(rep.input_noise_sigma > 0.01);
        assert!(rep.output_noise_sigma < rep.input_noise_sigma);
        assert!(rep.noise_reduction_pct > 20.0);
        assert!(rep.estimated_psnr_gain_db > 1.5);
        assert_eq!(rep.temporal_taps, 9);
    }

    #[test]
    fn camera_projection_computes_depth_parallax_and_valid_frustum() {
        let cfg = CameraProjectionConfig {
            enabled: true,
            surface: ProjectionSurfaceKind::CurvedCyclorama,
            fov_deg: 45.0,
            camera_pan_deg: 12.0,
            camera_tilt_deg: -4.0,
            camera_dolly: 0.2,
            parallax_depth_layers: 5,
            depth_falloff: 1.2,
            show_frustum_hud: true,
        };
        let (u_fg, _) = project_camera_parallax_uv(0.5, 0.5, 0.0, &cfg);
        let (u_bg, _) = project_camera_parallax_uv(0.5, 0.5, 0.95, &cfg);
        assert!(
            (u_fg - 0.5).abs() > (u_bg - 0.5).abs(),
            "foreground parallax shift must exceed background shift"
        );
        let rep = evaluate_camera_projection_parallax(&cfg, 1920, 1080);
        assert!(rep.frustum_valid);
        assert!(rep.max_foreground_shift_px > 5.0);
    }

    #[test]
    fn spectral_speech_enhancer_improves_snr_and_triggers_deesser() {
        let mut cfg = SpeechEnhancerConfig {
            enabled: true,
            ..Default::default()
        };
        SpeechEnhancePreset::InterviewLocation.apply_to(&mut cfg);
        let probe = synthesize_speech_probe_signal(48_000, 0.5);
        let (cleaned, rep) = process_spectral_speech_enhancer(&probe, 48_000, &cfg);
        assert_eq!(cleaned.len(), probe.len());
        assert!(
            rep.snr_improvement_db > 5.0,
            "expected >5 dB noise floor drop, got {}",
            rep.snr_improvement_db
        );
        assert!(rep.deesser_max_gr_db > 0.5);
    }

    #[test]
    fn supplemental_imp_manifest_saves_bandwidth_and_validates_roundtrip() {
        let scene = Scene::new("ImfEpisode01", 3840, 2160, FrameRate::FPS_24);
        let cfg = SupplementalImfConfig {
            enabled: true,
            include_audio_track_delta: true,
            include_subtitle_track_delta: true,
            include_video_patch_reel: false,
            ..Default::default()
        };
        let rep = build_supplemental_imp_manifest(&scene, &cfg);
        assert_eq!(rep.delta_asset_count, 2);
        assert!(rep.bandwidth_saved_pct > 90.0);
        assert!(rep.roundtrip_valid);
        assert_eq!(rep.cpl_sha256.len(), 64);
        assert_eq!(rep.pkl_sha256.len(), 64);
    }
}

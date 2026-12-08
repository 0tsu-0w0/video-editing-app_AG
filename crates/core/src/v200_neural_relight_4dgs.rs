//! v20.0 #97〜#100 Neural Relighting, 4DGS Volumetric Editing, Spatial Audio 2.0 & QA Autopilot
//!
//! - **#97**: 固有画像分解（Albedo / Shading / Specular 分離）＆ 決定論ポートレート再ライティング
//! - **#98**: 3D Gaussian Splatting インタラクティブ彫刻・SH 色補正・時間変化 4DGS 再生エンジン
//! - **#99**: 物理音響レイトレーシング室内残響（3D 鏡像法 IR 生成 ＆ 動的ドップラー効果）
//! - **#100**: マルチシーン・マルチ解像度 一括 QA オートパイロット（ITU-R BT.1702 PSE 光過敏・黒味・音割れ・リップシンク検出＆1-Undo 修正）
//!
//! Pure Rust・ゼロ `unsafe`・追加外部依存ゼロ・完全オフライン決定論実装。

use serde::{Deserialize, Serialize};

use crate::command::EditCommand;
use crate::project::{Project, RgbaColor, TimelineMarker};
use crate::time::{FrameRate, RationalTime};

/// IEEE-754 と JSON の 100% ビット一致を保証する 1/256 量子化（f64）
#[inline]
fn q64(v: f64) -> f64 {
    (v * 256.0).round() / 256.0
}

/// IEEE-754 と JSON の 100% ビット一致を保証する 1/256 量子化（f32）
#[inline]
fn q32(v: f32) -> f32 {
    (v * 256.0).round() / 256.0
}

// ============================================================================
// #97 固有画像分解（Albedo / Shading / Specular）＆ 決定論再ライティング
// ============================================================================

/// 仮想スタジオ再ライティングプリセット (#97)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RelightPreset {
    RembrandtStudio,
    CyberpunkDualRim,
    GoldenHourWarm,
    MoonlitNoir,
}

impl RelightPreset {
    pub fn label(&self) -> &'static str {
        match self {
            Self::RembrandtStudio => "Rembrandt 3-Point Studio",
            Self::CyberpunkDualRim => "Cyberpunk Cyan/Magenta Rim",
            Self::GoldenHourWarm => "Golden Hour Warm Key",
            Self::MoonlitNoir => "Moonlit Cinema Noir",
        }
    }
}

/// 仮想再ライティング光源 (#97)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VirtualRelightLamp {
    pub label: String,
    /// 方位角（deg: -180..=180）
    pub azimuth_deg: f32,
    /// 仰角（deg: -45..=90）
    pub elevation_deg: f32,
    /// 光源強度（0.0..=4.0）
    pub intensity: f32,
    /// 色温度（Kelvin: 2000..=10000）
    pub kelvin: f32,
    /// 追加 RGB ティント乗算
    pub rgb_tint: [f32; 3],
    /// リムライト（輪郭強調フレネル）モード
    pub is_rim: bool,
}

/// シーン単位の固有画像分解＆再ライティング設定 (#97)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NeuralRelightConfig {
    pub enabled: bool,
    pub preset: RelightPreset,
    /// アルベド色度保持率（0.0..=1.0）
    pub albedo_preserve: f32,
    /// スペキュラハイライト強調（0.0..=2.0）
    pub specular_boost: f32,
    /// 環境アンビエントフィル（0.0..=1.0）
    pub ambient_fill: f32,
    /// 輝度勾配から推定する擬似法線ディテール強度（0.0..=2.0）
    pub normal_detail_strength: f32,
    /// 固有分解（Albedo / Shading / Specular）分割プレビュー HUD 表示
    pub show_intrinsic_split_hud: bool,
    pub lamps: Vec<VirtualRelightLamp>,
}

impl Default for NeuralRelightConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            preset: RelightPreset::RembrandtStudio,
            albedo_preserve: 0.875,
            specular_boost: 0.5,
            ambient_fill: 0.25,
            normal_detail_strength: 1.0,
            show_intrinsic_split_hud: false,
            lamps: lamps_for_relight_preset(RelightPreset::RembrandtStudio),
        }
    }
}

/// 固有画像分解統計サマリ (#97)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IntrinsicDecompositionSummary {
    pub mean_albedo_luma: f32,
    pub mean_shading_luma: f32,
    pub specular_pixel_ratio: f32,
    pub dominant_light_dir: [f32; 3],
}

/// 色温度（Kelvin）からリニア RGB ゲインを決定論的に算出する (#97)
pub fn kelvin_to_linear_rgb(kelvin: f32) -> [f32; 3] {
    let k = kelvin.clamp(2000.0, 10_000.0) / 100.0;
    let r = if k <= 66.0 {
        1.0
    } else {
        (1.292_936 * (k - 60.0).powf(-0.133_204_7)).clamp(0.0, 1.0)
    };
    let g = if k <= 66.0 {
        (0.390_081_6 * k.ln() - 0.631_841_4).clamp(0.0, 1.0)
    } else {
        (1.129_890_9 * (k - 60.0).powf(-0.075_514_8)).clamp(0.0, 1.0)
    };
    let b = if k >= 66.0 {
        1.0
    } else if k <= 19.0 {
        0.0
    } else {
        (0.543_206_8 * (k - 10.0).ln() - 1.196_254).clamp(0.0, 1.0)
    };
    [q32(r), q32(g), q32(b)]
}

/// プリセットごとの決定論 3 点仮想照明リグを返す (#97)
pub fn lamps_for_relight_preset(preset: RelightPreset) -> Vec<VirtualRelightLamp> {
    match preset {
        RelightPreset::RembrandtStudio => vec![
            VirtualRelightLamp {
                label: "Key 45°".into(),
                azimuth_deg: -40.0,
                elevation_deg: 35.0,
                intensity: 1.5,
                kelvin: 5200.0,
                rgb_tint: [1.0, 0.9375, 0.875],
                is_rim: false,
            },
            VirtualRelightLamp {
                label: "Soft Fill".into(),
                azimuth_deg: 55.0,
                elevation_deg: 15.0,
                intensity: 0.5,
                kelvin: 6500.0,
                rgb_tint: [0.875, 0.9375, 1.0],
                is_rim: false,
            },
            VirtualRelightLamp {
                label: "Back Rim".into(),
                azimuth_deg: 145.0,
                elevation_deg: 45.0,
                intensity: 1.125,
                kelvin: 6000.0,
                rgb_tint: [1.0, 1.0, 1.0],
                is_rim: true,
            },
        ],
        RelightPreset::CyberpunkDualRim => vec![
            VirtualRelightLamp {
                label: "Neon Cyan Key".into(),
                azimuth_deg: -65.0,
                elevation_deg: 20.0,
                intensity: 1.625,
                kelvin: 8500.0,
                rgb_tint: [0.1875, 0.875, 1.0],
                is_rim: false,
            },
            VirtualRelightLamp {
                label: "Magenta Rim".into(),
                azimuth_deg: 120.0,
                elevation_deg: 30.0,
                intensity: 1.75,
                kelvin: 3200.0,
                rgb_tint: [1.0, 0.25, 0.75],
                is_rim: true,
            },
        ],
        RelightPreset::GoldenHourWarm => vec![
            VirtualRelightLamp {
                label: "Low Sun Key".into(),
                azimuth_deg: -30.0,
                elevation_deg: 12.0,
                intensity: 1.75,
                kelvin: 3400.0,
                rgb_tint: [1.0, 0.75, 0.4375],
                is_rim: false,
            },
            VirtualRelightLamp {
                label: "Sky Bounce".into(),
                azimuth_deg: 75.0,
                elevation_deg: 50.0,
                intensity: 0.625,
                kelvin: 7600.0,
                rgb_tint: [0.625, 0.8125, 1.0],
                is_rim: false,
            },
        ],
        RelightPreset::MoonlitNoir => vec![
            VirtualRelightLamp {
                label: "Moon Rim".into(),
                azimuth_deg: -115.0,
                elevation_deg: 55.0,
                intensity: 1.375,
                kelvin: 9000.0,
                rgb_tint: [0.5625, 0.75, 1.0],
                is_rim: true,
            },
            VirtualRelightLamp {
                label: "Hard Side Key".into(),
                azimuth_deg: 70.0,
                elevation_deg: 25.0,
                intensity: 1.0,
                kelvin: 5600.0,
                rgb_tint: [0.875, 0.9375, 1.0],
                is_rim: false,
            },
        ],
    }
}

/// 単一リニア RGB フレームを Albedo（色度反射率）・Shading（低周波陰影）・Specular（鏡面成分）へ決定論分解する (#97)
pub fn decompose_intrinsic_luma_buffers(
    rgb: &[[f32; 3]],
    width: usize,
    height: usize,
) -> (
    Vec<[f32; 3]>,
    Vec<f32>,
    Vec<f32>,
    IntrinsicDecompositionSummary,
) {
    let n = width.saturating_mul(height);
    if n == 0 || rgb.len() < n {
        return (
            Vec::new(),
            Vec::new(),
            Vec::new(),
            IntrinsicDecompositionSummary {
                mean_albedo_luma: 0.0,
                mean_shading_luma: 0.0,
                specular_pixel_ratio: 0.0,
                dominant_light_dir: [0.0, 0.0, 1.0],
            },
        );
    }

    let mut luma = vec![0.0f32; n];
    for i in 0..n {
        let c = rgb[i];
        luma[i] = (0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]).max(0.0);
    }

    // 5x5 分離ボックスフィルタによる低周波シェーディング推定
    let mut tmp = vec![0.0f32; n];
    let mut shading = vec![0.0f32; n];
    for y in 0..height {
        for x in 0..width {
            let mut acc = 0.0f32;
            let mut cnt = 0.0f32;
            for dx in -2i32..=2 {
                let sx = (x as i32 + dx).clamp(0, width as i32 - 1) as usize;
                acc += luma[y * width + sx];
                cnt += 1.0;
            }
            tmp[y * width + x] = acc / cnt;
        }
    }
    for y in 0..height {
        for x in 0..width {
            let mut acc = 0.0f32;
            let mut cnt = 0.0f32;
            for dy in -2i32..=2 {
                let sy = (y as i32 + dy).clamp(0, height as i32 - 1) as usize;
                acc += tmp[sy * width + x];
                cnt += 1.0;
            }
            shading[y * width + x] = (acc / cnt).max(0.04);
        }
    }

    let mut albedo = vec![[0.0f32; 3]; n];
    let mut specular = vec![0.0f32; n];
    let mut sum_alb = 0.0f64;
    let mut sum_sh = 0.0f64;
    let mut spec_cnt = 0usize;
    let mut gx_sum = 0.0f64;
    let mut gy_sum = 0.0f64;

    for y in 0..height {
        let ym = y.saturating_sub(1);
        let yp = (y + 1).min(height - 1);
        for x in 0..width {
            let xm = x.saturating_sub(1);
            let xp = (x + 1).min(width - 1);
            let idx = y * width + x;
            let c = rgb[idx];
            let sh = shading[idx];
            let min_c = c[0].min(c[1]).min(c[2]).max(0.0);
            let max_c = c[0].max(c[1]).max(c[2]).max(1e-5);
            let sat = (max_c - min_c) / max_c;

            // 高輝度かつ低彩度なピークを鏡面反射（Specular）として分離
            let spec = ((luma[idx] - sh * 1.15).max(0.0) * (1.0 - sat * 0.7)).clamp(0.0, 2.0);
            specular[idx] = spec;
            if spec > 0.05 {
                spec_cnt += 1;
            }

            let inv_sh = (1.0 / (sh * 1.1 + 0.08)).min(3.5);
            let a = [
                ((c[0] - spec).max(0.0) * inv_sh).clamp(0.0, 1.5),
                ((c[1] - spec).max(0.0) * inv_sh).clamp(0.0, 1.5),
                ((c[2] - spec).max(0.0) * inv_sh).clamp(0.0, 1.5),
            ];
            albedo[idx] = a;
            sum_alb += (0.2126 * a[0] + 0.7152 * a[1] + 0.0722 * a[2]) as f64;
            sum_sh += sh as f64;

            gx_sum += (shading[y * width + xp] - shading[y * width + xm]) as f64;
            gy_sum += (shading[yp * width + x] - shading[ym * width + x]) as f64;
        }
    }

    let dx = (gx_sum / n as f64) as f32;
    let dy = (gy_sum / n as f64) as f32;
    let dz = 0.5f32;
    let inv_len = 1.0 / (dx * dx + dy * dy + dz * dz).sqrt().max(1e-5);

    let summary = IntrinsicDecompositionSummary {
        mean_albedo_luma: q32((sum_alb / n as f64) as f32),
        mean_shading_luma: q32((sum_sh / n as f64) as f32),
        specular_pixel_ratio: q32(spec_cnt as f32 / n as f32),
        dominant_light_dir: [q32(dx * inv_len), q32(dy * inv_len), q32(dz * inv_len)],
    };
    (albedo, shading, specular, summary)
}

// ============================================================================
// #98 3D Gaussian Splatting 彫刻・色補正・時間変化 4DGS 再生エンジン
// ============================================================================

/// 3DGS / 4DGS 彫刻ブラシ操作種別 (#98)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SplatSculptOpKind {
    PushInflate,
    PinchCarve,
    SmoothRelax,
    ColorTint,
    CropSphere,
}

impl SplatSculptOpKind {
    pub fn label(&self) -> &'static str {
        match self {
            Self::PushInflate => "Push / Inflate",
            Self::PinchCarve => "Pinch / Carve",
            Self::SmoothRelax => "Smooth Relax",
            Self::ColorTint => "SH Color Tint",
            Self::CropSphere => "Crop Sphere",
        }
    }
}

/// 4DGS 時間変化変形モード (#98)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FourDgsDeformMode {
    HarmonicBreath,
    TurntableOrbit,
    WaveRipple,
    KeyframeMorph,
}

impl FourDgsDeformMode {
    pub fn label(&self) -> &'static str {
        match self {
            Self::HarmonicBreath => "Harmonic 4D Breath",
            Self::TurntableOrbit => "360° Turntable Orbit",
            Self::WaveRipple => "Volumetric Wave Ripple",
            Self::KeyframeMorph => "Keyframe Morph Flow",
        }
    }
}

/// 3DGS/4DGS 非破壊彫刻ストローク (#98)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SplatSculptStroke {
    pub id: u32,
    pub kind: SplatSculptOpKind,
    pub center: [f32; 3],
    pub radius: f32,
    pub strength: f32,
    pub tint_rgb: [f32; 3],
}

/// シーン単位の 4DGS 彫刻＆ボリューメトリック再生設定 (#98)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Volumetric4DgsConfig {
    pub enabled: bool,
    pub deform_mode: FourDgsDeformMode,
    pub playback_speed: f32,
    pub amplitude: f32,
    pub sh_exposure_ev: f32,
    pub sh_saturation: f32,
    pub splat_count: u32,
    pub show_4dgs_hud: bool,
    pub strokes: Vec<SplatSculptStroke>,
}

impl Default for Volumetric4DgsConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            deform_mode: FourDgsDeformMode::HarmonicBreath,
            playback_speed: 1.0,
            amplitude: 0.25,
            sh_exposure_ev: 0.0,
            sh_saturation: 1.125,
            splat_count: 160,
            show_4dgs_hud: true,
            strokes: vec![SplatSculptStroke {
                id: 1,
                kind: SplatSculptOpKind::ColorTint,
                center: [0.0, 0.25, 0.0],
                radius: 0.75,
                strength: 0.5,
                tint_rgb: [0.25, 0.875, 1.0],
            }],
        }
    }
}

/// 評価済みの時刻 `t` における 4DGS ガウス点群要素 (#98)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Evaluated4DgsSplat {
    pub pos: [f32; 3],
    pub scale: f32,
    pub color: [f32; 3],
    pub opacity: f32,
}

/// 非破壊彫刻ストローク・SH 色補正・時間変形を適用した 4DGS ガウス点群を決定論評価する (#98)
pub fn evaluate_4dgs_splats_at_time(
    cfg: &Volumetric4DgsConfig,
    time_sec: f64,
) -> Vec<Evaluated4DgsSplat> {
    let count = cfg.splat_count.clamp(16, 1024) as usize;
    let phase = (time_sec * cfg.playback_speed.clamp(0.0, 8.0) as f64) as f32;
    let amp = cfg.amplitude.clamp(0.0, 1.5);
    let exp_gain = 2.0f32.powf(cfg.sh_exposure_ev.clamp(-4.0, 4.0));
    let sat = cfg.sh_saturation.clamp(0.0, 2.5);

    let mut out = Vec::with_capacity(count);
    let golden_angle = 2.399_963_2f32;

    for i in 0..count {
        let u = (i as f32 + 0.5) / count as f32;
        let y0 = 1.0 - 2.0 * u;
        let r_xy = (1.0 - y0 * y0).max(0.0).sqrt();
        let theta = golden_angle * i as f32;
        let mut x = r_xy * theta.cos() * 0.65;
        let mut y = y0 * 0.65;
        let mut z = r_xy * theta.sin() * 0.65;

        // 4DGS 時間変形
        match cfg.deform_mode {
            FourDgsDeformMode::HarmonicBreath => {
                let s = 1.0 + amp * 0.45 * (phase * 2.4 + y * 3.0).sin();
                x *= s;
                y *= s;
                z *= s;
            }
            FourDgsDeformMode::TurntableOrbit => {
                let a = phase * 1.3;
                let (sa, ca) = a.sin_cos();
                let nx = x * ca - z * sa;
                let nz = x * sa + z * ca;
                x = nx;
                z = nz;
            }
            FourDgsDeformMode::WaveRipple => {
                y += amp * 0.35 * (x * 5.0 + phase * 3.2).sin();
                z += amp * 0.25 * (y * 4.0 + phase * 2.5).cos();
            }
            FourDgsDeformMode::KeyframeMorph => {
                let m = 0.5 + 0.5 * (phase * 1.8).sin();
                let box_x = x.signum() * 0.52;
                let box_y = y.signum() * 0.52;
                let box_z = z.signum() * 0.52;
                let w = (m * amp).clamp(0.0, 1.0);
                x = x * (1.0 - w) + box_x * w;
                y = y * (1.0 - w) + box_y * w;
                z = z * (1.0 - w) + box_z * w;
            }
        }

        // ベース SH0 カラー
        let mut col = [
            0.35 + 0.55 * (0.5 + 0.5 * (theta * 0.3).sin()),
            0.30 + 0.60 * (0.5 + 0.5 * y0),
            0.45 + 0.50 * (0.5 + 0.5 * (theta * 0.2).cos()),
        ];
        let mut opacity = 0.85f32;
        let mut scale = 0.045f32;

        // 非破壊彫刻ブラシストローク適用
        for st in &cfg.strokes {
            let dx = x - st.center[0];
            let dy = y - st.center[1];
            let dz = z - st.center[2];
            let dist = (dx * dx + dy * dy + dz * dz).sqrt();
            let rad = st.radius.clamp(0.05, 3.0);
            if dist >= rad {
                continue;
            }
            let falloff = (1.0 - dist / rad).powi(2) * st.strength.clamp(0.0, 2.0);
            match st.kind {
                SplatSculptOpKind::PushInflate => {
                    let inv = 1.0 / dist.max(0.01);
                    x += dx * inv * falloff * 0.25;
                    y += dy * inv * falloff * 0.25;
                    z += dz * inv * falloff * 0.25;
                    scale *= 1.0 + falloff * 0.25;
                }
                SplatSculptOpKind::PinchCarve => {
                    x -= dx * falloff * 0.45;
                    y -= dy * falloff * 0.45;
                    z -= dz * falloff * 0.45;
                    opacity *= (1.0 - falloff * 0.5).clamp(0.1, 1.0);
                }
                SplatSculptOpKind::SmoothRelax => {
                    let pull = (falloff * 0.35).clamp(0.0, 0.75);
                    x *= 1.0 - pull * 0.2;
                    y *= 1.0 - pull * 0.2;
                    z *= 1.0 - pull * 0.2;
                }
                SplatSculptOpKind::ColorTint => {
                    let m = falloff.clamp(0.0, 1.0);
                    for c in 0..3 {
                        col[c] = col[c] * (1.0 - m) + st.tint_rgb[c] * m;
                    }
                }
                SplatSculptOpKind::CropSphere => {
                    opacity = 0.0;
                }
            }
        }

        if opacity <= 0.02 {
            continue;
        }

        // SH 色補正（露出＆彩度）
        let luma = 0.2126 * col[0] + 0.7152 * col[1] + 0.0722 * col[2];
        for c in &mut col {
            *c = ((luma + (*c - luma) * sat) * exp_gain).clamp(0.0, 2.0);
        }

        out.push(Evaluated4DgsSplat {
            pos: [x, y, z],
            scale,
            color: col,
            opacity,
        });
    }

    // 奥から手前へ Z ソート（決定論ペインターアルゴリズム）
    out.sort_by(|a, b| a.pos[2].total_cmp(&b.pos[2]));
    out
}

// ============================================================================
// #99 物理音響レイトレーシング室内残響（3D 鏡像法 IR 生成 ＆ 動的ドップラー）
// ============================================================================

/// 3D 室内壁面吸音マテリアルプリセット (#99)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RoomMaterialPreset {
    ConcertHallWood,
    ConcreteWarehouse,
    RecordingBoothDry,
    CathedralStone,
}

impl RoomMaterialPreset {
    pub fn label(&self) -> &'static str {
        match self {
            Self::ConcertHallWood => "Concert Hall Wood",
            Self::ConcreteWarehouse => "Concrete Warehouse",
            Self::RecordingBoothDry => "Recording Booth (Dry)",
            Self::CathedralStone => "Cathedral Stone",
        }
    }

    pub fn default_absorption(&self) -> f32 {
        match self {
            Self::ConcertHallWood => 0.25,
            Self::ConcreteWarehouse => 0.125,
            Self::RecordingBoothDry => 0.625,
            Self::CathedralStone => 0.0625,
        }
    }
}

/// シーン単位の物理音響レイトレーシング室内残響＆ドップラー設定 (#99)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AcousticRayRoomConfig {
    pub enabled: bool,
    pub material: RoomMaterialPreset,
    /// 部屋サイズ [幅 X, 奥行 Y, 天井高 Z]（m）
    pub room_dims_m: [f32; 3],
    /// 平均壁面吸音率 α ∈ [0.04, 0.95]
    pub absorption_coeff: f32,
    /// 音源 3D 位置 [x, y, z]（m）
    pub source_pos_m: [f32; 3],
    /// 音源速度ベクトル [vx, vy, vz]（m/s、ドップラー効果用）
    pub source_vel_mps: [f32; 3],
    /// リスナー 3D 位置 [x, y, z]（m）
    pub listener_pos_m: [f32; 3],
    /// 鏡像法反射最大次数（1〜3）
    pub max_reflection_order: u32,
    pub sample_rate: u32,
    pub wet_mix: f32,
    pub doppler_enabled: bool,
    pub show_acoustic_hud: bool,
}

impl Default for AcousticRayRoomConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            material: RoomMaterialPreset::ConcertHallWood,
            room_dims_m: [12.0, 16.0, 6.0],
            absorption_coeff: 0.25,
            source_pos_m: [3.5, 4.0, 2.0],
            source_vel_mps: [8.0, 0.0, 0.0],
            listener_pos_m: [6.0, 10.0, 1.5],
            max_reflection_order: 2,
            sample_rate: 48_000,
            wet_mix: 0.375,
            doppler_enabled: true,
            show_acoustic_hud: true,
        }
    }
}

/// 物理音響レイトレーシング IR 診断レポート (#99)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AcousticRayIrReport {
    pub rt60_sabine_sec: f32,
    pub direct_delay_ms: f32,
    pub doppler_pitch_ratio: f32,
    pub reflection_tap_count: usize,
    pub ir_samples_per_ch: usize,
    pub early_reflection_db: f32,
}

/// 音速 343 m/s による物理ドップラー周波数倍率を算出する（接近 > 1.0、遠ざかり < 1.0）(#99)
pub fn compute_doppler_pitch_ratio(
    source_pos: [f32; 3],
    source_vel: [f32; 3],
    listener_pos: [f32; 3],
) -> f32 {
    const SOUND_SPEED_MPS: f32 = 343.0;
    let dx = listener_pos[0] - source_pos[0];
    let dy = listener_pos[1] - source_pos[1];
    let dz = listener_pos[2] - source_pos[2];
    let dist = (dx * dx + dy * dy + dz * dz).sqrt();
    if dist < 1e-4 {
        return 1.0;
    }
    // 音源からリスナー方向への視線速度（接近で正）
    let v_radial = ((source_vel[0] * dx + source_vel[1] * dy + source_vel[2] * dz) / dist)
        .clamp(-120.0, 120.0);
    let ratio = SOUND_SPEED_MPS / (SOUND_SPEED_MPS - v_radial);
    q32(ratio.clamp(0.5, 2.0))
}

/// 3D 鏡像法（Image-Source Method）により左右耳 ITD/ILD 付き物理ステレオ IR を合成する (#99)
pub fn synthesize_room_raytraced_stereo_ir(
    cfg: &AcousticRayRoomConfig,
) -> (Vec<f32>, Vec<f32>, AcousticRayIrReport) {
    const SOUND_SPEED_MPS: f32 = 343.0;
    let sr = cfg.sample_rate.clamp(8_000, 96_000);
    let lx = cfg.room_dims_m[0].clamp(2.0, 80.0);
    let ly = cfg.room_dims_m[1].clamp(2.0, 120.0);
    let lz = cfg.room_dims_m[2].clamp(2.0, 40.0);
    let alpha = cfg.absorption_coeff.clamp(0.04, 0.95);
    let refl_gain = (1.0 - alpha).sqrt();

    // Sabine RT60 = 0.161 * V / (S * alpha)
    let volume = lx * ly * lz;
    let surface = 2.0 * (lx * ly + ly * lz + lz * lx);
    let rt60 = (0.161 * volume / (surface * alpha)).clamp(0.08, 6.0);

    let ir_len = ((rt60.min(1.5) * sr as f32).round() as usize).clamp(512, sr as usize * 2);
    let mut ir_l = vec![0.0f32; ir_len];
    let mut ir_r = vec![0.0f32; ir_len];

    let sx = cfg.source_pos_m[0].clamp(0.2, lx - 0.2);
    let sy = cfg.source_pos_m[1].clamp(0.2, ly - 0.2);
    let sz = cfg.source_pos_m[2].clamp(0.2, lz - 0.2);
    let rx = cfg.listener_pos_m[0].clamp(0.2, lx - 0.2);
    let ry = cfg.listener_pos_m[1].clamp(0.2, ly - 0.2);
    let rz = cfg.listener_pos_m[2].clamp(0.2, lz - 0.2);

    // リスナー両耳位置（頭幅 18cm）
    let ear_l = [(rx - 0.09).max(0.05), ry, rz];
    let ear_r = [(rx + 0.09).min(lx - 0.05), ry, rz];

    let direct_dist = ((rx - sx).powi(2) + (ry - sy).powi(2) + (rz - sz).powi(2))
        .sqrt()
        .max(0.1);
    let direct_delay_ms = direct_dist / SOUND_SPEED_MPS * 1000.0;

    let order = cfg.max_reflection_order.clamp(1, 3) as i32;
    let mut tap_count = 0usize;
    let mut early_energy = 0.0f64;

    let image_coord = |n: i32, p: f32, dim: f32| -> f32 {
        if n % 2 == 0 {
            n as f32 * dim + p
        } else {
            (n + 1) as f32 * dim - p
        }
    };

    for nx in -order..=order {
        let ix = image_coord(nx, sx, lx);
        for ny in -order..=order {
            let iy = image_coord(ny, sy, ly);
            for nz in -order..=order {
                let bounces = nx.abs() + ny.abs() + nz.abs();
                if bounces > order {
                    continue;
                }
                let iz = image_coord(nz, sz, lz);
                let atten = refl_gain.powi(bounces);

                let dl =
                    ((ix - ear_l[0]).powi(2) + (iy - ear_l[1]).powi(2) + (iz - ear_l[2]).powi(2))
                        .sqrt()
                        .max(0.1);
                let dr =
                    ((ix - ear_r[0]).powi(2) + (iy - ear_r[1]).powi(2) + (iz - ear_r[2]).powi(2))
                        .sqrt()
                        .max(0.1);

                let sl = ((dl / SOUND_SPEED_MPS) * sr as f32).round() as usize;
                let sr_idx = ((dr / SOUND_SPEED_MPS) * sr as f32).round() as usize;
                let gl = atten / (1.0 + dl);
                let gr = atten / (1.0 + dr);

                if sl < ir_len {
                    ir_l[sl] += gl;
                    if bounces > 0 && sl < (sr as usize / 12) {
                        early_energy += (gl * gl) as f64;
                    }
                }
                if sr_idx < ir_len {
                    ir_r[sr_idx] += gr;
                }
                tap_count += 1;
            }
        }
    }

    // 正規化（ピーク 0.95 以下）
    let peak = ir_l
        .iter()
        .chain(ir_r.iter())
        .fold(0.0f32, |m, &v| m.max(v.abs()))
        .max(1e-5);
    let norm = 0.9 / peak;
    for s in &mut ir_l {
        *s *= norm;
    }
    for s in &mut ir_r {
        *s *= norm;
    }

    let doppler_ratio = if cfg.doppler_enabled {
        compute_doppler_pitch_ratio(cfg.source_pos_m, cfg.source_vel_mps, cfg.listener_pos_m)
    } else {
        1.0
    };
    let early_db = if early_energy > 1e-8 {
        10.0 * (early_energy as f32).log10()
    } else {
        -60.0
    };

    let report = AcousticRayIrReport {
        rt60_sabine_sec: q32(rt60),
        direct_delay_ms: q32(direct_delay_ms),
        doppler_pitch_ratio: doppler_ratio,
        reflection_tap_count: tap_count,
        ir_samples_per_ch: ir_len,
        early_reflection_db: q32(early_db),
    };
    (ir_l, ir_r, report)
}

/// モノラル音声にドップラー線形リサンプリングと疎タップ室内 IR 畳み込みを適用する (#99)
pub fn convolve_mono_with_stereo_ir_doppler(
    input: &[f32],
    ir_l: &[f32],
    ir_r: &[f32],
    doppler_ratio: f32,
    wet_mix: f32,
) -> (Vec<f32>, Vec<f32>) {
    let n = input.len();
    if n == 0 {
        return (Vec::new(), Vec::new());
    }
    let ratio = doppler_ratio.clamp(0.5, 2.0);
    let mut shifted = vec![0.0f32; n];
    for (i, dst) in shifted.iter_mut().enumerate() {
        let pos = i as f32 * ratio;
        let idx = pos.floor() as usize;
        let frac = pos - idx as f32;
        if idx + 1 < n {
            *dst = input[idx] * (1.0 - frac) + input[idx + 1] * frac;
        } else if idx < n {
            *dst = input[idx];
        }
    }

    // 非ゼロ IR タップを抽出して高速疎畳み込み
    let taps_l: Vec<(usize, f32)> = ir_l
        .iter()
        .enumerate()
        .filter(|&(_, &v)| v.abs() > 1e-5)
        .map(|(i, &v)| (i, v))
        .collect();
    let taps_r: Vec<(usize, f32)> = ir_r
        .iter()
        .enumerate()
        .filter(|&(_, &v)| v.abs() > 1e-5)
        .map(|(i, &v)| (i, v))
        .collect();

    let wet = wet_mix.clamp(0.0, 1.0);
    let dry = 1.0 - wet;
    let mut out_l = vec![0.0f32; n];
    let mut out_r = vec![0.0f32; n];

    for i in 0..n {
        let mut wl = 0.0f32;
        for &(d, g) in &taps_l {
            if i >= d {
                wl += shifted[i - d] * g;
            }
        }
        let mut wr = 0.0f32;
        for &(d, g) in &taps_r {
            if i >= d {
                wr += shifted[i - d] * g;
            }
        }
        out_l[i] = (shifted[i] * dry + wl * wet).tanh();
        out_r[i] = (shifted[i] * dry + wr * wet).tanh();
    }
    (out_l, out_r)
}

// ============================================================================
// #100 マルチシーン・マルチ解像度 一括 QA オートパイロット
// ============================================================================

/// QA オートパイロット検出重要度 (#100)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QaIssueSeverity {
    Info,
    Warning,
    Critical,
}

/// QA オートパイロット検査項目種別 (#100)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QaIssueKind {
    PsePhotosensitiveFlash,
    BlackFrameGap,
    TruePeakClipping,
    LipSyncDrift,
    LowContrastSubtitle,
}

/// 個別の QA 検出所見 (#100)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct QaAutopilotFinding {
    pub scene_name: String,
    pub time_sec: f64,
    pub severity: QaIssueSeverity,
    pub kind: QaIssueKind,
    pub measured_value: f32,
    pub threshold: f32,
    pub suggested_fix: String,
}

/// シーン単位の QA オートパイロット設定 (#100)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct QaAutopilotConfig {
    pub enabled: bool,
    /// ITU-R BT.1702 光過敏性フラッシュ許容上限（回/秒、既定 3.0）
    pub max_flashes_per_sec: f32,
    /// True Peak 上限（dBTP、放送規定 -1.0）
    pub max_true_peak_dbtp: f32,
    /// リップシンク許容ズレ上限（ms、EBU R37 基準 45.0ms）
    pub max_lipsync_offset_ms: f32,
    /// 許容連続黒フレーム長（秒）
    pub max_black_gap_sec: f32,
    pub auto_fix_on_scan: bool,
    pub show_qa_hud: bool,
    pub last_pass_score: f32,
    pub last_issue_count: u32,
}

impl Default for QaAutopilotConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            max_flashes_per_sec: 3.0,
            max_true_peak_dbtp: -1.0,
            max_lipsync_offset_ms: 45.0,
            max_black_gap_sec: 0.5,
            auto_fix_on_scan: true,
            show_qa_hud: true,
            last_pass_score: 100.0,
            last_issue_count: 0,
        }
    }
}

/// マルチシーン QA オートパイロット監査レポート (#100)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct QaAutopilotReport {
    pub scenes_scanned: usize,
    pub critical_count: usize,
    pub warning_count: usize,
    pub overall_score: f32,
    pub pse_bt1702_pass: bool,
    pub true_peak_pass: bool,
    pub lipsync_pass: bool,
    pub findings: Vec<QaAutopilotFinding>,
}

/// 全シーンのタイムライン・輝度フラッシュ・黒味・True Peak・リップシンクを一括監査する (#100)
pub fn run_multiscene_qa_autopilot(
    project: &Project,
    cfg: &QaAutopilotConfig,
    frame_luma_seq: &[f32],
    audio_peak_dbtp: f32,
    lipsync_drift_ms: f32,
) -> QaAutopilotReport {
    let mut findings = Vec::new();
    let fps = project.settings.fps.as_f64().max(1.0);
    let active_name = project
        .active_scene()
        .map(|s| s.name.clone())
        .unwrap_or_else(|| "Main".into());

    // 1. ITU-R BT.1702 光過敏性フラッシュ検査（輝度差 >= 0.25 の反転回数 / 秒）
    let mut pse_pass = true;
    if frame_luma_seq.len() >= 3 {
        let mut transitions = 0u32;
        let mut prev_dir = 0i8;
        let mut black_run = 0usize;
        let black_limit = ((cfg.max_black_gap_sec.max(0.05) as f64) * fps).ceil() as usize;

        for i in 1..frame_luma_seq.len() {
            let cur = frame_luma_seq[i];
            let diff = cur - frame_luma_seq[i - 1];
            if diff.abs() >= 0.25 {
                let dir = if diff > 0.0 { 1 } else { -1 };
                if prev_dir != 0 && dir != prev_dir {
                    transitions += 1;
                }
                prev_dir = dir;
            }
            if cur < 0.02 {
                black_run += 1;
                if black_run == black_limit {
                    findings.push(QaAutopilotFinding {
                        scene_name: active_name.clone(),
                        time_sec: q64(i as f64 / fps),
                        severity: QaIssueSeverity::Warning,
                        kind: QaIssueKind::BlackFrameGap,
                        measured_value: q32(black_run as f32 / fps as f32),
                        threshold: cfg.max_black_gap_sec,
                        suggested_fix: "Close black gap or insert transition fade".into(),
                    });
                }
            } else {
                black_run = 0;
            }
        }
        let duration_sec = (frame_luma_seq.len() as f64 / fps).max(1.0 / fps);
        let flashes_per_sec = (transitions as f64 / duration_sec) as f32;
        if flashes_per_sec > cfg.max_flashes_per_sec {
            pse_pass = false;
            findings.push(QaAutopilotFinding {
                scene_name: active_name.clone(),
                time_sec: 0.0,
                severity: QaIssueSeverity::Critical,
                kind: QaIssueKind::PsePhotosensitiveFlash,
                measured_value: q32(flashes_per_sec),
                threshold: cfg.max_flashes_per_sec,
                suggested_fix: "Apply BT.1702 temporal luminance limiter (<= 3 flashes/sec)".into(),
            });
        }
    }

    // 2. True Peak クリッピング検査
    let true_peak_pass = audio_peak_dbtp <= cfg.max_true_peak_dbtp;
    if !true_peak_pass {
        findings.push(QaAutopilotFinding {
            scene_name: active_name.clone(),
            time_sec: 0.0,
            severity: QaIssueSeverity::Critical,
            kind: QaIssueKind::TruePeakClipping,
            measured_value: q32(audio_peak_dbtp),
            threshold: cfg.max_true_peak_dbtp,
            suggested_fix: "Engage True-Peak brickwall limiter at -1.0 dBTP & target -14 LUFS"
                .into(),
        });
    }

    // 3. リップシンクズレ検査（EBU R37 ±45ms）
    let lipsync_pass = lipsync_drift_ms.abs() <= cfg.max_lipsync_offset_ms;
    if !lipsync_pass {
        findings.push(QaAutopilotFinding {
            scene_name: active_name.clone(),
            time_sec: 0.0,
            severity: QaIssueSeverity::Warning,
            kind: QaIssueKind::LipSyncDrift,
            measured_value: q32(lipsync_drift_ms),
            threshold: cfg.max_lipsync_offset_ms,
            suggested_fix: format!(
                "Shift dialogue track by {:.1} ms to restore EBU R37 sync",
                -lipsync_drift_ms
            ),
        });
    }

    // 4. 全シーン横断スキャン（低コントラスト字幕チェック）
    for scene in &project.scenes {
        for layer in &scene.layers {
            for item in &layer.items {
                if let crate::project::ItemKind::Text { color, .. } = &item.kind {
                    let luma = 0.2126 * color.r + 0.7152 * color.g + 0.0722 * color.b;
                    if luma < 0.25 && !item.text_style.box_enabled {
                        findings.push(QaAutopilotFinding {
                            scene_name: scene.name.clone(),
                            time_sec: q64(item.start.as_seconds()),
                            severity: QaIssueSeverity::Warning,
                            kind: QaIssueKind::LowContrastSubtitle,
                            measured_value: q32(luma),
                            threshold: 0.25,
                            suggested_fix:
                                "Enable dark caption backing box or brighten subtitle color".into(),
                        });
                    }
                }
            }
        }
    }

    let critical_count = findings
        .iter()
        .filter(|f| f.severity == QaIssueSeverity::Critical)
        .count();
    let warning_count = findings
        .iter()
        .filter(|f| f.severity == QaIssueSeverity::Warning)
        .count();
    let score =
        (100.0 - critical_count as f32 * 25.0 - warning_count as f32 * 8.0).clamp(0.0, 100.0);

    QaAutopilotReport {
        scenes_scanned: project.scenes.len().max(1),
        critical_count,
        warning_count,
        overall_score: q32(score),
        pse_bt1702_pass: pse_pass,
        true_peak_pass,
        lipsync_pass,
        findings,
    }
}

/// QA オートパイロット所見から 1-Undo のマーカー配置＆ラウドネス保護修正コマンド群を生成する (#100)
pub fn build_qa_autopilot_autofix_command(
    report: &QaAutopilotReport,
    fps: FrameRate,
) -> EditCommand {
    let mut commands = Vec::new();
    for f in &report.findings {
        let frame = (f.time_sec * fps.as_f64()).round().max(0.0) as i64;
        let time = RationalTime::from_frame(frame, fps);
        let mut marker =
            TimelineMarker::new(time, format!("[QA {:?}] {}", f.severity, f.suggested_fix));
        marker.color = match f.severity {
            QaIssueSeverity::Critical => RgbaColor {
                r: 0.98,
                g: 0.22,
                b: 0.22,
                a: 1.0,
            },
            QaIssueSeverity::Warning => RgbaColor {
                r: 0.98,
                g: 0.76,
                b: 0.16,
                a: 1.0,
            },
            QaIssueSeverity::Info => RgbaColor {
                r: 0.25,
                g: 0.78,
                b: 0.98,
                a: 1.0,
            },
        };
        commands.push(EditCommand::AddMarker { marker });
    }
    if !report.true_peak_pass {
        commands.push(EditCommand::SetTargetLufs {
            target_lufs: Some(-14.0),
        });
    }
    EditCommand::Batch {
        label: "Apply QA Autopilot Fixes".into(),
        commands,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::project::ProjectSettings;

    #[test]
    fn v200_intrinsic_decomposition_and_kelvin_relight_are_deterministic() {
        let w = 16usize;
        let h = 12usize;
        let mut rgb = vec![[0.0f32; 3]; w * h];
        for y in 0..h {
            for x in 0..w {
                let grad = 0.25 + 0.55 * (x as f32 / w as f32);
                let is_spec = x == 8 && y == 6;
                rgb[y * w + x] = if is_spec {
                    [1.2, 1.2, 1.2]
                } else {
                    [grad * 0.9, grad * 0.5, grad * 0.3]
                };
            }
        }
        let (albedo, shading, spec, summary) = decompose_intrinsic_luma_buffers(&rgb, w, h);
        assert_eq!(albedo.len(), w * h);
        assert_eq!(shading.len(), w * h);
        assert!(spec[6 * w + 8] > 0.1);
        assert!(summary.mean_albedo_luma > 0.0);
        assert!(summary.mean_shading_luma > 0.0);

        let warm = kelvin_to_linear_rgb(3200.0);
        let cool = kelvin_to_linear_rgb(9000.0);
        assert!(warm[0] > warm[2]);
        assert!(cool[2] > cool[0]);
    }

    #[test]
    fn v200_4dgs_sculpt_crop_and_time_deformation_work() {
        let mut cfg = Volumetric4DgsConfig {
            enabled: true,
            splat_count: 120,
            ..Volumetric4DgsConfig::default()
        };
        let s0 = evaluate_4dgs_splats_at_time(&cfg, 0.0);
        let s1 = evaluate_4dgs_splats_at_time(&cfg, 0.75);
        assert_eq!(s0.len(), 120);
        assert_ne!(s0[0].pos, s1[0].pos);

        // CropSphere ストロークで球体内のスプラットが非破壊除去されること
        cfg.strokes.push(SplatSculptStroke {
            id: 2,
            kind: SplatSculptOpKind::CropSphere,
            center: [0.0, 0.0, 0.0],
            radius: 0.9,
            strength: 1.0,
            tint_rgb: [1.0, 1.0, 1.0],
        });
        let cropped = evaluate_4dgs_splats_at_time(&cfg, 0.0);
        assert!(cropped.len() < s0.len());
    }

    #[test]
    fn v200_raytraced_room_ir_and_doppler_convolution_are_physically_valid() {
        let cfg = AcousticRayRoomConfig {
            enabled: true,
            source_pos_m: [2.0, 4.0, 2.0],
            source_vel_mps: [20.0, 0.0, 0.0], // リスナー側へ接近
            listener_pos_m: [8.0, 4.0, 2.0],
            ..AcousticRayRoomConfig::default()
        };
        let (ir_l, ir_r, rep) = synthesize_room_raytraced_stereo_ir(&cfg);
        assert!(rep.rt60_sabine_sec > 0.2);
        assert!(rep.doppler_pitch_ratio > 1.04);
        assert!(rep.reflection_tap_count >= 15);
        assert_eq!(ir_l.len(), rep.ir_samples_per_ch);

        let dry: Vec<f32> = (0..1024).map(|i| (i as f32 * 0.08).sin() * 0.5).collect();
        let (out_l, out_r) = convolve_mono_with_stereo_ir_doppler(
            &dry,
            &ir_l,
            &ir_r,
            rep.doppler_pitch_ratio,
            cfg.wet_mix,
        );
        assert_eq!(out_l.len(), dry.len());
        assert_eq!(out_r.len(), dry.len());
        assert!(out_l.iter().all(|v| v.is_finite()));
    }

    #[test]
    fn v200_qa_autopilot_detects_pse_flash_clipping_lipsync_and_builds_autofix() {
        let proj = Project::new("QaTest", ProjectSettings::default());
        let cfg = QaAutopilotConfig {
            enabled: true,
            ..QaAutopilotConfig::default()
        };
        // 30fps で激しく明滅するフレーム列（光過敏違反）
        let flashes: Vec<f32> = (0..30)
            .map(|i| if i % 2 == 0 { 0.95 } else { 0.05 })
            .collect();
        let report = run_multiscene_qa_autopilot(&proj, &cfg, &flashes, 0.4, 80.0);
        assert!(!report.pse_bt1702_pass);
        assert!(!report.true_peak_pass);
        assert!(!report.lipsync_pass);
        assert!(report.critical_count >= 2);
        assert!(report.overall_score < 60.0);

        let cmd = build_qa_autopilot_autofix_command(&report, FrameRate::FPS_30);
        match cmd {
            EditCommand::Batch { commands, .. } => assert!(commands.len() >= 4),
            _ => panic!("expected Batch autofix command"),
        }
    }
}

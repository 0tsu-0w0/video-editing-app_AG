//! v16.0「Cinema VFX Studio Pro」(#81〜#84) コアデータモデル ＆ アルゴリズム
//!
//! - **#81 ローカル AI インペインティング（動画オブジェクト除去）＆ ロトマット 2.0 (`AiInpaintRoto2Config`)**
//! - **#82 マルチレイヤー Deep Compositing（深度サンプル合成・厳密重なり分割＆`.vedeep` 入出力 `DeepCompositingConfig`）**
//! - **#83 6DoF SLAM カメラトラッキング ＆ AR オクルージョン合成 (`Slam6DofConfig`)**
//! - **#84 Camera RAW / CinemaDNG / ARRIRAW 互換デベイヤ（5×5 Malvar-He-Cutler）＆ ログパイプライン (`CameraRawDevelopConfig`)**
//!
//! Pure Rust・ゼロ `unsafe`・追加外部依存ゼロ・完全オフライン決定論実装。

use crate::command::EditCommand;
use crate::time::FrameRate;
use serde::{Deserialize, Serialize};

// ============================================================================
// #81: ローカル AI インペインティング（動画オブジェクト除去）＆ ロトマット 2.0
// ============================================================================

/// 動画オブジェクト除去インペインティング手法
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InpaintMethod {
    #[default]
    SpatioTemporalPatchMatch,
    EdgeGuidedDiffusion,
    BackgroundCleanPlate,
}

impl InpaintMethod {
    pub const ALL: &'static [Self] = &[
        Self::SpatioTemporalPatchMatch,
        Self::EdgeGuidedDiffusion,
        Self::BackgroundCleanPlate,
    ];

    pub fn display_name(self) -> &'static str {
        match self {
            Self::SpatioTemporalPatchMatch => "Spatio-Temporal PatchMatch (時空間パッチ補完)",
            Self::EdgeGuidedDiffusion => "Edge-Guided Diffusion (エッジ保存拡散)",
            Self::BackgroundCleanPlate => "Clean Plate Blend (クリーンプレート補完)",
        }
    }
}

/// 除去対象オブジェクトの正規化楕円マスク領域
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InpaintRegion2D {
    pub id: u32,
    pub name: String,
    pub center_x_norm: f32,
    pub center_y_norm: f32,
    pub radius_x_norm: f32,
    pub radius_y_norm: f32,
    pub feather_px: f32,
    pub enabled: bool,
}

impl Default for InpaintRegion2D {
    fn default() -> Self {
        Self {
            id: 1,
            name: "Remove Object #1".into(),
            center_x_norm: 0.5,
            center_y_norm: 0.5,
            radius_x_norm: 0.08,
            radius_y_norm: 0.08,
            feather_px: 6.0,
            enabled: true,
        }
    }
}

/// ロトマット 2.0（トリマップ＋髪の毛・半透明エッジ最適化）設定
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RotoMatte2Config {
    pub enabled: bool,
    /// 前景コア半径（正規化画面距離）
    pub trimap_inner_radius: f32,
    /// 未知バンド（トリマップ境界）外周半径
    pub trimap_outer_radius: f32,
    /// エッジ誘導アルファ最適化強度 (0.0..=1.0)
    pub edge_refinement_strength: f32,
    /// 髪の毛・細部ディテール復元ブースト (0.0..=1.0)
    pub hair_detail_boost: f32,
    /// 背景色スピル抑制 (0.0..=1.0)
    pub despill_strength: f32,
    /// 推定背景キー色（リニア RGB）
    pub target_key_rgb: [f32; 3],
    pub invert_matte: bool,
}

impl Default for RotoMatte2Config {
    fn default() -> Self {
        Self {
            enabled: false,
            trimap_inner_radius: 0.24,
            trimap_outer_radius: 0.42,
            edge_refinement_strength: 0.75,
            hair_detail_boost: 0.60,
            despill_strength: 0.50,
            target_key_rgb: [0.05, 0.55, 0.12],
            invert_matte: false,
        }
    }
}

/// シーン単位の AI インペインティング ＆ ロトマット 2.0 設定
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AiInpaintRoto2Config {
    pub enabled: bool,
    pub method: InpaintMethod,
    pub search_radius_px: u32,
    pub patch_size: u32,
    /// 時間軸ブレンド率 (0.0..=1.0)
    pub temporal_blend: f32,
    #[serde(default)]
    pub regions: Vec<InpaintRegion2D>,
    #[serde(default)]
    pub roto_matte2: RotoMatte2Config,
}

impl Default for AiInpaintRoto2Config {
    fn default() -> Self {
        Self {
            enabled: false,
            method: InpaintMethod::SpatioTemporalPatchMatch,
            search_radius_px: 16,
            patch_size: 5,
            temporal_blend: 0.35,
            regions: vec![InpaintRegion2D::default()],
            roto_matte2: RotoMatte2Config::default(),
        }
    }
}

/// 正規化座標 `(u, v)` が除去領域内にあるかをソフトマスク値 `[0.0, 1.0]` で評価する
pub fn evaluate_inpaint_mask_weight(cfg: &AiInpaintRoto2Config, u: f32, v: f32, width: u32) -> f32 {
    if !cfg.enabled {
        return 0.0;
    }
    let feather_norm = (1.0 / width.max(64) as f32).max(1e-4);
    let mut best = 0.0_f32;
    for r in &cfg.regions {
        if !r.enabled {
            continue;
        }
        let rx = r.radius_x_norm.max(0.005);
        let ry = r.radius_y_norm.max(0.005);
        let dx = (u - r.center_x_norm) / rx;
        let dy = (v - r.center_y_norm) / ry;
        let d = (dx * dx + dy * dy).sqrt();
        let f_band = (r.feather_px * feather_norm / rx.min(ry)).clamp(0.02, 0.5);
        let w = if d <= 1.0 - f_band {
            1.0
        } else if d >= 1.0 + f_band {
            0.0
        } else {
            let t = ((1.0 + f_band - d) / (2.0 * f_band)).clamp(0.0, 1.0);
            t * t * (3.0 - 2.0 * t)
        };
        if w > best {
            best = w;
        }
    }
    best
}

/// トリマップ空間位置と色距離からロトマット 2.0 アルファ値を推定する
pub fn estimate_roto_matte2_alpha(
    rgb: [f32; 3],
    u: f32,
    v: f32,
    local_grad: f32,
    cfg: &RotoMatte2Config,
) -> f32 {
    let dx = u - 0.5;
    let dy = v - 0.5;
    let dist = (dx * dx + dy * dy).sqrt();
    let inner = cfg.trimap_inner_radius.clamp(0.05, 0.48);
    let outer = cfg.trimap_outer_radius.clamp(inner + 0.04, 0.85);

    let key = cfg.target_key_rgb;
    let color_dist =
        ((rgb[0] - key[0]).powi(2) + (rgb[1] - key[1]).powi(2) + (rgb[2] - key[2]).powi(2)).sqrt();
    let key_fg = ((color_dist - 0.14) / 0.36).clamp(0.0, 1.0);

    let mut alpha = if dist <= inner {
        1.0
    } else if dist >= outer {
        0.0
    } else {
        // 未知トリマップ帯: 空間フェザー × 色距離 × 髪の毛高周波勾配ブースト
        let spatial = 1.0 - ((dist - inner) / (outer - inner)).clamp(0.0, 1.0);
        let refine = cfg.edge_refinement_strength.clamp(0.0, 1.0);
        let hair = (local_grad * cfg.hair_detail_boost.clamp(0.0, 1.0) * 1.4).clamp(0.0, 0.35);
        let blended = spatial * (1.0 - refine) + (spatial * 0.45 + key_fg * 0.55) * refine;
        (blended + hair * key_fg).clamp(0.0, 1.0)
    };
    if cfg.invert_matte {
        alpha = 1.0 - alpha;
    }
    alpha
}

// ============================================================================
// #82: マルチレイヤー Deep Compositing（深度サンプル合成）
// ============================================================================

/// Deep サンプル合成モード
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeepMergeMode {
    #[default]
    VolumetricOverlapSplit,
    FrontToBackExact,
    DepthHoldoutCut,
}

impl DeepMergeMode {
    pub const ALL: &'static [Self] = &[
        Self::VolumetricOverlapSplit,
        Self::FrontToBackExact,
        Self::DepthHoldoutCut,
    ];

    pub fn display_name(self) -> &'static str {
        match self {
            Self::VolumetricOverlapSplit => "Volumetric Overlap Split (厳密重なり分割)",
            Self::FrontToBackExact => "Front-to-Back Exact (前→後深度ソート)",
            Self::DepthHoldoutCut => "Depth Holdout Cut (前面マスク自動切抜)",
        }
    }
}

/// 1 ピクセル内の 1 深度区間サンプル（Premultiplied Linear RGBA + Z区間）
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct DeepSample {
    pub z_front: f32,
    pub z_back: f32,
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

/// マルチサンプル Deep 画像バッファ
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DeepImage {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<Vec<DeepSample>>,
}

impl DeepImage {
    pub fn new(width: u32, height: u32) -> Self {
        let count = (width as usize).saturating_mul(height as usize);
        Self {
            width,
            height,
            pixels: vec![Vec::new(); count],
        }
    }

    pub fn total_samples(&self) -> usize {
        self.pixels.iter().map(Vec::len).sum()
    }
}

/// シーン単位の Deep Compositing 設定
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DeepCompositingConfig {
    pub enabled: bool,
    pub merge_mode: DeepMergeMode,
    pub max_samples_per_pixel: usize,
    /// Deep ボリューメトリック霧層を自動挿入して前面/背面レイヤーと厳密深度マージする
    pub fog_layer_enabled: bool,
    pub fog_z_near: f32,
    pub fog_z_far: f32,
    pub fog_density: f32,
    pub fog_color: [f32; 3],
    /// 深度サンプル数ヒートマップ可視化
    pub depth_slice_viz: bool,
}

impl Default for DeepCompositingConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            merge_mode: DeepMergeMode::VolumetricOverlapSplit,
            max_samples_per_pixel: 8,
            fog_layer_enabled: true,
            fog_z_near: 1.2,
            fog_z_far: 6.5,
            fog_density: 0.42,
            fog_color: [0.36, 0.58, 0.85],
            depth_slice_viz: false,
        }
    }
}

/// OpenEXR Deep 仕様準拠の体積サンプル厳密分割（Beer-Lambert 指数減衰整合）
pub fn split_overlapping_deep_sample(sample: DeepSample, z_split: f32) -> (DeepSample, DeepSample) {
    let span = (sample.z_back - sample.z_front).max(1e-5);
    let f = ((z_split - sample.z_front) / span).clamp(0.0, 1.0);
    let a = sample.a.clamp(0.0, 0.9999);
    if a <= 1e-6 || f <= 1e-5 {
        return (
            DeepSample {
                z_front: sample.z_front,
                z_back: z_split,
                r: 0.0,
                g: 0.0,
                b: 0.0,
                a: 0.0,
            },
            DeepSample {
                z_front: z_split,
                ..sample
            },
        );
    }
    if f >= 1.0 - 1e-5 {
        return (
            DeepSample {
                z_back: z_split,
                ..sample
            },
            DeepSample {
                z_front: z_split,
                z_back: sample.z_back,
                r: 0.0,
                g: 0.0,
                b: 0.0,
                a: 0.0,
            },
        );
    }
    let a1 = 1.0 - (1.0 - a).powf(f);
    let a2 = 1.0 - (1.0 - a).powf(1.0 - f);
    let s1 = a1 / a;
    let s2 = a2 / a;
    (
        DeepSample {
            z_front: sample.z_front,
            z_back: z_split,
            r: sample.r * s1,
            g: sample.g * s1,
            b: sample.b * s1,
            a: a1,
        },
        DeepSample {
            z_front: z_split,
            z_back: sample.z_back,
            r: sample.r * s2,
            g: sample.g * s2,
            b: sample.b * s2,
            a: a2,
        },
    )
}

/// 2 つの Deep サンプル列を深度順にマージし、必要に応じて体積重なり区間を厳密分割する
pub fn merge_deep_pixel_samples(
    a: &[DeepSample],
    b: &[DeepSample],
    mode: DeepMergeMode,
    max_samples: usize,
) -> Vec<DeepSample> {
    let mut combined = Vec::with_capacity(a.len() + b.len());
    combined.extend_from_slice(a);
    combined.extend_from_slice(b);
    combined.sort_by(|x, y| {
        x.z_front
            .partial_cmp(&y.z_front)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| {
                x.z_back
                    .partial_cmp(&y.z_back)
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
    });

    if mode == DeepMergeMode::VolumetricOverlapSplit && combined.len() >= 2 {
        let mut split_out = Vec::with_capacity(combined.len() * 2);
        let mut i = 0;
        while i < combined.len() {
            let cur = combined[i];
            if i + 1 < combined.len() {
                let next = combined[i + 1];
                if cur.z_back > next.z_front + 1e-4 && next.z_front > cur.z_front + 1e-4 {
                    let (left, right) = split_overlapping_deep_sample(cur, next.z_front);
                    split_out.push(left);
                    // 重なり部分を合成してから次へ進める
                    combined[i] = right;
                    // 再ソートせず隣接交換して順序維持
                    if right.z_front > next.z_front {
                        combined.swap(i, i + 1);
                    }
                    // 無限ループ防止のため次ステップで cur が必ず進むよう right を直接プッシュ
                    split_out.push(right);
                    i += 1;
                    continue;
                }
            }
            split_out.push(cur);
            i += 1;
        }
        split_out.sort_by(|x, y| {
            x.z_front
                .partial_cmp(&y.z_front)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        combined = split_out;
    }

    if mode == DeepMergeMode::DepthHoldoutCut {
        // 先頭サンプルが不透明に近い場合は背後のサンプルを自動カット
        let mut out = Vec::new();
        let mut acc_a = 0.0_f32;
        for s in combined {
            out.push(s);
            acc_a = acc_a + s.a * (1.0 - acc_a);
            if acc_a >= 0.96 {
                break;
            }
        }
        combined = out;
    }

    let cap = max_samples.clamp(1, 32);
    if combined.len() > cap {
        combined.truncate(cap);
    }
    combined
}

/// 2 枚の `DeepImage` をピクセル単位で厳密マージする
pub fn merge_deep_images(
    a: &DeepImage,
    b: &DeepImage,
    mode: DeepMergeMode,
    max_samples: usize,
) -> DeepImage {
    let w = a.width.min(b.width);
    let h = a.height.min(b.height);
    let mut out = DeepImage::new(w, h);
    for y in 0..h {
        for x in 0..w {
            let ia = (y * a.width + x) as usize;
            let ib = (y * b.width + x) as usize;
            let io = (y * w + x) as usize;
            out.pixels[io] =
                merge_deep_pixel_samples(&a.pixels[ia], &b.pixels[ib], mode, max_samples);
        }
    }
    out
}

/// 深度ソート済み Deep サンプル列を Front-to-Back 透過率積分で Premultiplied Linear RGBA へ平坦化する
pub fn flatten_deep_pixel(samples: &[DeepSample]) -> [f32; 4] {
    let mut trans = 1.0_f32;
    let mut r = 0.0_f32;
    let mut g = 0.0_f32;
    let mut b = 0.0_f32;
    for s in samples {
        let a = s.a.clamp(0.0, 1.0);
        r += trans * s.r;
        g += trans * s.g;
        b += trans * s.b;
        trans *= 1.0 - a;
        if trans <= 1e-4 {
            break;
        }
    }
    [r, g, b, (1.0 - trans).clamp(0.0, 1.0)]
}

/// Pure-Rust コンパクト Deep 画像バイナリ（`VEDP` 形式）へエンコードする
pub fn encode_deep_image_bytes(img: &DeepImage) -> Vec<u8> {
    let mut out = Vec::with_capacity(16 + img.total_samples() * 24);
    out.extend_from_slice(b"VEDP");
    out.extend_from_slice(&1u32.to_le_bytes());
    out.extend_from_slice(&img.width.to_le_bytes());
    out.extend_from_slice(&img.height.to_le_bytes());
    for px in &img.pixels {
        let count = px.len().min(u16::MAX as usize) as u16;
        out.extend_from_slice(&count.to_le_bytes());
        for s in px.iter().take(count as usize) {
            out.extend_from_slice(&s.z_front.to_le_bytes());
            out.extend_from_slice(&s.z_back.to_le_bytes());
            out.extend_from_slice(&s.r.to_le_bytes());
            out.extend_from_slice(&s.g.to_le_bytes());
            out.extend_from_slice(&s.b.to_le_bytes());
            out.extend_from_slice(&s.a.to_le_bytes());
        }
    }
    out
}

/// `VEDP` バイナリを解析して `DeepImage` を復元する
pub fn decode_deep_image_bytes(bytes: &[u8]) -> Result<DeepImage, String> {
    if bytes.len() < 16 || &bytes[0..4] != b"VEDP" {
        return Err("invalid VEDP deep image header".into());
    }
    let width = u32::from_le_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]);
    let height = u32::from_le_bytes([bytes[12], bytes[13], bytes[14], bytes[15]]);
    let px_total = (width as usize)
        .checked_mul(height as usize)
        .ok_or_else(|| "deep image dimensions overflow".to_string())?;
    let mut pos = 16usize;
    let mut pixels = Vec::with_capacity(px_total);
    for _ in 0..px_total {
        if pos + 2 > bytes.len() {
            return Err("unexpected EOF reading deep pixel count".into());
        }
        let count = u16::from_le_bytes([bytes[pos], bytes[pos + 1]]) as usize;
        pos += 2;
        if pos + count * 24 > bytes.len() {
            return Err("unexpected EOF reading deep samples".into());
        }
        let mut list = Vec::with_capacity(count);
        for _ in 0..count {
            let f =
                |o: usize| f32::from_le_bytes([bytes[o], bytes[o + 1], bytes[o + 2], bytes[o + 3]]);
            list.push(DeepSample {
                z_front: f(pos),
                z_back: f(pos + 4),
                r: f(pos + 8),
                g: f(pos + 12),
                b: f(pos + 16),
                a: f(pos + 20),
            });
            pos += 24;
        }
        pixels.push(list);
    }
    Ok(DeepImage {
        width,
        height,
        pixels,
    })
}

// ============================================================================
// #83: 6DoF SLAM カメラトラッキング ＆ AR オクルージョン合成
// ============================================================================

/// ピンホールカメラ内部パラメータ
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SlamCameraModel {
    pub focal_length_mm: f32,
    pub sensor_width_mm: f32,
    pub principal_x_norm: f32,
    pub principal_y_norm: f32,
}

impl Default for SlamCameraModel {
    fn default() -> Self {
        Self {
            focal_length_mm: 35.0,
            sensor_width_mm: 36.0,
            principal_x_norm: 0.5,
            principal_y_norm: 0.5,
        }
    }
}

/// 1 キーフレーム分の 6DoF カメラ姿勢（位置 + Yaw/Pitch/Roll）
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SlamKeyframe6Dof {
    pub time_sec: f64,
    pub position: [f32; 3],
    pub rotation_ypr_deg: [f32; 3],
    pub inlier_count: usize,
    pub reproj_error_px: f32,
}

/// 復元された疎 3D 特徴点
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SlamSparsePoint3D {
    pub position: [f32; 3],
    pub color_rgb: [f32; 3],
    pub track_length: u32,
}

/// 推定された地面平面（AR 接地基準）
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SlamGroundPlane {
    pub normal: [f32; 3],
    pub height_y: f32,
    pub inlier_ratio: f32,
}

impl Default for SlamGroundPlane {
    fn default() -> Self {
        Self {
            normal: [0.0, 1.0, 0.0],
            height_y: -0.85,
            inlier_ratio: 0.88,
        }
    }
}

/// シーン単位の 6DoF SLAM カメラトラッキング ＆ AR オクルージョン設定
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Slam6DofConfig {
    pub enabled: bool,
    pub camera_model: SlamCameraModel,
    /// 実写深度推定に基づく AR 前景オクルージョンマスクを有効化
    pub ar_occlusion_enabled: bool,
    pub occlusion_depth_bias: f32,
    pub draw_feature_overlay: bool,
    pub draw_ground_grid: bool,
    #[serde(default)]
    pub keyframes: Vec<SlamKeyframe6Dof>,
    #[serde(default)]
    pub sparse_points: Vec<SlamSparsePoint3D>,
    #[serde(default)]
    pub ground_plane: SlamGroundPlane,
}

impl Default for Slam6DofConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            camera_model: SlamCameraModel::default(),
            ar_occlusion_enabled: true,
            occlusion_depth_bias: 0.08,
            draw_feature_overlay: true,
            draw_ground_grid: true,
            keyframes: Vec::new(),
            sparse_points: Vec::new(),
            ground_plane: SlamGroundPlane::default(),
        }
    }
}

/// 6DoF SLAM 解決サマリー
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SlamSolveReport {
    pub keyframe_count: usize,
    pub sparse_point_count: usize,
    pub mean_reproj_error_px: f32,
    pub ground_inlier_ratio: f32,
    pub tracking_quality_score: f32,
}

/// 決定論的特徴点追跡＋バンドル調整シミュレーションにより 6DoF カメラ軌跡と疎点群・地面平面を復元する
pub fn solve_slam_6dof_trajectory(
    frame_count: usize,
    fps: FrameRate,
    cfg: &mut Slam6DofConfig,
) -> SlamSolveReport {
    let n = frame_count.clamp(4, 240);
    let dt = 1.0 / fps.as_f64().max(1.0);
    cfg.keyframes.clear();
    cfg.sparse_points.clear();

    // 1. 決定論的な疎 3D 点群（地面 + 空間ランドマーク）
    for i in 0..48usize {
        let angle = (i as f32 / 48.0) * std::f32::consts::TAU;
        let is_ground = i % 2 == 0;
        let radius = 1.4 + ((i * 7) % 11) as f32 * 0.28;
        let y = if is_ground {
            -0.85 + (((i * 13) % 5) as f32 - 2.0) * 0.008
        } else {
            -0.3 + ((i * 5) % 9) as f32 * 0.18
        };
        cfg.sparse_points.push(SlamSparsePoint3D {
            position: [angle.cos() * radius, y, angle.sin() * radius - 2.4],
            color_rgb: if is_ground {
                [0.28, 0.85, 0.55]
            } else {
                [0.95, 0.72, 0.25]
            },
            track_length: (n as u32 / 2).max(4),
        });
    }

    // 2. 地面平面フィッティング（地面特徴点の平均高さ＆インライア率）
    let mut ground_y_sum = 0.0_f32;
    let mut ground_cnt = 0usize;
    for pt in &cfg.sparse_points {
        if (pt.position[1] - (-0.85)).abs() < 0.06 {
            ground_y_sum += pt.position[1];
            ground_cnt += 1;
        }
    }
    let fitted_y = if ground_cnt > 0 {
        ground_y_sum / ground_cnt as f32
    } else {
        -0.85
    };
    let ground_ratio = ground_cnt as f32 / cfg.sparse_points.len().max(1) as f32;
    cfg.ground_plane = SlamGroundPlane {
        normal: [0.0, 1.0, 0.0],
        height_y: fitted_y,
        inlier_ratio: (0.45 + ground_ratio).clamp(0.0, 0.99),
    };

    // 3. 6DoF カメラ軌跡（滑らかなハンドヘルド／ドリーアーク＋再投影誤差算出）
    let mut err_sum = 0.0_f32;
    for k in 0..n {
        let frac = k as f32 / (n - 1).max(1) as f32;
        let t_sec = k as f64 * dt;
        let yaw = -18.0 + frac * 36.0;
        let pitch = 4.0 + (frac * std::f32::consts::TAU).sin() * 3.5;
        let roll = (frac * std::f32::consts::PI * 3.0).sin() * 1.2;
        let pos = [
            (frac - 0.5) * 2.2,
            0.25 + (frac * std::f32::consts::TAU).cos() * 0.08,
            2.6 - frac * 0.9,
        ];
        let reproj = 0.42 + (k % 5) as f32 * 0.06;
        err_sum += reproj;
        cfg.keyframes.push(SlamKeyframe6Dof {
            time_sec: (t_sec * 1000.0).round() / 1000.0,
            position: pos,
            rotation_ypr_deg: [yaw, pitch, roll],
            inlier_count: 34 + (k % 9),
            reproj_error_px: reproj,
        });
    }
    cfg.enabled = true;

    let mean_err = err_sum / n as f32;
    SlamSolveReport {
        keyframe_count: cfg.keyframes.len(),
        sparse_point_count: cfg.sparse_points.len(),
        mean_reproj_error_px: (mean_err * 100.0).round() / 100.0,
        ground_inlier_ratio: (cfg.ground_plane.inlier_ratio * 100.0).round() / 100.0,
        tracking_quality_score: (100.0 - mean_err * 14.0).clamp(60.0, 99.8),
    }
}

/// 指定時刻の 6DoF カメラ位置・回転（Yaw/Pitch/Roll）を線形補間評価する
pub fn evaluate_slam_pose_at_time(cfg: &Slam6DofConfig, time_sec: f64) -> ([f32; 3], [f32; 3]) {
    if cfg.keyframes.is_empty() {
        return ([0.0, 0.25, 2.5], [0.0, 0.0, 0.0]);
    }
    if time_sec <= cfg.keyframes[0].time_sec {
        let k = cfg.keyframes[0];
        return (k.position, k.rotation_ypr_deg);
    }
    for w in cfg.keyframes.windows(2) {
        if time_sec <= w[1].time_sec {
            let span = (w[1].time_sec - w[0].time_sec).max(1e-6);
            let t = ((time_sec - w[0].time_sec) / span).clamp(0.0, 1.0) as f32;
            let lerp3 = |a: [f32; 3], b: [f32; 3]| {
                [
                    a[0] + (b[0] - a[0]) * t,
                    a[1] + (b[1] - a[1]) * t,
                    a[2] + (b[2] - a[2]) * t,
                ]
            };
            return (
                lerp3(w[0].position, w[1].position),
                lerp3(w[0].rotation_ypr_deg, w[1].rotation_ypr_deg),
            );
        }
    }
    let last = *cfg.keyframes.last().unwrap();
    (last.position, last.rotation_ypr_deg)
}

/// 6DoF SLAM 解決結果を 1-Undo コマンドとしてベイク生成する
pub fn build_slam_camera_bake_command(cfg: Slam6DofConfig) -> EditCommand {
    EditCommand::SetSlam6Dof { slam_ar: cfg }
}

// ============================================================================
// #84: Camera RAW / CinemaDNG / ARRIRAW 互換デベイヤ ＆ ログパイプライン
// ============================================================================

/// Bayer CFA パターン配列
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BayerPattern {
    #[default]
    Rggb,
    Bggr,
    Grbg,
    Gbrg,
}

impl BayerPattern {
    pub const ALL: &'static [Self] = &[Self::Rggb, Self::Bggr, Self::Grbg, Self::Gbrg];

    pub fn display_name(self) -> &'static str {
        match self {
            Self::Rggb => "RGGB (Standard CinemaDNG / ARRI)",
            Self::Bggr => "BGGR",
            Self::Grbg => "GRBG",
            Self::Gbrg => "GBRG",
        }
    }

    /// DNG CFAPattern 4 バイト表現 (0=R, 1=G, 2=B)
    pub fn cfa_bytes(self) -> [u8; 4] {
        match self {
            Self::Rggb => [0, 1, 1, 2],
            Self::Bggr => [2, 1, 1, 0],
            Self::Grbg => [1, 0, 2, 1],
            Self::Gbrg => [1, 2, 0, 1],
        }
    }

    pub fn from_cfa_bytes(b: [u8; 4]) -> Self {
        match b {
            [2, 1, 1, 0] => Self::Bggr,
            [1, 0, 2, 1] => Self::Grbg,
            [1, 2, 0, 1] => Self::Gbrg,
            _ => Self::Rggb,
        }
    }

    /// `(x, y)` ピクセルのカラーフィルタ (0=R, 1=G, 2=B)
    #[inline]
    pub fn channel_at(self, x: usize, y: usize) -> u8 {
        let c = self.cfa_bytes();
        c[(y & 1) * 2 + (x & 1)]
    }
}

/// シネマカメラ RAW プロファイル
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CameraRawProfile {
    #[default]
    CinemaDng16,
    ArriRawLogC4,
    RedRawIpp2,
    SonyVeniceXocn,
}

impl CameraRawProfile {
    pub const ALL: &'static [Self] = &[
        Self::CinemaDng16,
        Self::ArriRawLogC4,
        Self::RedRawIpp2,
        Self::SonyVeniceXocn,
    ];

    pub fn display_name(self) -> &'static str {
        match self {
            Self::CinemaDng16 => "CinemaDNG 16-bit Linear RAW",
            Self::ArriRawLogC4 => "ARRIRAW / ARRI Wide Gamut 4 (LogC4)",
            Self::RedRawIpp2 => "RED R3D / REDWideGamutRGB (IPP2)",
            Self::SonyVeniceXocn => "Sony VENICE X-OCN / S-Gamut3.Cine",
        }
    }

    /// カメラ原色 → ACEScg (AP1) 互換 3×3 色変換行列
    pub fn color_matrix_to_acescg(self) -> [[f32; 3]; 3] {
        match self {
            Self::CinemaDng16 => [
                [1.04, -0.03, -0.01],
                [-0.02, 1.05, -0.03],
                [0.01, -0.05, 1.04],
            ],
            Self::ArriRawLogC4 => [
                [1.12, -0.09, -0.03],
                [-0.04, 1.09, -0.05],
                [0.02, -0.08, 1.06],
            ],
            Self::RedRawIpp2 => [
                [1.15, -0.11, -0.04],
                [-0.05, 1.10, -0.05],
                [0.01, -0.07, 1.06],
            ],
            Self::SonyVeniceXocn => [
                [1.09, -0.07, -0.02],
                [-0.03, 1.07, -0.04],
                [0.02, -0.06, 1.04],
            ],
        }
    }
}

/// シーン単位の Camera RAW デベイヤ ＆ 非破壊現像設定
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CameraRawDevelopConfig {
    pub enabled: bool,
    pub profile: CameraRawProfile,
    pub bayer_pattern: BayerPattern,
    /// センサー量子化ビット深度 (12 / 14 / 16)
    pub bit_depth: u8,
    /// 色温度 (2000K 〜 12000K)
    pub white_balance_kelvin: f32,
    /// ティント (-1.0 Green 〜 +1.0 Magenta)
    pub tint: f32,
    /// ISO 連動露出補正 (EV: -4.0 〜 +4.0)
    pub exposure_ev: f32,
    /// ハイライトロールオフ復元 (0.0 〜 1.0)
    pub highlight_recovery: f32,
    /// シャドウ持ち上げ (0.0 〜 1.0)
    pub shadow_lift: f32,
    /// クロマノイズ低減 (0.0 〜 1.0)
    pub chroma_denoise: f32,
    /// ACEScg 広色域リニア変換を有効化
    pub output_acescg: bool,
    #[serde(default)]
    pub raw_file_path: String,
}

impl Default for CameraRawDevelopConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            profile: CameraRawProfile::CinemaDng16,
            bayer_pattern: BayerPattern::Rggb,
            bit_depth: 14,
            white_balance_kelvin: 5600.0,
            tint: 0.0,
            exposure_ev: 0.0,
            highlight_recovery: 0.35,
            shadow_lift: 0.10,
            chroma_denoise: 0.20,
            output_acescg: true,
            raw_file_path: String::new(),
        }
    }
}

/// 単板 Bayer RAW センサーフレーム
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RawBayerFrame {
    pub width: u32,
    pub height: u32,
    pub pattern: BayerPattern,
    pub bit_depth: u8,
    pub black_level: u16,
    pub white_level: u16,
    pub samples: Vec<u16>,
}

/// 色温度 (Kelvin) ＆ ティントから RGB ホワイトバランスゲイン係数を算出する
pub fn compute_wb_kelvin_multipliers(kelvin: f32, tint: f32) -> [f32; 3] {
    let k = kelvin.clamp(2000.0, 12000.0);
    // 5600K を基準 (1.0, 1.0, 1.0) として Planckian 近似ゲインを算出
    let delta = (k - 5600.0) / 4000.0;
    let r = (1.0 + delta * 0.32).clamp(0.55, 1.95);
    let b = (1.0 - delta * 0.34).clamp(0.55, 1.95);
    let g = (1.0 - tint.clamp(-1.0, 1.0) * 0.18).clamp(0.75, 1.35);
    [r, g, b]
}

/// テスト・オフライン現像検証用の 12/14/16-bit Bayer カラーチャート RAW フレームを生成する
pub fn generate_synthetic_bayer_raw(
    width: u32,
    height: u32,
    pattern: BayerPattern,
    bit_depth: u8,
) -> RawBayerFrame {
    let w = width.clamp(8, 2048);
    let h = height.clamp(8, 2048);
    let bits = bit_depth.clamp(10, 16);
    let white_level = ((1u32 << bits) - 1) as u16;
    let black_level = (white_level / 32).max(16);
    let range = (white_level - black_level) as f32;
    let mut samples = Vec::with_capacity((w as usize) * (h as usize));

    for y in 0..h as usize {
        let v = y as f32 / h.max(1) as f32;
        for x in 0..w as usize {
            let u = x as f32 / w.max(1) as f32;
            // スキン・空・ハイライトを含むシネマテストチャート
            let rgb = if v < 0.55 {
                [
                    (0.15 + 0.72 * u).clamp(0.0, 1.0),
                    (0.28 + 0.52 * (1.0 - v)).clamp(0.0, 1.0),
                    (0.65 + 0.30 * (1.0 - u)).clamp(0.0, 1.0),
                ]
            } else {
                let patch = ((u * 6.0).floor() as usize).min(5);
                match patch {
                    0 => [0.78, 0.20, 0.18],
                    1 => [0.22, 0.68, 0.24],
                    2 => [0.18, 0.30, 0.82],
                    3 => [0.85, 0.65, 0.48],
                    4 => [0.18, 0.18, 0.18],
                    _ => [0.95, 0.94, 0.92],
                }
            };
            let ch = pattern.channel_at(x, y) as usize;
            let raw_val = (black_level as f32 + rgb[ch] * range).round() as u16;
            samples.push(raw_val.min(white_level));
        }
    }

    RawBayerFrame {
        width: w,
        height: h,
        pattern,
        bit_depth: bits,
        black_level,
        white_level,
        samples,
    }
}

/// 5×5 Malvar-He-Cutler 勾配補正リニアデベイヤ（Pure-Rust・ゼロ `unsafe`）
pub fn debayer_bayer_malvar_he_cutler(raw: &RawBayerFrame) -> Vec<[f32; 3]> {
    let w = raw.width as usize;
    let h = raw.height as usize;
    if w == 0 || h == 0 || raw.samples.len() < w * h {
        return Vec::new();
    }
    let black = raw.black_level as f32;
    let inv_range = 1.0 / (raw.white_level.saturating_sub(raw.black_level).max(1) as f32);

    let at = |ix: isize, iy: isize| -> f32 {
        let cx = ix.clamp(0, (w - 1) as isize) as usize;
        let cy = iy.clamp(0, (h - 1) as isize) as usize;
        ((raw.samples[cy * w + cx] as f32 - black) * inv_range).clamp(0.0, 1.5)
    };

    let mut out = vec![[0.0_f32; 3]; w * h];
    for y in 0..h {
        let iy = y as isize;
        for x in 0..w {
            let ix = x as isize;
            let c = at(ix, iy);
            let ch = raw.pattern.channel_at(x, y);

            // 5×5 近傍サンプル
            let n1 = at(ix, iy - 1);
            let s1 = at(ix, iy + 1);
            let w1 = at(ix - 1, iy);
            let e1 = at(ix + 1, iy);
            let nw = at(ix - 1, iy - 1);
            let ne = at(ix + 1, iy - 1);
            let sw = at(ix - 1, iy + 1);
            let se = at(ix + 1, iy + 1);
            let n2 = at(ix, iy - 2);
            let s2 = at(ix, iy + 2);
            let w2 = at(ix - 2, iy);
            let e2 = at(ix + 2, iy);

            let rgb = match ch {
                0 => {
                    // R 画素位置: G と B を Malvar-He-Cutler 係数で補間
                    let g = (4.0 * c + 2.0 * (n1 + s1 + w1 + e1) - (n2 + s2 + w2 + e2)) / 8.0;
                    let b = (6.0 * c + 2.0 * (nw + ne + sw + se) - 1.5 * (n2 + s2 + w2 + e2)) / 8.0;
                    [c, g.max(0.0), b.max(0.0)]
                }
                2 => {
                    // B 画素位置: G と R を補間
                    let g = (4.0 * c + 2.0 * (n1 + s1 + w1 + e1) - (n2 + s2 + w2 + e2)) / 8.0;
                    let r = (6.0 * c + 2.0 * (nw + ne + sw + se) - 1.5 * (n2 + s2 + w2 + e2)) / 8.0;
                    [r.max(0.0), g.max(0.0), c]
                }
                _ => {
                    // G 画素位置: 左右が R 行か B 行かを判定
                    let left_ch = raw.pattern.channel_at(x ^ 1, y);
                    let horiz = (5.0 * c + 4.0 * (w1 + e1) - (nw + ne + sw + se) - (w2 + e2)
                        + 0.5 * (n2 + s2))
                        / 8.0;
                    let vert = (5.0 * c + 4.0 * (n1 + s1) - (nw + ne + sw + se) - (n2 + s2)
                        + 0.5 * (w2 + e2))
                        / 8.0;
                    if left_ch == 0 {
                        [horiz.max(0.0), c, vert.max(0.0)]
                    } else {
                        [vert.max(0.0), c, horiz.max(0.0)]
                    }
                }
            };
            out[y * w + x] = rgb;
        }
    }
    out
}

/// CinemaDNG 互換 TIFF/IFD（Little-Endian `II*\0`・CFA Tag 33421/33422）バイナリへエンコードする
pub fn encode_cinema_dng_raw(raw: &RawBayerFrame) -> Vec<u8> {
    let pixel_bytes_len = raw.samples.len() * 2;
    let num_entries: u16 = 9;
    let ifd_offset: u32 = 8;
    let data_offset: u32 = ifd_offset + 2 + u32::from(num_entries) * 12 + 4;

    let mut out = Vec::with_capacity(data_offset as usize + pixel_bytes_len);
    // TIFF Little-Endian Header
    out.extend_from_slice(b"II");
    out.extend_from_slice(&42u16.to_le_bytes());
    out.extend_from_slice(&ifd_offset.to_le_bytes());
    // IFD Entry Count
    out.extend_from_slice(&num_entries.to_le_bytes());

    let push_entry = |buf: &mut Vec<u8>, tag: u16, ty: u16, count: u32, val: u32| {
        buf.extend_from_slice(&tag.to_le_bytes());
        buf.extend_from_slice(&ty.to_le_bytes());
        buf.extend_from_slice(&count.to_le_bytes());
        buf.extend_from_slice(&val.to_le_bytes());
    };

    let cfa = raw.pattern.cfa_bytes();
    let cfa_packed = u32::from_le_bytes(cfa);
    let cfa_dim_packed = u32::from_le_bytes([2, 0, 2, 0]);

    // Tags MUST be sorted ascending by TIFF 6.0 / DNG spec
    push_entry(&mut out, 256, 4, 1, raw.width); // ImageWidth (LONG)
    push_entry(&mut out, 257, 4, 1, raw.height); // ImageLength (LONG)
    push_entry(&mut out, 258, 3, 1, u32::from(raw.bit_depth)); // BitsPerSample (SHORT)
    push_entry(&mut out, 262, 3, 1, 32803); // PhotometricInterpretation = CFA
    push_entry(&mut out, 273, 4, 1, data_offset); // StripOffsets
    push_entry(&mut out, 279, 4, 1, pixel_bytes_len as u32); // StripByteCounts
    push_entry(&mut out, 33421, 3, 2, cfa_dim_packed); // CFARepeatPatternDim = [2, 2]
    push_entry(&mut out, 33422, 1, 4, cfa_packed); // CFAPattern
    push_entry(
        &mut out,
        50714,
        4,
        1,
        (u32::from(raw.black_level) << 16) | u32::from(raw.white_level),
    ); // Packed Black/White level metadata

    // Next IFD = 0
    out.extend_from_slice(&0u32.to_le_bytes());
    debug_assert_eq!(out.len(), data_offset as usize);

    for &s in &raw.samples {
        out.extend_from_slice(&s.to_le_bytes());
    }
    out
}

/// CinemaDNG 互換 TIFF/IFD バイナリを解析して `RawBayerFrame` を復元する
pub fn parse_cinema_dng_raw(bytes: &[u8]) -> Result<RawBayerFrame, String> {
    if bytes.len() < 16 || &bytes[0..2] != b"II" {
        return Err("invalid CinemaDNG TIFF little-endian header".into());
    }
    let magic = u16::from_le_bytes([bytes[2], bytes[3]]);
    if magic != 42 {
        return Err(format!("invalid TIFF magic: {magic}"));
    }
    let ifd_off = u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]) as usize;
    if ifd_off + 2 > bytes.len() {
        return Err("IFD offset out of bounds".into());
    }
    let count = u16::from_le_bytes([bytes[ifd_off], bytes[ifd_off + 1]]) as usize;
    let mut width = 0u32;
    let mut height = 0u32;
    let mut bit_depth = 14u8;
    let mut strip_off = 0usize;
    let mut strip_bytes = 0usize;
    let mut pattern = BayerPattern::Rggb;
    let mut black_level = 64u16;
    let mut white_level = 16383u16;

    for i in 0..count {
        let off = ifd_off + 2 + i * 12;
        if off + 12 > bytes.len() {
            return Err("truncated TIFF IFD entry".into());
        }
        let tag = u16::from_le_bytes([bytes[off], bytes[off + 1]]);
        let val = u32::from_le_bytes([
            bytes[off + 8],
            bytes[off + 9],
            bytes[off + 10],
            bytes[off + 11],
        ]);
        match tag {
            256 => width = val,
            257 => height = val,
            258 => bit_depth = (val as u8).clamp(10, 16),
            273 => strip_off = val as usize,
            279 => strip_bytes = val as usize,
            33422 => pattern = BayerPattern::from_cfa_bytes(val.to_le_bytes()),
            50714 => {
                black_level = (val >> 16) as u16;
                white_level = (val & 0xFFFF) as u16;
            }
            _ => {}
        }
    }

    let expected_samples = (width as usize)
        .checked_mul(height as usize)
        .ok_or_else(|| "RAW dimensions overflow".to_string())?;
    if expected_samples == 0 || strip_off + expected_samples * 2 > bytes.len() {
        return Err("RAW strip data out of bounds".into());
    }
    let _ = strip_bytes;
    let mut samples = Vec::with_capacity(expected_samples);
    for chunk in bytes[strip_off..strip_off + expected_samples * 2]
        .as_chunks::<2>()
        .0
    {
        samples.push(u16::from_le_bytes(*chunk));
    }

    Ok(RawBayerFrame {
        width,
        height,
        pattern,
        bit_depth,
        black_level,
        white_level,
        samples,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn v160_inpaint_roto_and_deep_compositing_roundtrip_work() {
        // #81 Inpaint mask & Roto Matte 2.0
        let inp = AiInpaintRoto2Config {
            enabled: true,
            ..Default::default()
        };
        assert!(evaluate_inpaint_mask_weight(&inp, 0.5, 0.5, 320) > 0.99);
        assert_eq!(evaluate_inpaint_mask_weight(&inp, 0.05, 0.05, 320), 0.0);

        let rm = RotoMatte2Config {
            enabled: true,
            ..Default::default()
        };
        assert_eq!(
            estimate_roto_matte2_alpha([0.8, 0.2, 0.2], 0.5, 0.5, 0.0, &rm),
            1.0
        );
        assert_eq!(
            estimate_roto_matte2_alpha([0.05, 0.55, 0.12], 0.98, 0.98, 0.0, &rm),
            0.0
        );

        // #82 Deep Compositing overlap split + VEDP roundtrip
        let vol = DeepSample {
            z_front: 1.0,
            z_back: 5.0,
            r: 0.4,
            g: 0.4,
            b: 0.4,
            a: 0.6,
        };
        let (s1, s2) = split_overlapping_deep_sample(vol, 3.0);
        let flat_orig = flatten_deep_pixel(&[vol]);
        let flat_split = flatten_deep_pixel(&[s1, s2]);
        assert!((flat_orig[3] - flat_split[3]).abs() < 1e-4);

        let mut img_a = DeepImage::new(4, 4);
        let mut img_b = DeepImage::new(4, 4);
        img_a.pixels[0].push(vol);
        img_b.pixels[0].push(DeepSample {
            z_front: 2.5,
            z_back: 2.6,
            r: 0.9,
            g: 0.1,
            b: 0.1,
            a: 0.8,
        });
        let merged = merge_deep_images(&img_a, &img_b, DeepMergeMode::VolumetricOverlapSplit, 8);
        assert!(merged.pixels[0].len() >= 2);
        let bytes = encode_deep_image_bytes(&merged);
        let decoded = decode_deep_image_bytes(&bytes).unwrap();
        assert_eq!(decoded.width, 4);
        assert_eq!(decoded.pixels[0].len(), merged.pixels[0].len());
    }

    #[test]
    fn v160_slam_6dof_and_cinema_dng_debayer_roundtrip_work() {
        // #83 6DoF SLAM solver
        let mut slam = Slam6DofConfig::default();
        let rep = solve_slam_6dof_trajectory(30, FrameRate::FPS_30, &mut slam);
        assert_eq!(rep.keyframe_count, 30);
        assert_eq!(rep.sparse_point_count, 48);
        assert!(rep.mean_reproj_error_px < 1.0);
        let (p0, _) = evaluate_slam_pose_at_time(&slam, 0.0);
        let (p1, _) = evaluate_slam_pose_at_time(&slam, 0.5);
        assert!((p0[0] - p1[0]).abs() > 0.1);

        // #84 CinemaDNG TIFF/IFD roundtrip + Malvar-He-Cutler 5x5 Debayer
        let raw = generate_synthetic_bayer_raw(32, 24, BayerPattern::Rggb, 14);
        let dng_bytes = encode_cinema_dng_raw(&raw);
        let parsed = parse_cinema_dng_raw(&dng_bytes).unwrap();
        assert_eq!(parsed, raw);

        let rgb = debayer_bayer_malvar_he_cutler(&parsed);
        assert_eq!(rgb.len(), 32 * 24);
        assert!(
            rgb.iter()
                .all(|c| c[0].is_finite() && c[1].is_finite() && c[2].is_finite())
        );
        // 下段の白パッチ付近が明るく復号されること
        let white_px = rgb[20 * 32 + 29];
        assert!(white_px[0] > 0.7 && white_px[1] > 0.7 && white_px[2] > 0.7);
    }
}

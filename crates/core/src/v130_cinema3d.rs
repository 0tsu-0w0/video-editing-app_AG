//! v13.0 Next-Gen 3D Cinema, Volumetric VFX & Procedural Simulation (#69〜#72)
//!
//! Pure Rust・ゼロ `unsafe`・新規外部クレート追加ゼロ・完全オフライン完結:
//! - #69: スケルタル 3D キャラクターアニメーション ＆ glTF 2.0 / VRM スキニング再生（4-Bone LBS ＋ モーフターゲット表情制御・BVH/VMC リターゲット・GLB 書出）
//! - #70: 3D ボリューメトリック VFX（レイマーチング霧/雲/レーザー）＆ ノードベース・ビジュアル WGSL シェーダーグラフ AST → WGSL コード生成器
//! - #71: Voronoi 破砕（Sutherland-Hodgman 半平面クリップ凸多角形分割＋決定論剛体飛散）＆ #58 Navier-Stokes 流体-剛体・クロス連成物理
//! - #72: OpenEXR 2.0 互換 16-bit Half-Float Multi-Channel（Beauty RGBA + Z-Depth + Normal XYZ / 無圧縮＆RLE）入出力 ＆ 深度/法線マップ駆動 3D ポストリライティング

use crate::animation::{Interpolation, Keyframe};
use crate::command::EditCommand;
use crate::encoding::base64_decode;
use crate::fluid_cloth::{ClothSimConfig, FluidSimConfig, simulate_fluid_2d_at_time};
use crate::mocap_retarget::{BvhChannel, BvhClip};
use crate::project::{ItemId, RgbaColor};
use crate::scene3d::{Mesh3DData, Vertex3D};
use crate::time::{FrameRate, RationalTime};
use crate::vtuber_rig::VmcTrackFrame;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::f32::consts::TAU;
use std::path::Path;

/// Pure-Rust IEEE-754 binary16 (half-float) エンコーダ（ゼロ `unsafe`・外部依存ゼロ）
#[inline]
fn f32_to_f16_le(val: f32) -> [u8; 2] {
    let bits = val.to_bits();
    let sign = ((bits >> 16) & 0x8000) as u16;
    let exp = ((bits >> 23) & 0xFF) as i32 - 127;
    let mant = bits & 0x007F_FFFF;
    let h: u16 = if exp == 128 {
        if mant == 0 {
            sign | 0x7C00
        } else {
            sign | 0x7E00
        }
    } else if exp > 15 {
        sign | 0x7BFF
    } else if exp >= -14 {
        let e16 = ((exp + 15) as u16) << 10;
        let m16 = ((mant + 0x0000_1000) >> 13) as u16;
        sign | (e16 + m16)
    } else if exp >= -24 {
        let shift = (-14 - exp) as u32;
        let m = (mant | 0x0080_0000) >> (shift + 13);
        sign | (m as u16)
    } else {
        sign
    };
    h.to_le_bytes()
}

/// Pure-Rust IEEE-754 binary16 (half-float) デコーダ（ゼロ `unsafe`・外部依存ゼロ）
#[inline]
fn f16_le_to_f32(bytes: [u8; 2]) -> f32 {
    let h = u16::from_le_bytes(bytes) as u32;
    let sign = (h & 0x8000) << 16;
    let exp = (h >> 10) & 0x1F;
    let mant = h & 0x03FF;
    let bits = if exp == 0 {
        if mant == 0 {
            sign
        } else {
            let mut m = mant;
            let mut e = 127 - 14;
            while (m & 0x0400) == 0 {
                m <<= 1;
                e -= 1;
            }
            m &= 0x03FF;
            sign | (e << 23) | (m << 13)
        }
    } else if exp == 31 {
        sign | 0x7F80_0000 | (mant << 13)
    } else {
        sign | ((exp + 112) << 23) | (mant << 13)
    };
    f32::from_bits(bits)
}

// ============================================================================
// #69: スケルタル 3D キャラクターアニメーション ＆ glTF / VRM スキニング再生
// ============================================================================

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SkinnedCharPreset {
    #[default]
    HumanoidHero,
    StylizedVtuberVrm,
    MechaDroid,
    GltfVrmFile,
}

impl SkinnedCharPreset {
    pub const ALL: &'static [Self] = &[
        Self::HumanoidHero,
        Self::StylizedVtuberVrm,
        Self::MechaDroid,
        Self::GltfVrmFile,
    ];

    pub fn display_name(self) -> &'static str {
        match self {
            Self::HumanoidHero => "🧍 ヒューマノイド 3D ヒーロー (12 ボーン)",
            Self::StylizedVtuberVrm => "🦊 VRM スタイル 3D アバター (表情モーフ付)",
            Self::MechaDroid => "🤖 メカドロイド 3D リグ",
            Self::GltfVrmFile => "📦 外部 glTF 2.0 / .glb / .vrm ファイル",
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SkinnedCharPosePreset {
    #[default]
    IdleBreathe,
    WaveGreeting,
    WalkCycle,
    HeroAction,
    CustomPose,
}

impl SkinnedCharPosePreset {
    pub const ALL: &'static [Self] = &[
        Self::IdleBreathe,
        Self::WaveGreeting,
        Self::WalkCycle,
        Self::HeroAction,
        Self::CustomPose,
    ];

    pub fn display_name(self) -> &'static str {
        match self {
            Self::IdleBreathe => "呼吸アイドル (Idle)",
            Self::WaveGreeting => "手を振る挨拶 (Wave)",
            Self::WalkCycle => "歩行サイクル (Walk)",
            Self::HeroAction => "ヒーローアクション (Action)",
            Self::CustomPose => "手動ボーンポーズ (Custom)",
        }
    }
}

/// 3D スケルトンボーン定義（glTF 2.0 `skins` / VRM Humanoid 互換）
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SkinnedBone3D {
    pub name: String,
    pub parent: Option<usize>,
    /// 親ボーン空間でのバインドポーズ平行移動
    pub rest_translation: [f32; 3],
    /// 4x4 列優先 Inverse Bind Matrix（glTF 仕様準拠）
    pub inverse_bind_matrix: [[f32; 4]; 4],
}

/// 頂点モーフターゲット（VRM BlendShape / glTF `targets` 互換）
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MorphTarget3D {
    pub name: String,
    pub position_deltas: Vec<[f32; 3]>,
    pub normal_deltas: Vec<[f32; 3]>,
}

/// 4-Bone Linear Blend Skinning (LBS) 用 3D 頂点
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SkinnedVertex3D {
    pub pos: [f32; 3],
    pub normal: [f32; 3],
    pub uv: [f32; 2],
    pub joints: [u16; 4],
    pub weights: [f32; 4],
}

/// スキニング済み 3D キャラクターメッシュ（ボーン階層＋モーフターゲット）
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SkinnedMesh3DData {
    pub name: String,
    pub vertices: Vec<SkinnedVertex3D>,
    pub indices: Vec<u32>,
    pub bones: Vec<SkinnedBone3D>,
    pub morph_targets: Vec<MorphTarget3D>,
}

/// タイムライン上の 3D スキニングキャラクター設定（`ItemKind::SkinnedCharacter3D`）
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SkinnedCharacter3DConfig {
    #[serde(default)]
    pub preset: SkinnedCharPreset,
    #[serde(default)]
    pub gltf_or_vrm_path: Option<String>,
    #[serde(default)]
    pub pose_preset: SkinnedCharPosePreset,
    /// ボーン名ごとの追加オイラー回転角 `[rx, ry, rz]`（度）
    #[serde(default)]
    pub bone_rotations_deg: BTreeMap<String, [f32; 3]>,
    /// VRM BlendShape / glTF モーフターゲット重み (`0.0..=1.0`)
    #[serde(default)]
    pub morph_weights: BTreeMap<String, f32>,
    #[serde(default = "default_one")]
    pub motion_speed: f32,
    #[serde(default = "default_char_rot_x")]
    pub rot_x_deg: f32,
    #[serde(default = "default_char_rot_y")]
    pub rot_y_deg: f32,
    #[serde(default)]
    pub auto_spin_deg_per_sec: f32,
    #[serde(default = "default_char_base_color")]
    pub base_color: RgbaColor,
    #[serde(default = "default_char_accent_color")]
    pub accent_color: RgbaColor,
    #[serde(default = "default_char_metallic")]
    pub metallic: f32,
    #[serde(default = "default_char_roughness")]
    pub roughness: f32,
    #[serde(default)]
    pub wireframe: bool,
    #[serde(default = "default_char_size")]
    pub width: f32,
    #[serde(default = "default_char_size")]
    pub height: f32,
}

fn default_one() -> f32 {
    1.0
}
fn default_char_rot_x() -> f32 {
    -6.0
}
fn default_char_rot_y() -> f32 {
    16.0
}
fn default_char_base_color() -> RgbaColor {
    RgbaColor {
        r: 0.36,
        g: 0.68,
        b: 0.96,
        a: 1.0,
    }
}
fn default_char_accent_color() -> RgbaColor {
    RgbaColor {
        r: 0.96,
        g: 0.56,
        b: 0.32,
        a: 1.0,
    }
}
fn default_char_metallic() -> f32 {
    0.25
}
fn default_char_roughness() -> f32 {
    0.35
}
fn default_char_size() -> f32 {
    440.0
}

impl Default for SkinnedCharacter3DConfig {
    fn default() -> Self {
        let mut morph_weights = BTreeMap::new();
        morph_weights.insert("Joy".into(), 0.25);
        morph_weights.insert("Blink".into(), 0.0);
        morph_weights.insert("A".into(), 0.0);
        morph_weights.insert("I".into(), 0.0);
        morph_weights.insert("Angry".into(), 0.0);
        morph_weights.insert("Surprise".into(), 0.0);
        Self {
            preset: SkinnedCharPreset::HumanoidHero,
            gltf_or_vrm_path: None,
            pose_preset: SkinnedCharPosePreset::IdleBreathe,
            bone_rotations_deg: BTreeMap::new(),
            morph_weights,
            motion_speed: 1.0,
            rot_x_deg: default_char_rot_x(),
            rot_y_deg: default_char_rot_y(),
            auto_spin_deg_per_sec: 12.0,
            base_color: default_char_base_color(),
            accent_color: default_char_accent_color(),
            metallic: default_char_metallic(),
            roughness: default_char_roughness(),
            wireframe: false,
            width: default_char_size(),
            height: default_char_size(),
        }
    }
}

/// 標準 12 ボーン名リスト（glTF / VRM / BVH リターゲット共通）
pub const STANDARD_SKINNED_BONE_NAMES: &[&str] = &[
    "Hips",
    "Spine",
    "Chest",
    "Head",
    "LeftUpperArm",
    "LeftForearm",
    "RightUpperArm",
    "RightForearm",
    "LeftThigh",
    "LeftShin",
    "RightThigh",
    "RightShin",
];

fn mat4_identity() -> [[f32; 4]; 4] {
    [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ]
}

fn mat4_translation(t: [f32; 3]) -> [[f32; 4]; 4] {
    [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [t[0], t[1], t[2], 1.0],
    ]
}

fn mat4_from_euler_translation(rot_deg: [f32; 3], t: [f32; 3]) -> [[f32; 4]; 4] {
    let (sx, cx) = rot_deg[0].to_radians().sin_cos();
    let (sy, cy) = rot_deg[1].to_radians().sin_cos();
    let (sz, cz) = rot_deg[2].to_radians().sin_cos();

    // R = Rz * Ry * Rx (列優先 m[col][row])
    let r00 = cz * cy;
    let r10 = sz * cy;
    let r20 = -sy;

    let r01 = cz * sy * sx - sz * cx;
    let r11 = sz * sy * sx + cz * cx;
    let r21 = cy * sx;

    let r02 = cz * sy * cx + sz * sx;
    let r12 = sz * sy * cx - cz * sx;
    let r22 = cy * cx;

    [
        [r00, r10, r20, 0.0],
        [r01, r11, r21, 0.0],
        [r02, r12, r22, 0.0],
        [t[0], t[1], t[2], 1.0],
    ]
}

fn mat4_mul(a: &[[f32; 4]; 4], b: &[[f32; 4]; 4]) -> [[f32; 4]; 4] {
    let mut out = [[0.0f32; 4]; 4];
    for c in 0..4 {
        for r in 0..4 {
            out[c][r] =
                a[0][r] * b[c][0] + a[1][r] * b[c][1] + a[2][r] * b[c][2] + a[3][r] * b[c][3];
        }
    }
    out
}

fn mat4_transform_point(m: &[[f32; 4]; 4], p: [f32; 3]) -> [f32; 3] {
    [
        m[0][0] * p[0] + m[1][0] * p[1] + m[2][0] * p[2] + m[3][0],
        m[0][1] * p[0] + m[1][1] * p[1] + m[2][1] * p[2] + m[3][1],
        m[0][2] * p[0] + m[1][2] * p[1] + m[2][2] * p[2] + m[3][2],
    ]
}

fn mat4_transform_dir(m: &[[f32; 4]; 4], d: [f32; 3]) -> [f32; 3] {
    [
        m[0][0] * d[0] + m[1][0] * d[1] + m[2][0] * d[2],
        m[0][1] * d[0] + m[1][1] * d[1] + m[2][1] * d[2],
        m[0][2] * d[0] + m[1][2] * d[1] + m[2][2] * d[2],
    ]
}

fn push_skinned_box(
    vertices: &mut Vec<SkinnedVertex3D>,
    indices: &mut Vec<u32>,
    min: [f32; 3],
    max: [f32; 3],
    primary_joint: u16,
    secondary_joint: u16,
    blend_along_y: bool,
) {
    let [x0, y0, z0] = min;
    let [x1, y1, z1] = max;
    let faces: [([f32; 3], [[f32; 3]; 4]); 6] = [
        (
            [0.0, 0.0, 1.0],
            [[x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]],
        ),
        (
            [0.0, 0.0, -1.0],
            [[x1, y0, z0], [x0, y0, z0], [x0, y1, z0], [x1, y1, z0]],
        ),
        (
            [1.0, 0.0, 0.0],
            [[x1, y0, z1], [x1, y0, z0], [x1, y1, z0], [x1, y1, z1]],
        ),
        (
            [-1.0, 0.0, 0.0],
            [[x0, y0, z0], [x0, y0, z1], [x0, y1, z1], [x0, y1, z0]],
        ),
        (
            [0.0, 1.0, 0.0],
            [[x0, y1, z1], [x1, y1, z1], [x1, y1, z0], [x0, y1, z0]],
        ),
        (
            [0.0, -1.0, 0.0],
            [[x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1]],
        ),
    ];
    let uvs = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
    let y_span = (y1 - y0).abs().max(1e-5);
    for (normal, quad) in faces {
        let base = vertices.len() as u32;
        for (pos, uv) in quad.into_iter().zip(uvs) {
            let (w0, w1) = if blend_along_y && primary_joint != secondary_joint {
                let t = ((pos[1] - y0) / y_span).clamp(0.0, 1.0);
                (1.0 - t * 0.35, t * 0.35)
            } else {
                (1.0, 0.0)
            };
            vertices.push(SkinnedVertex3D {
                pos,
                normal,
                uv,
                joints: [primary_joint, secondary_joint, 0, 0],
                weights: [w0, w1, 0.0, 0.0],
            });
        }
        indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }
}

/// 標準 12 ボーン＋6 種 VRM 互換表情モーフターゲットを持つスキニング済み 3D キャラクターを生成する
pub fn build_humanoid_skinned_mesh(preset: SkinnedCharPreset) -> SkinnedMesh3DData {
    let head_scale = match preset {
        SkinnedCharPreset::StylizedVtuberVrm => 1.32,
        SkinnedCharPreset::MechaDroid => 0.92,
        _ => 1.0,
    };
    let shoulder_w = match preset {
        SkinnedCharPreset::MechaDroid => 0.36,
        SkinnedCharPreset::StylizedVtuberVrm => 0.23,
        _ => 0.28,
    };

    // 12 ボーン階層 (rest_translation は親ボーン空間)
    let bone_specs: &[(&str, Option<usize>, [f32; 3])] = &[
        ("Hips", None, [0.0, -0.05, 0.0]),
        ("Spine", Some(0), [0.0, 0.16, 0.0]),
        ("Chest", Some(1), [0.0, 0.20, 0.0]),
        ("Head", Some(2), [0.0, 0.22, 0.0]),
        ("LeftUpperArm", Some(2), [-shoulder_w, 0.12, 0.0]),
        ("LeftForearm", Some(4), [-0.24, -0.08, 0.0]),
        ("RightUpperArm", Some(2), [shoulder_w, 0.12, 0.0]),
        ("RightForearm", Some(6), [0.24, -0.08, 0.0]),
        ("LeftThigh", Some(0), [-0.11, -0.06, 0.0]),
        ("LeftShin", Some(8), [0.0, -0.34, 0.0]),
        ("RightThigh", Some(0), [0.11, -0.06, 0.0]),
        ("RightShin", Some(10), [0.0, -0.34, 0.0]),
    ];

    let mut world_rest = vec![[0.0f32; 3]; bone_specs.len()];
    let mut bones = Vec::with_capacity(bone_specs.len());
    for (idx, &(name, parent, local_t)) in bone_specs.iter().enumerate() {
        let wp = if let Some(p) = parent {
            [
                world_rest[p][0] + local_t[0],
                world_rest[p][1] + local_t[1],
                world_rest[p][2] + local_t[2],
            ]
        } else {
            local_t
        };
        world_rest[idx] = wp;
        bones.push(SkinnedBone3D {
            name: name.into(),
            parent,
            rest_translation: local_t,
            inverse_bind_matrix: mat4_translation([-wp[0], -wp[1], -wp[2]]),
        });
    }

    let mut vertices = Vec::new();
    let mut indices = Vec::new();

    // 胴体（Hips / Spine / Chest）
    push_skinned_box(
        &mut vertices,
        &mut indices,
        [-0.17, -0.13, -0.10],
        [0.17, 0.09, 0.10],
        0,
        1,
        true,
    );
    push_skinned_box(
        &mut vertices,
        &mut indices,
        [-0.16, 0.09, -0.10],
        [0.16, 0.29, 0.10],
        1,
        2,
        true,
    );
    push_skinned_box(
        &mut vertices,
        &mut indices,
        [-shoulder_w * 0.78, 0.29, -0.11],
        [shoulder_w * 0.78, 0.49, 0.11],
        2,
        3,
        true,
    );

    // 頭部（Head — モーフターゲット対象）
    let head_start = vertices.len();
    let hs = 0.15 * head_scale;
    push_skinned_box(
        &mut vertices,
        &mut indices,
        [-hs, 0.51, -hs * 0.92],
        [hs, 0.51 + hs * 2.0, hs * 0.92],
        3,
        3,
        false,
    );
    // 目・口プレート（前面 +Z 側に表情モーフが視覚的に現れるジオメトリ）
    let mouth_start = vertices.len();
    push_skinned_box(
        &mut vertices,
        &mut indices,
        [-hs * 0.42, 0.51 + hs * 0.30, hs * 0.90],
        [hs * 0.42, 0.51 + hs * 0.55, hs * 1.04],
        3,
        3,
        false,
    );
    let eye_start = vertices.len();
    push_skinned_box(
        &mut vertices,
        &mut indices,
        [-hs * 0.62, 0.51 + hs * 1.05, hs * 0.90],
        [-hs * 0.18, 0.51 + hs * 1.38, hs * 1.04],
        3,
        3,
        false,
    );
    push_skinned_box(
        &mut vertices,
        &mut indices,
        [hs * 0.18, 0.51 + hs * 1.05, hs * 0.90],
        [hs * 0.62, 0.51 + hs * 1.38, hs * 1.04],
        3,
        3,
        false,
    );
    let head_end = vertices.len();

    // 左腕 / 右腕
    push_skinned_box(
        &mut vertices,
        &mut indices,
        [-shoulder_w - 0.25, 0.34, -0.06],
        [-shoulder_w + 0.02, 0.47, 0.06],
        4,
        5,
        false,
    );
    push_skinned_box(
        &mut vertices,
        &mut indices,
        [-shoulder_w - 0.50, 0.24, -0.055],
        [-shoulder_w - 0.23, 0.36, 0.055],
        5,
        5,
        false,
    );
    push_skinned_box(
        &mut vertices,
        &mut indices,
        [shoulder_w - 0.02, 0.34, -0.06],
        [shoulder_w + 0.25, 0.47, 0.06],
        6,
        7,
        false,
    );
    push_skinned_box(
        &mut vertices,
        &mut indices,
        [shoulder_w + 0.23, 0.24, -0.055],
        [shoulder_w + 0.50, 0.36, 0.055],
        7,
        7,
        false,
    );

    // 左脚 / 右脚
    push_skinned_box(
        &mut vertices,
        &mut indices,
        [-0.17, -0.45, -0.075],
        [-0.04, -0.11, 0.075],
        8,
        9,
        true,
    );
    push_skinned_box(
        &mut vertices,
        &mut indices,
        [-0.16, -0.82, -0.07],
        [-0.05, -0.44, 0.07],
        9,
        9,
        false,
    );
    push_skinned_box(
        &mut vertices,
        &mut indices,
        [0.04, -0.45, -0.075],
        [0.17, -0.11, 0.075],
        10,
        11,
        true,
    );
    push_skinned_box(
        &mut vertices,
        &mut indices,
        [0.05, -0.82, -0.07],
        [0.16, -0.44, 0.07],
        11,
        11,
        false,
    );

    // 6 種 VRM BlendShape 互換モーフターゲット生成
    let n_verts = vertices.len();
    let make_morph =
        |name: &str, f: &dyn Fn(usize, &SkinnedVertex3D) -> [f32; 3]| -> MorphTarget3D {
            let mut pos_deltas = vec![[0.0f32; 3]; n_verts];
            let normal_deltas = vec![[0.0f32; 3]; n_verts];
            for (i, v) in vertices.iter().enumerate() {
                pos_deltas[i] = f(i, v);
            }
            MorphTarget3D {
                name: name.into(),
                position_deltas: pos_deltas,
                normal_deltas,
            }
        };

    let morph_targets = vec![
        make_morph("Joy", &|i, v| {
            if i >= mouth_start && i < eye_start {
                let lift = v.pos[0].abs() * 0.25;
                [v.pos[0] * 0.22, lift, 0.015]
            } else if i >= eye_start && i < head_end {
                [0.0, 0.018, 0.0]
            } else {
                [0.0, 0.0, 0.0]
            }
        }),
        make_morph("Blink", &|i, v| {
            if i >= eye_start && i < head_end {
                let mid_y = 0.51 + hs * 1.215;
                [0.0, (mid_y - v.pos[1]) * 0.85, 0.0]
            } else {
                [0.0, 0.0, 0.0]
            }
        }),
        make_morph("A", &|i, v| {
            if i >= mouth_start && i < eye_start {
                let mid_y = 0.51 + hs * 0.425;
                let dy = if v.pos[1] < mid_y { -0.048 } else { 0.018 };
                [0.0, dy, 0.025]
            } else {
                [0.0, 0.0, 0.0]
            }
        }),
        make_morph("I", &|i, v| {
            if i >= mouth_start && i < eye_start {
                [v.pos[0] * 0.42, 0.0, 0.01]
            } else {
                [0.0, 0.0, 0.0]
            }
        }),
        make_morph("Angry", &|i, v| {
            if i >= eye_start && i < head_end {
                let inner = if v.pos[0].abs() < hs * 0.4 {
                    -0.032
                } else {
                    0.015
                };
                [0.0, inner, 0.01]
            } else if i >= head_start && i < mouth_start {
                [0.0, 0.0, 0.008]
            } else {
                [0.0, 0.0, 0.0]
            }
        }),
        make_morph("Surprise", &|i, v| {
            if i >= eye_start && i < head_end {
                [0.0, 0.032, 0.012]
            } else if i >= mouth_start && i < eye_start {
                [v.pos[0] * -0.25, -0.035, 0.02]
            } else {
                [0.0, 0.0, 0.0]
            }
        }),
    ];

    SkinnedMesh3DData {
        name: preset.display_name().into(),
        vertices,
        indices,
        bones,
        morph_targets,
    }
}

/// 4-Bone Linear Blend Skinning (LBS) ＆ モーフターゲット適用後の変形済み `Mesh3DData` を生成する
pub fn evaluate_skinned_mesh_lbs(
    mesh: &SkinnedMesh3DData,
    cfg: &SkinnedCharacter3DConfig,
    time_sec: f32,
) -> Mesh3DData {
    let t = time_sec * cfg.motion_speed.clamp(0.1, 4.0);
    let bone_count = mesh.bones.len();

    // 1. プリセット＋ユーザーカスタムボーン回転から階層 FK ワールド行列を計算
    let mut world_mats = vec![mat4_identity(); bone_count];
    for (idx, bone) in mesh.bones.iter().enumerate() {
        let mut rot = procedural_pose_bone_euler(&bone.name, cfg.pose_preset, t);
        if let Some(&custom) = cfg.bone_rotations_deg.get(&bone.name) {
            rot[0] += custom[0];
            rot[1] += custom[1];
            rot[2] += custom[2];
        }
        let local_m = mat4_from_euler_translation(rot, bone.rest_translation);
        world_mats[idx] = if let Some(p) = bone.parent
            && p < idx
        {
            mat4_mul(&world_mats[p], &local_m)
        } else {
            local_m
        };
    }

    // 2. Skin Matrix = World[j] * InverseBindMatrix[j]
    let skin_mats: Vec<[[f32; 4]; 4]> = world_mats
        .iter()
        .zip(mesh.bones.iter())
        .map(|(w, b)| mat4_mul(w, &b.inverse_bind_matrix))
        .collect();

    // 3. モーフターゲット加算 → 4-Bone LBS 頂点＆法線変形
    let mut out_vertices = Vec::with_capacity(mesh.vertices.len());
    for (vi, v) in mesh.vertices.iter().enumerate() {
        let mut p = v.pos;
        let mut n = v.normal;

        for mt in &mesh.morph_targets {
            let w = cfg
                .morph_weights
                .get(&mt.name)
                .copied()
                .unwrap_or(0.0)
                .clamp(0.0, 1.0);
            if w > 1e-4 {
                if let Some(&dp) = mt.position_deltas.get(vi) {
                    p[0] += dp[0] * w;
                    p[1] += dp[1] * w;
                    p[2] += dp[2] * w;
                }
                if let Some(&dn) = mt.normal_deltas.get(vi) {
                    n[0] += dn[0] * w;
                    n[1] += dn[1] * w;
                    n[2] += dn[2] * w;
                }
            }
        }

        let (skinned_p, skinned_n) = if skin_mats.is_empty() {
            (p, n)
        } else {
            let mut sp = [0.0f32; 3];
            let mut sn = [0.0f32; 3];
            let mut w_sum = 0.0f32;
            for k in 0..4 {
                let w = v.weights[k].max(0.0);
                if w <= 1e-6 {
                    continue;
                }
                let j = (v.joints[k] as usize).min(skin_mats.len() - 1);
                let tp = mat4_transform_point(&skin_mats[j], p);
                let tn = mat4_transform_dir(&skin_mats[j], n);
                sp[0] += tp[0] * w;
                sp[1] += tp[1] * w;
                sp[2] += tp[2] * w;
                sn[0] += tn[0] * w;
                sn[1] += tn[1] * w;
                sn[2] += tn[2] * w;
                w_sum += w;
            }
            if w_sum > 1e-5 {
                let inv = 1.0 / w_sum;
                let nl = (sn[0] * sn[0] + sn[1] * sn[1] + sn[2] * sn[2]).sqrt();
                let nn = if nl > 1e-6 {
                    [sn[0] / nl, sn[1] / nl, sn[2] / nl]
                } else {
                    n
                };
                ([sp[0] * inv, sp[1] * inv, sp[2] * inv], nn)
            } else {
                (p, n)
            }
        };

        out_vertices.push(Vertex3D {
            pos: skinned_p,
            normal: skinned_n,
            uv: v.uv,
        });
    }

    Mesh3DData {
        name: mesh.name.clone(),
        vertices: out_vertices,
        indices: mesh.indices.clone(),
    }
}

fn procedural_pose_bone_euler(bone_name: &str, preset: SkinnedCharPosePreset, t: f32) -> [f32; 3] {
    match preset {
        SkinnedCharPosePreset::CustomPose => [0.0, 0.0, 0.0],
        SkinnedCharPosePreset::IdleBreathe => match bone_name {
            "Spine" => [(t * 2.2).sin() * 2.5, 0.0, 0.0],
            "Chest" => [(t * 2.2).sin() * 3.5, (t * 1.1).sin() * 4.0, 0.0],
            "Head" => [(t * 1.5).sin() * 4.0, (t * 0.9).cos() * 7.0, 0.0],
            "LeftUpperArm" => [0.0, 0.0, 22.0 + (t * 2.2).sin() * 4.0],
            "RightUpperArm" => [0.0, 0.0, -22.0 - (t * 2.2).sin() * 4.0],
            _ => [0.0, 0.0, 0.0],
        },
        SkinnedCharPosePreset::WaveGreeting => match bone_name {
            "Chest" => [0.0, -6.0, (t * 2.0).sin() * 3.0],
            "Head" => [-4.0, 8.0, (t * 2.4).sin() * 6.0],
            "RightUpperArm" => [0.0, 0.0, 62.0 + (t * 5.0).sin() * 14.0],
            "RightForearm" => [0.0, 0.0, 38.0 + (t * 7.5).sin() * 26.0],
            "LeftUpperArm" => [0.0, 0.0, 26.0],
            _ => [0.0, 0.0, 0.0],
        },
        SkinnedCharPosePreset::WalkCycle => {
            let phase = t * 5.0;
            let swing = phase.sin();
            match bone_name {
                "Hips" => [0.0, swing * 8.0, swing * 3.0],
                "Chest" => [4.0, -swing * 10.0, 0.0],
                "Head" => [-3.0, swing * 4.0, 0.0],
                "LeftThigh" => [swing * 34.0, 0.0, 0.0],
                "LeftShin" => [(-swing.min(0.0)) * 42.0, 0.0, 0.0],
                "RightThigh" => [-swing * 34.0, 0.0, 0.0],
                "RightShin" => [(swing.max(0.0)) * 42.0, 0.0, 0.0],
                "LeftUpperArm" => [-swing * 28.0, 0.0, 18.0],
                "RightUpperArm" => [swing * 28.0, 0.0, -18.0],
                _ => [0.0, 0.0, 0.0],
            }
        }
        SkinnedCharPosePreset::HeroAction => {
            let pulse = (t * 3.2).sin();
            match bone_name {
                "Spine" => [-10.0, 14.0, 0.0],
                "Chest" => [-8.0, 18.0 + pulse * 6.0, 0.0],
                "Head" => [6.0, -24.0, 0.0],
                "LeftUpperArm" => [25.0, 0.0, 48.0 + pulse * 10.0],
                "RightUpperArm" => [-32.0, 0.0, -34.0],
                "RightForearm" => [-40.0, 0.0, -18.0],
                "LeftThigh" => [24.0, 0.0, 10.0],
                "RightThigh" => [-22.0, 0.0, -12.0],
                _ => [0.0, 0.0, 0.0],
            }
        }
    }
}

/// Pure-Rust glTF 2.0 / `.glb` / `.vrm` スキニング（`skins` / `JOINTS_0` / `WEIGHTS_0` / `targets`）パーサ
pub fn parse_gltf_or_vrm_skinned(
    bytes: &[u8],
    base_dir: Option<&Path>,
) -> Result<SkinnedMesh3DData, String> {
    let (json_val, bin_chunk): (Value, Option<Vec<u8>>) =
        if bytes.len() >= 12 && &bytes[0..4] == b"glTF" {
            let version = u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]);
            if version != 2 {
                return Err(format!("unsupported glTF/VRM version: {version}"));
            }
            let mut cursor = 12usize;
            let mut json_bytes: Option<&[u8]> = None;
            let mut bin_bytes: Option<Vec<u8>> = None;
            while cursor + 8 <= bytes.len() {
                let chunk_len = u32::from_le_bytes([
                    bytes[cursor],
                    bytes[cursor + 1],
                    bytes[cursor + 2],
                    bytes[cursor + 3],
                ]) as usize;
                let chunk_type = &bytes[cursor + 4..cursor + 8];
                let data_start = cursor + 8;
                let data_end = data_start
                    .checked_add(chunk_len)
                    .filter(|&e| e <= bytes.len())
                    .ok_or_else(|| "truncated GLB/VRM chunk".to_string())?;
                if chunk_type == b"JSON" {
                    json_bytes = Some(&bytes[data_start..data_end]);
                } else if chunk_type == b"BIN\0" {
                    bin_bytes = Some(bytes[data_start..data_end].to_vec());
                }
                cursor = data_end;
            }
            let jb = json_bytes.ok_or_else(|| "GLB/VRM missing JSON chunk".to_string())?;
            let val: Value =
                serde_json::from_slice(jb).map_err(|e| format!("invalid GLB/VRM JSON: {e}"))?;
            (val, bin_bytes)
        } else {
            let val: Value =
                serde_json::from_slice(bytes).map_err(|e| format!("invalid glTF JSON: {e}"))?;
            (val, None)
        };

    let mut buffers: Vec<Vec<u8>> = Vec::new();
    if let Some(arr) = json_val.get("buffers").and_then(Value::as_array) {
        for (idx, b) in arr.iter().enumerate() {
            if let Some(uri) = b.get("uri").and_then(Value::as_str) {
                if let Some((_, b64)) = uri.split_once(";base64,") {
                    buffers.push(base64_decode(b64)?);
                } else if let Some(dir) = base_dir {
                    let safe_name = Path::new(uri)
                        .file_name()
                        .ok_or_else(|| "invalid buffer uri".to_string())?;
                    let data = std::fs::read(dir.join(safe_name))
                        .map_err(|e| format!("failed to read glTF buffer {uri}: {e}"))?;
                    buffers.push(data);
                } else {
                    return Err(format!("external glTF buffer requires base_dir: {uri}"));
                }
            } else if idx == 0
                && let Some(bin) = bin_chunk.clone()
            {
                buffers.push(bin);
            } else {
                return Err(format!("missing buffer data for buffer[{idx}]"));
            }
        }
    }

    let buffer_views = json_val
        .get("bufferViews")
        .and_then(Value::as_array)
        .ok_or_else(|| "glTF missing bufferViews".to_string())?;
    let accessors = json_val
        .get("accessors")
        .and_then(Value::as_array)
        .ok_or_else(|| "glTF missing accessors".to_string())?;
    let meshes = json_val
        .get("meshes")
        .and_then(Value::as_array)
        .ok_or_else(|| "glTF missing meshes".to_string())?;

    let slice_for_accessor = |acc_idx: usize| -> Result<(&[u8], usize, u64, usize), String> {
        let acc = accessors
            .get(acc_idx)
            .ok_or_else(|| format!("accessor {acc_idx} out of bounds"))?;
        let bv_idx =
            acc.get("bufferView")
                .and_then(Value::as_u64)
                .ok_or_else(|| "accessor missing bufferView".to_string())? as usize;
        let count = acc
            .get("count")
            .and_then(Value::as_u64)
            .ok_or_else(|| "accessor missing count".to_string())? as usize;
        let comp_type = acc
            .get("componentType")
            .and_then(Value::as_u64)
            .ok_or_else(|| "accessor missing componentType".to_string())?;
        let acc_off = acc.get("byteOffset").and_then(Value::as_u64).unwrap_or(0) as usize;
        let bv = buffer_views
            .get(bv_idx)
            .ok_or_else(|| format!("bufferView {bv_idx} out of bounds"))?;
        let buf_idx = bv.get("buffer").and_then(Value::as_u64).unwrap_or(0) as usize;
        let bv_off = bv.get("byteOffset").and_then(Value::as_u64).unwrap_or(0) as usize;
        let stride = bv.get("byteStride").and_then(Value::as_u64).unwrap_or(0) as usize;
        let buf = buffers
            .get(buf_idx)
            .ok_or_else(|| format!("buffer {buf_idx} out of bounds"))?;
        let start = bv_off
            .checked_add(acc_off)
            .filter(|&s| s <= buf.len())
            .ok_or_else(|| "accessor offset out of bounds".to_string())?;
        Ok((&buf[start..], count, comp_type, stride))
    };

    let mesh_name = meshes
        .first()
        .and_then(|m| m.get("name"))
        .and_then(Value::as_str)
        .unwrap_or("Skinned glTF/VRM")
        .to_string();

    // 1. skins + nodes 階層解析
    let mut bones = Vec::new();
    let nodes = json_val.get("nodes").and_then(Value::as_array);
    if let Some(skin0) = json_val
        .get("skins")
        .and_then(Value::as_array)
        .and_then(|s| s.first())
        && let Some(joint_ids) = skin0.get("joints").and_then(Value::as_array)
    {
        let joint_node_ids: Vec<usize> = joint_ids
            .iter()
            .filter_map(|v| v.as_u64().map(|n| n as usize))
            .collect();
        let node_to_joint: HashMap<usize, usize> = joint_node_ids
            .iter()
            .enumerate()
            .map(|(ji, &ni)| (ni, ji))
            .collect();
        let mut parent_map: HashMap<usize, usize> = HashMap::new();
        if let Some(node_arr) = nodes {
            for (ni, n) in node_arr.iter().enumerate() {
                if let Some(children) = n.get("children").and_then(Value::as_array) {
                    for ch in children {
                        if let Some(ci) = ch.as_u64().map(|x| x as usize) {
                            parent_map.insert(ci, ni);
                        }
                    }
                }
            }
        }
        let ibm_info = skin0
            .get("inverseBindMatrices")
            .and_then(Value::as_u64)
            .and_then(|idx| slice_for_accessor(idx as usize).ok());

        for (ji, &ni) in joint_node_ids.iter().enumerate() {
            let node_v = nodes.and_then(|arr| arr.get(ni));
            let name = node_v
                .and_then(|n| n.get("name"))
                .and_then(Value::as_str)
                .map(ToOwned::to_owned)
                .unwrap_or_else(|| format!("Bone_{ji}"));
            let rest_translation = node_v
                .and_then(|n| n.get("translation"))
                .and_then(Value::as_array)
                .filter(|a| a.len() >= 3)
                .map(|a| {
                    [
                        a[0].as_f64().unwrap_or(0.0) as f32,
                        a[1].as_f64().unwrap_or(0.0) as f32,
                        a[2].as_f64().unwrap_or(0.0) as f32,
                    ]
                })
                .unwrap_or([0.0, 0.0, 0.0]);
            let parent = parent_map
                .get(&ni)
                .and_then(|p_node| node_to_joint.get(p_node).copied());
            let mut ibm = mat4_identity();
            if let Some((bytes, cnt, ct, stride)) = ibm_info
                && ct == 5126
                && ji < cnt
            {
                let step = if stride > 0 { stride } else { 64 };
                let off = ji * step;
                if off + 64 <= bytes.len() {
                    for (c, col) in ibm.iter_mut().enumerate() {
                        for (r, cell) in col.iter_mut().enumerate() {
                            let bo = off + (c * 4 + r) * 4;
                            *cell = f32::from_le_bytes([
                                bytes[bo],
                                bytes[bo + 1],
                                bytes[bo + 2],
                                bytes[bo + 3],
                            ]);
                        }
                    }
                }
            }
            bones.push(SkinnedBone3D {
                name,
                parent,
                rest_translation,
                inverse_bind_matrix: ibm,
            });
        }
    }

    // 2. 頂点属性 (POSITION, NORMAL, JOINTS_0, WEIGHTS_0) & モーフターゲット解析
    let mut all_vertices = Vec::new();
    let mut all_indices = Vec::new();
    let mut morph_targets: Vec<MorphTarget3D> = Vec::new();

    for mesh in meshes {
        let target_names: Vec<String> = mesh
            .get("extras")
            .and_then(|e| e.get("targetNames"))
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .enumerate()
                    .map(|(i, v)| {
                        v.as_str()
                            .map(ToOwned::to_owned)
                            .unwrap_or_else(|| format!("Morph_{i}"))
                    })
                    .collect()
            })
            .unwrap_or_default();

        let Some(prims) = mesh.get("primitives").and_then(Value::as_array) else {
            continue;
        };
        for prim in prims {
            let Some(attrs) = prim.get("attributes").and_then(Value::as_object) else {
                continue;
            };
            let Some(pos_idx) = attrs.get("POSITION").and_then(Value::as_u64) else {
                continue;
            };
            let (pos_bytes, v_count, pos_ct, pos_stride) = slice_for_accessor(pos_idx as usize)?;
            if pos_ct != 5126 {
                return Err("glTF POSITION must be f32 (5126)".into());
            }
            let p_step = if pos_stride > 0 { pos_stride } else { 12 };
            let base_v = all_vertices.len() as u32;

            let norm_info = attrs
                .get("NORMAL")
                .and_then(Value::as_u64)
                .and_then(|idx| slice_for_accessor(idx as usize).ok())
                .filter(|(_, cnt, ct, _)| *ct == 5126 && *cnt >= v_count);
            let joints_info = attrs
                .get("JOINTS_0")
                .and_then(Value::as_u64)
                .and_then(|idx| slice_for_accessor(idx as usize).ok())
                .filter(|(_, cnt, ct, _)| (*ct == 5121 || *ct == 5123) && *cnt >= v_count);
            let weights_info = attrs
                .get("WEIGHTS_0")
                .and_then(Value::as_u64)
                .and_then(|idx| slice_for_accessor(idx as usize).ok())
                .filter(|(_, cnt, ct, _)| *ct == 5126 && *cnt >= v_count);

            for i in 0..v_count {
                let off = i * p_step;
                if off + 12 > pos_bytes.len() {
                    break;
                }
                let pos = [
                    f32::from_le_bytes([
                        pos_bytes[off],
                        pos_bytes[off + 1],
                        pos_bytes[off + 2],
                        pos_bytes[off + 3],
                    ]),
                    f32::from_le_bytes([
                        pos_bytes[off + 4],
                        pos_bytes[off + 5],
                        pos_bytes[off + 6],
                        pos_bytes[off + 7],
                    ]),
                    f32::from_le_bytes([
                        pos_bytes[off + 8],
                        pos_bytes[off + 9],
                        pos_bytes[off + 10],
                        pos_bytes[off + 11],
                    ]),
                ];
                let normal = if let Some((nb, _, _, ns)) = norm_info {
                    let step = if ns > 0 { ns } else { 12 };
                    let no = i * step;
                    if no + 12 <= nb.len() {
                        [
                            f32::from_le_bytes([nb[no], nb[no + 1], nb[no + 2], nb[no + 3]]),
                            f32::from_le_bytes([nb[no + 4], nb[no + 5], nb[no + 6], nb[no + 7]]),
                            f32::from_le_bytes([nb[no + 8], nb[no + 9], nb[no + 10], nb[no + 11]]),
                        ]
                    } else {
                        [0.0, 1.0, 0.0]
                    }
                } else {
                    [0.0, 1.0, 0.0]
                };
                let joints = if let Some((jb, _, ct, js)) = joints_info {
                    if ct == 5121 {
                        let step = if js > 0 { js } else { 4 };
                        let jo = i * step;
                        if jo + 4 <= jb.len() {
                            [
                                jb[jo] as u16,
                                jb[jo + 1] as u16,
                                jb[jo + 2] as u16,
                                jb[jo + 3] as u16,
                            ]
                        } else {
                            [0; 4]
                        }
                    } else {
                        let step = if js > 0 { js } else { 8 };
                        let jo = i * step;
                        if jo + 8 <= jb.len() {
                            [
                                u16::from_le_bytes([jb[jo], jb[jo + 1]]),
                                u16::from_le_bytes([jb[jo + 2], jb[jo + 3]]),
                                u16::from_le_bytes([jb[jo + 4], jb[jo + 5]]),
                                u16::from_le_bytes([jb[jo + 6], jb[jo + 7]]),
                            ]
                        } else {
                            [0; 4]
                        }
                    }
                } else {
                    [0; 4]
                };
                let weights = if let Some((wb, _, _, ws)) = weights_info {
                    let step = if ws > 0 { ws } else { 16 };
                    let wo = i * step;
                    if wo + 16 <= wb.len() {
                        [
                            f32::from_le_bytes([wb[wo], wb[wo + 1], wb[wo + 2], wb[wo + 3]]),
                            f32::from_le_bytes([wb[wo + 4], wb[wo + 5], wb[wo + 6], wb[wo + 7]]),
                            f32::from_le_bytes([wb[wo + 8], wb[wo + 9], wb[wo + 10], wb[wo + 11]]),
                            f32::from_le_bytes([
                                wb[wo + 12],
                                wb[wo + 13],
                                wb[wo + 14],
                                wb[wo + 15],
                            ]),
                        ]
                    } else {
                        [1.0, 0.0, 0.0, 0.0]
                    }
                } else {
                    [1.0, 0.0, 0.0, 0.0]
                };

                all_vertices.push(SkinnedVertex3D {
                    pos,
                    normal,
                    uv: [0.0, 0.0],
                    joints,
                    weights,
                });
            }

            // モーフターゲット (`targets`)
            if let Some(targets) = prim.get("targets").and_then(Value::as_array) {
                for (ti, targ) in targets.iter().enumerate() {
                    let Some(dp_idx) = targ.get("POSITION").and_then(Value::as_u64) else {
                        continue;
                    };
                    let Ok((dp_b, dp_cnt, dp_ct, dp_s)) = slice_for_accessor(dp_idx as usize)
                    else {
                        continue;
                    };
                    if dp_ct != 5126 {
                        continue;
                    }
                    let step = if dp_s > 0 { dp_s } else { 12 };
                    let mut deltas = vec![[0.0f32; 3]; base_v as usize];
                    for i in 0..v_count.min(dp_cnt) {
                        let o = i * step;
                        if o + 12 <= dp_b.len() {
                            deltas.push([
                                f32::from_le_bytes([
                                    dp_b[o],
                                    dp_b[o + 1],
                                    dp_b[o + 2],
                                    dp_b[o + 3],
                                ]),
                                f32::from_le_bytes([
                                    dp_b[o + 4],
                                    dp_b[o + 5],
                                    dp_b[o + 6],
                                    dp_b[o + 7],
                                ]),
                                f32::from_le_bytes([
                                    dp_b[o + 8],
                                    dp_b[o + 9],
                                    dp_b[o + 10],
                                    dp_b[o + 11],
                                ]),
                            ]);
                        }
                    }
                    let name = target_names
                        .get(ti)
                        .cloned()
                        .unwrap_or_else(|| format!("Morph_{ti}"));
                    morph_targets.push(MorphTarget3D {
                        name,
                        normal_deltas: vec![[0.0; 3]; deltas.len()],
                        position_deltas: deltas,
                    });
                }
            }

            if let Some(idx_acc) = prim.get("indices").and_then(Value::as_u64) {
                let (ib, icnt, ict, _) = slice_for_accessor(idx_acc as usize)?;
                match ict {
                    5123 => {
                        for i in 0..icnt {
                            let o = i * 2;
                            if o + 2 <= ib.len() {
                                all_indices
                                    .push(base_v + u16::from_le_bytes([ib[o], ib[o + 1]]) as u32);
                            }
                        }
                    }
                    5125 => {
                        for i in 0..icnt {
                            let o = i * 4;
                            if o + 4 <= ib.len() {
                                all_indices.push(
                                    base_v
                                        + u32::from_le_bytes([
                                            ib[o],
                                            ib[o + 1],
                                            ib[o + 2],
                                            ib[o + 3],
                                        ]),
                                );
                            }
                        }
                    }
                    5121 => {
                        for &b in ib.iter().take(icnt) {
                            all_indices.push(base_v + b as u32);
                        }
                    }
                    _ => {}
                }
            } else {
                for i in 0..v_count as u32 {
                    all_indices.push(base_v + i);
                }
            }
        }
    }

    if all_vertices.is_empty() {
        return Err("glTF/VRM contains no vertices".into());
    }

    Ok(SkinnedMesh3DData {
        name: mesh_name,
        vertices: all_vertices,
        indices: all_indices,
        bones,
        morph_targets,
    })
}

/// スキニング済み 3D キャラクターを標準 glTF 2.0 バイナリ（`.glb`：`JOINTS_0` / `WEIGHTS_0` / `skins` / `targets` 付）へエンコードする
pub fn encode_skinned_mesh_to_glb(mesh: &SkinnedMesh3DData) -> Vec<u8> {
    let mut bin: Vec<u8> = Vec::new();
    let mut buffer_views = Vec::new();
    let mut accessors = Vec::new();

    let push_view = |bin: &mut Vec<u8>, views: &mut Vec<Value>, data: &[u8]| -> usize {
        while !bin.len().is_multiple_of(4) {
            bin.push(0);
        }
        let offset = bin.len();
        bin.extend_from_slice(data);
        let idx = views.len();
        views.push(json!({
            "buffer": 0,
            "byteOffset": offset,
            "byteLength": data.len()
        }));
        idx
    };

    // 0: POSITION
    let mut pos_bytes = Vec::with_capacity(mesh.vertices.len() * 12);
    let mut norm_bytes = Vec::with_capacity(mesh.vertices.len() * 12);
    let mut joint_bytes = Vec::with_capacity(mesh.vertices.len() * 8);
    let mut weight_bytes = Vec::with_capacity(mesh.vertices.len() * 16);
    for v in &mesh.vertices {
        for c in v.pos {
            pos_bytes.extend_from_slice(&c.to_le_bytes());
        }
        for c in v.normal {
            norm_bytes.extend_from_slice(&c.to_le_bytes());
        }
        for j in v.joints {
            joint_bytes.extend_from_slice(&j.to_le_bytes());
        }
        for w in v.weights {
            weight_bytes.extend_from_slice(&w.to_le_bytes());
        }
    }
    let bv_pos = push_view(&mut bin, &mut buffer_views, &pos_bytes);
    let acc_pos = accessors.len();
    accessors.push(json!({
        "bufferView": bv_pos, "componentType": 5126, "count": mesh.vertices.len(), "type": "VEC3"
    }));
    let bv_norm = push_view(&mut bin, &mut buffer_views, &norm_bytes);
    let acc_norm = accessors.len();
    accessors.push(json!({
        "bufferView": bv_norm, "componentType": 5126, "count": mesh.vertices.len(), "type": "VEC3"
    }));
    let bv_joints = push_view(&mut bin, &mut buffer_views, &joint_bytes);
    let acc_joints = accessors.len();
    accessors.push(json!({
        "bufferView": bv_joints, "componentType": 5123, "count": mesh.vertices.len(), "type": "VEC4"
    }));
    let bv_weights = push_view(&mut bin, &mut buffer_views, &weight_bytes);
    let acc_weights = accessors.len();
    accessors.push(json!({
        "bufferView": bv_weights, "componentType": 5126, "count": mesh.vertices.len(), "type": "VEC4"
    }));

    // INDICES
    let mut idx_bytes = Vec::with_capacity(mesh.indices.len() * 4);
    for &ix in &mesh.indices {
        idx_bytes.extend_from_slice(&ix.to_le_bytes());
    }
    let bv_idx = push_view(&mut bin, &mut buffer_views, &idx_bytes);
    let acc_idx = accessors.len();
    accessors.push(json!({
        "bufferView": bv_idx, "componentType": 5125, "count": mesh.indices.len(), "type": "SCALAR"
    }));

    // MORPH TARGETS
    let mut targets_json = Vec::new();
    let mut target_names = Vec::new();
    for mt in &mesh.morph_targets {
        let mut dp_bytes = Vec::with_capacity(mesh.vertices.len() * 12);
        for i in 0..mesh.vertices.len() {
            let dp = mt.position_deltas.get(i).copied().unwrap_or([0.0; 3]);
            for c in dp {
                dp_bytes.extend_from_slice(&c.to_le_bytes());
            }
        }
        let bv_dp = push_view(&mut bin, &mut buffer_views, &dp_bytes);
        let acc_dp = accessors.len();
        accessors.push(json!({
            "bufferView": bv_dp, "componentType": 5126, "count": mesh.vertices.len(), "type": "VEC3"
        }));
        targets_json.push(json!({ "POSITION": acc_dp }));
        target_names.push(mt.name.clone());
    }

    // INVERSE BIND MATRICES
    let mut ibm_bytes = Vec::with_capacity(mesh.bones.len() * 64);
    for b in &mesh.bones {
        for col in &b.inverse_bind_matrix {
            for &val in col {
                ibm_bytes.extend_from_slice(&val.to_le_bytes());
            }
        }
    }
    let bv_ibm = push_view(&mut bin, &mut buffer_views, &ibm_bytes);
    let acc_ibm = accessors.len();
    accessors.push(json!({
        "bufferView": bv_ibm, "componentType": 5126, "count": mesh.bones.len(), "type": "MAT4"
    }));

    while !bin.len().is_multiple_of(4) {
        bin.push(0);
    }

    let mut nodes_json = Vec::new();
    let mut children_map: HashMap<usize, Vec<usize>> = HashMap::new();
    for (bi, b) in mesh.bones.iter().enumerate() {
        if let Some(p) = b.parent {
            children_map.entry(p).or_default().push(bi);
        }
    }
    for (bi, b) in mesh.bones.iter().enumerate() {
        let mut obj = json!({
            "name": b.name,
            "translation": b.rest_translation
        });
        if let Some(ch) = children_map.get(&bi) {
            obj["children"] = json!(ch);
        }
        nodes_json.push(obj);
    }
    let joint_indices: Vec<usize> = (0..mesh.bones.len()).collect();

    let gltf_json = json!({
        "asset": { "version": "2.0", "generator": "ve-core v13.0 Skinned GLB" },
        "buffers": [{ "byteLength": bin.len() }],
        "bufferViews": buffer_views,
        "accessors": accessors,
        "nodes": nodes_json,
        "skins": [{
            "inverseBindMatrices": acc_ibm,
            "joints": joint_indices
        }],
        "meshes": [{
            "name": mesh.name,
            "extras": { "targetNames": target_names },
            "primitives": [{
                "attributes": {
                    "POSITION": acc_pos,
                    "NORMAL": acc_norm,
                    "JOINTS_0": acc_joints,
                    "WEIGHTS_0": acc_weights
                },
                "indices": acc_idx,
                "targets": targets_json
            }]
        }]
    });

    let mut json_bytes = serde_json::to_vec(&gltf_json).unwrap_or_default();
    while !json_bytes.len().is_multiple_of(4) {
        json_bytes.push(b' ');
    }

    let total_len = 12 + 8 + json_bytes.len() + 8 + bin.len();
    let mut out = Vec::with_capacity(total_len);
    out.extend_from_slice(b"glTF");
    out.extend_from_slice(&2u32.to_le_bytes());
    out.extend_from_slice(&(total_len as u32).to_le_bytes());
    out.extend_from_slice(&(json_bytes.len() as u32).to_le_bytes());
    out.extend_from_slice(b"JSON");
    out.extend_from_slice(&json_bytes);
    out.extend_from_slice(&(bin.len() as u32).to_le_bytes());
    out.extend_from_slice(b"BIN\0");
    out.extend_from_slice(&bin);
    out
}

/// #59 BVH モキャップおよび #54 VMC 顔トラッキングから 3D スキニングキャラクターへ自動リターゲットする
pub fn retarget_bvh_and_vmc_to_skinned_3d(
    bvh_clip: Option<&BvhClip>,
    vmc_frame: Option<&VmcTrackFrame>,
    cfg: &mut SkinnedCharacter3DConfig,
    sample_frame: usize,
) -> usize {
    let mut updated = 0usize;
    if let Some(clip) = bvh_clip
        && let Some(frame_vals) = clip
            .frames
            .get(sample_frame)
            .or_else(|| clip.frames.first())
    {
        for joint in &clip.joints {
            if joint.is_end_site {
                continue;
            }
            let mut rot = [0.0f32; 3];
            for (ci, ch) in joint.channels.iter().enumerate() {
                let Some(&val) = frame_vals.get(joint.channel_start + ci) else {
                    continue;
                };
                match ch {
                    BvhChannel::Xrotation => rot[0] = val,
                    BvhChannel::Yrotation => rot[1] = val,
                    BvhChannel::Zrotation => rot[2] = val,
                    _ => {}
                }
            }
            let low = joint.name.to_ascii_lowercase();
            let mapped = if low.contains("hip") || low.contains("root") {
                Some("Hips")
            } else if low.contains("chest") || low.contains("upper") && low.contains("spine") {
                Some("Chest")
            } else if low.contains("spine") {
                Some("Spine")
            } else if low.contains("head") {
                Some("Head")
            } else if low.contains("left") && (low.contains("upperarm") || low.contains("arm")) {
                Some("LeftUpperArm")
            } else if low.contains("left") && low.contains("forearm") {
                Some("LeftForearm")
            } else if low.contains("right") && (low.contains("upperarm") || low.contains("arm")) {
                Some("RightUpperArm")
            } else if low.contains("right") && low.contains("forearm") {
                Some("RightForearm")
            } else if low.contains("left") && (low.contains("thigh") || low.contains("upleg")) {
                Some("LeftThigh")
            } else if low.contains("left") && (low.contains("shin") || low.contains("leg")) {
                Some("LeftShin")
            } else if low.contains("right") && (low.contains("thigh") || low.contains("upleg")) {
                Some("RightThigh")
            } else if low.contains("right") && (low.contains("shin") || low.contains("leg")) {
                Some("RightShin")
            } else {
                None
            };
            if let Some(target) = mapped {
                cfg.bone_rotations_deg.insert(target.into(), rot);
                updated += 1;
            }
        }
    }
    if let Some(vmc) = vmc_frame {
        let s = &vmc.shapes;
        cfg.bone_rotations_deg.insert(
            "Head".into(),
            [s.head_pitch_deg, s.head_yaw_deg, s.head_roll_deg],
        );
        cfg.morph_weights.insert(
            "Blink".into(),
            ((s.blink_l + s.blink_r) * 0.5).clamp(0.0, 1.0),
        );
        cfg.morph_weights
            .insert("A".into(), s.mouth_open.clamp(0.0, 1.0));
        cfg.morph_weights
            .insert("Joy".into(), s.mouth_smile.clamp(0.0, 1.0));
        updated += 4;
    }
    updated
}

/// プロジェクトディレクトリまたはプリセットから `SkinnedMesh3DData` を解決する
pub fn resolve_skinned_mesh_data(
    cfg: &SkinnedCharacter3DConfig,
    base_dir: Option<&Path>,
) -> SkinnedMesh3DData {
    if cfg.preset == SkinnedCharPreset::GltfVrmFile
        && let Some(p) = cfg.gltf_or_vrm_path.as_deref()
        && !p.trim().is_empty()
    {
        let path = Path::new(p);
        let full = if path.is_absolute() {
            path.to_path_buf()
        } else if let Some(dir) = base_dir {
            dir.join(path)
        } else {
            path.to_path_buf()
        };
        if let Ok(bytes) = std::fs::read(&full)
            && let Ok(parsed) = parse_gltf_or_vrm_skinned(&bytes, full.parent())
        {
            return parsed;
        }
    }
    build_humanoid_skinned_mesh(cfg.preset)
}

// ============================================================================
// #70: 3D ボリューメトリック VFX ＆ ノードベース・ビジュアル WGSL シェーダーエディタ
// ============================================================================

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VolumetricPreset {
    #[default]
    Off,
    CinemaGodFog,
    CumulusClouds,
    NeonLaserBeams,
    MysticAura,
}

impl VolumetricPreset {
    pub const ALL: &'static [Self] = &[
        Self::Off,
        Self::CinemaGodFog,
        Self::CumulusClouds,
        Self::NeonLaserBeams,
        Self::MysticAura,
    ];

    pub fn display_name(self) -> &'static str {
        match self {
            Self::Off => "オフ",
            Self::CinemaGodFog => "🌫 シネマ大気ボリューメトリック霧",
            Self::CumulusClouds => "☁ レイマーチング積雲ボリューム",
            Self::NeonLaserBeams => "⚡ 3D レーザー光カーテン",
            Self::MysticAura => "✨ ミスティック空間オーラ",
        }
    }
}

/// v13.0 #70: 3D 深度連動レイマーチング霧・雲・レーザー光 VFX 設定
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VolumetricVfxConfig {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub preset: VolumetricPreset,
    #[serde(default = "default_vol_density")]
    pub density: f32,
    /// Henyey-Greenstein 前方散乱異方性係数 (`-0.8..=0.85`)
    #[serde(default = "default_vol_g")]
    pub scattering_g: f32,
    #[serde(default = "default_vol_steps")]
    pub ray_steps: u32,
    #[serde(default = "default_vol_light")]
    pub light_pos_norm: [f32; 3],
    #[serde(default = "default_vol_fog_color")]
    pub fog_color: RgbaColor,
    #[serde(default = "default_vol_laser_color")]
    pub laser_color: RgbaColor,
    #[serde(default = "default_vol_lasers")]
    pub laser_count: u32,
    #[serde(default = "default_vol_noise_scale")]
    pub noise_scale: f32,
    #[serde(default = "default_one")]
    pub animate_speed: f32,
    #[serde(default = "default_vol_intensity")]
    pub intensity: f32,
}

fn default_vol_density() -> f32 {
    0.55
}
fn default_vol_g() -> f32 {
    0.62
}
fn default_vol_steps() -> u32 {
    12
}
fn default_vol_light() -> [f32; 3] {
    [0.5, 0.18, 0.35]
}
fn default_vol_fog_color() -> RgbaColor {
    RgbaColor {
        r: 0.65,
        g: 0.78,
        b: 0.98,
        a: 1.0,
    }
}
fn default_vol_laser_color() -> RgbaColor {
    RgbaColor {
        r: 0.15,
        g: 0.95,
        b: 1.0,
        a: 1.0,
    }
}
fn default_vol_lasers() -> u32 {
    5
}
fn default_vol_noise_scale() -> f32 {
    3.5
}
fn default_vol_intensity() -> f32 {
    0.72
}

impl Default for VolumetricVfxConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            preset: VolumetricPreset::CinemaGodFog,
            density: default_vol_density(),
            scattering_g: default_vol_g(),
            ray_steps: default_vol_steps(),
            light_pos_norm: default_vol_light(),
            fog_color: default_vol_fog_color(),
            laser_color: default_vol_laser_color(),
            laser_count: default_vol_lasers(),
            noise_scale: default_vol_noise_scale(),
            animate_speed: 1.0,
            intensity: default_vol_intensity(),
        }
    }
}

impl VolumetricVfxConfig {
    pub fn from_preset(preset: VolumetricPreset) -> Self {
        let mut cfg = Self {
            enabled: preset != VolumetricPreset::Off,
            preset,
            ..Self::default()
        };
        match preset {
            VolumetricPreset::Off => {}
            VolumetricPreset::CinemaGodFog => {
                cfg.density = 0.58;
                cfg.scattering_g = 0.68;
                cfg.fog_color = RgbaColor {
                    r: 0.95,
                    g: 0.80,
                    b: 0.55,
                    a: 1.0,
                };
            }
            VolumetricPreset::CumulusClouds => {
                cfg.density = 0.72;
                cfg.noise_scale = 4.2;
                cfg.fog_color = RgbaColor {
                    r: 0.92,
                    g: 0.95,
                    b: 1.0,
                    a: 1.0,
                };
            }
            VolumetricPreset::NeonLaserBeams => {
                cfg.density = 0.45;
                cfg.laser_count = 6;
                cfg.laser_color = RgbaColor {
                    r: 0.12,
                    g: 0.92,
                    b: 1.0,
                    a: 1.0,
                };
            }
            VolumetricPreset::MysticAura => {
                cfg.density = 0.64;
                cfg.fog_color = RgbaColor {
                    r: 0.72,
                    g: 0.32,
                    b: 0.98,
                    a: 1.0,
                };
                cfg.laser_color = RgbaColor {
                    r: 0.98,
                    g: 0.42,
                    b: 0.85,
                    a: 1.0,
                };
            }
        }
        cfg
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ShaderGraphPreset {
    #[default]
    WatercolorPaint,
    RetroCrtScanline,
    EnergyShieldHex,
    VolumetricFogOverlay,
    ChromaticGlitch,
}

impl ShaderGraphPreset {
    pub const ALL: &'static [Self] = &[
        Self::WatercolorPaint,
        Self::RetroCrtScanline,
        Self::EnergyShieldHex,
        Self::VolumetricFogOverlay,
        Self::ChromaticGlitch,
    ];

    pub fn display_name(self) -> &'static str {
        match self {
            Self::WatercolorPaint => "🎨 水彩ペイントシェーダー",
            Self::RetroCrtScanline => "📺 レトロ CRT 走査線＆湾曲",
            Self::EnergyShieldHex => "🛡 エネルギーシールド六角グリッド",
            Self::VolumetricFogOverlay => "🌫 ボリューメトリック霧オーバーレイ",
            Self::ChromaticGlitch => "⚡ クロマティックグリッチ",
        }
    }
}

/// ビジュアル WGSL シェーダーグラフの AST ノード種別
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum ShaderNodeKind {
    InputColor,
    ColorConst { color: RgbaColor },
    SinWave { freq: f32, amp: f32 },
    Noise2D { scale: f32 },
    HexShield { scale: f32, glow: f32 },
    CrtScanline { lines: f32, strength: f32 },
    Posterize { levels: f32 },
    FresnelRim { power: f32, color: RgbaColor },
    Mix { factor: f32 },
    Add { gain: f32 },
    Multiply,
    OutputColor,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ShaderGraphNode {
    pub id: String,
    pub label: String,
    pub position: [f32; 2],
    pub kind: ShaderNodeKind,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShaderGraphLink {
    pub from_node: String,
    pub to_node: String,
    pub to_port: String,
}

/// v13.0 #70: ノードベース・ビジュアル WGSL シェーダーエディタ設定
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VisualShaderGraphConfig {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub preset: ShaderGraphPreset,
    #[serde(default = "default_shader_blend")]
    pub blend_opacity: f32,
    #[serde(default)]
    pub nodes: Vec<ShaderGraphNode>,
    #[serde(default)]
    pub links: Vec<ShaderGraphLink>,
    #[serde(default)]
    pub sync_hot_shader_filename: Option<String>,
}

fn default_shader_blend() -> f32 {
    0.85
}

impl Default for VisualShaderGraphConfig {
    fn default() -> Self {
        let mut g = Self::from_preset(ShaderGraphPreset::WatercolorPaint);
        g.enabled = false;
        g
    }
}

impl VisualShaderGraphConfig {
    pub fn from_preset(preset: ShaderGraphPreset) -> Self {
        let (nodes, links) = match preset {
            ShaderGraphPreset::WatercolorPaint => (
                vec![
                    ShaderGraphNode {
                        id: "src".into(),
                        label: "Input Frame".into(),
                        position: [40.0, 80.0],
                        kind: ShaderNodeKind::InputColor,
                    },
                    ShaderGraphNode {
                        id: "post".into(),
                        label: "Posterize (6 Levels)".into(),
                        position: [220.0, 60.0],
                        kind: ShaderNodeKind::Posterize { levels: 6.0 },
                    },
                    ShaderGraphNode {
                        id: "paper".into(),
                        label: "Paper Grain Noise".into(),
                        position: [220.0, 170.0],
                        kind: ShaderNodeKind::Noise2D { scale: 18.0 },
                    },
                    ShaderGraphNode {
                        id: "mix".into(),
                        label: "Watercolor Blend".into(),
                        position: [410.0, 100.0],
                        kind: ShaderNodeKind::Mix { factor: 0.16 },
                    },
                    ShaderGraphNode {
                        id: "out".into(),
                        label: "Shader Output".into(),
                        position: [600.0, 100.0],
                        kind: ShaderNodeKind::OutputColor,
                    },
                ],
                vec![
                    ShaderGraphLink {
                        from_node: "src".into(),
                        to_node: "post".into(),
                        to_port: "in".into(),
                    },
                    ShaderGraphLink {
                        from_node: "post".into(),
                        to_node: "mix".into(),
                        to_port: "a".into(),
                    },
                    ShaderGraphLink {
                        from_node: "paper".into(),
                        to_node: "mix".into(),
                        to_port: "b".into(),
                    },
                    ShaderGraphLink {
                        from_node: "mix".into(),
                        to_node: "out".into(),
                        to_port: "in".into(),
                    },
                ],
            ),
            ShaderGraphPreset::RetroCrtScanline => (
                vec![
                    ShaderGraphNode {
                        id: "src".into(),
                        label: "Input Frame".into(),
                        position: [40.0, 90.0],
                        kind: ShaderNodeKind::InputColor,
                    },
                    ShaderGraphNode {
                        id: "crt".into(),
                        label: "CRT Scanlines".into(),
                        position: [260.0, 90.0],
                        kind: ShaderNodeKind::CrtScanline {
                            lines: 220.0,
                            strength: 0.42,
                        },
                    },
                    ShaderGraphNode {
                        id: "out".into(),
                        label: "Shader Output".into(),
                        position: [500.0, 90.0],
                        kind: ShaderNodeKind::OutputColor,
                    },
                ],
                vec![
                    ShaderGraphLink {
                        from_node: "src".into(),
                        to_node: "crt".into(),
                        to_port: "in".into(),
                    },
                    ShaderGraphLink {
                        from_node: "crt".into(),
                        to_node: "out".into(),
                        to_port: "in".into(),
                    },
                ],
            ),
            ShaderGraphPreset::EnergyShieldHex => (
                vec![
                    ShaderGraphNode {
                        id: "src".into(),
                        label: "Input Frame".into(),
                        position: [40.0, 60.0],
                        kind: ShaderNodeKind::InputColor,
                    },
                    ShaderGraphNode {
                        id: "hex".into(),
                        label: "Hex Energy Field".into(),
                        position: [220.0, 150.0],
                        kind: ShaderNodeKind::HexShield {
                            scale: 14.0,
                            glow: 0.85,
                        },
                    },
                    ShaderGraphNode {
                        id: "add".into(),
                        label: "Additive Shield".into(),
                        position: [420.0, 100.0],
                        kind: ShaderNodeKind::Add { gain: 0.55 },
                    },
                    ShaderGraphNode {
                        id: "out".into(),
                        label: "Shader Output".into(),
                        position: [600.0, 100.0],
                        kind: ShaderNodeKind::OutputColor,
                    },
                ],
                vec![
                    ShaderGraphLink {
                        from_node: "src".into(),
                        to_node: "add".into(),
                        to_port: "a".into(),
                    },
                    ShaderGraphLink {
                        from_node: "hex".into(),
                        to_node: "add".into(),
                        to_port: "b".into(),
                    },
                    ShaderGraphLink {
                        from_node: "add".into(),
                        to_node: "out".into(),
                        to_port: "in".into(),
                    },
                ],
            ),
            ShaderGraphPreset::VolumetricFogOverlay => (
                vec![
                    ShaderGraphNode {
                        id: "src".into(),
                        label: "Input Frame".into(),
                        position: [40.0, 60.0],
                        kind: ShaderNodeKind::InputColor,
                    },
                    ShaderGraphNode {
                        id: "rim".into(),
                        label: "Atmospheric Rim".into(),
                        position: [220.0, 150.0],
                        kind: ShaderNodeKind::FresnelRim {
                            power: 2.2,
                            color: RgbaColor {
                                r: 0.45,
                                g: 0.72,
                                b: 1.0,
                                a: 1.0,
                            },
                        },
                    },
                    ShaderGraphNode {
                        id: "add".into(),
                        label: "Atmosphere Mix".into(),
                        position: [420.0, 100.0],
                        kind: ShaderNodeKind::Add { gain: 0.48 },
                    },
                    ShaderGraphNode {
                        id: "out".into(),
                        label: "Shader Output".into(),
                        position: [600.0, 100.0],
                        kind: ShaderNodeKind::OutputColor,
                    },
                ],
                vec![
                    ShaderGraphLink {
                        from_node: "src".into(),
                        to_node: "add".into(),
                        to_port: "a".into(),
                    },
                    ShaderGraphLink {
                        from_node: "rim".into(),
                        to_node: "add".into(),
                        to_port: "b".into(),
                    },
                    ShaderGraphLink {
                        from_node: "add".into(),
                        to_node: "out".into(),
                        to_port: "in".into(),
                    },
                ],
            ),
            ShaderGraphPreset::ChromaticGlitch => (
                vec![
                    ShaderGraphNode {
                        id: "src".into(),
                        label: "Input Frame".into(),
                        position: [40.0, 60.0],
                        kind: ShaderNodeKind::InputColor,
                    },
                    ShaderGraphNode {
                        id: "wave".into(),
                        label: "Glitch Sine Pulse".into(),
                        position: [220.0, 160.0],
                        kind: ShaderNodeKind::SinWave {
                            freq: 28.0,
                            amp: 0.45,
                        },
                    },
                    ShaderGraphNode {
                        id: "add".into(),
                        label: "Pulse Inject".into(),
                        position: [420.0, 100.0],
                        kind: ShaderNodeKind::Add { gain: 0.35 },
                    },
                    ShaderGraphNode {
                        id: "out".into(),
                        label: "Shader Output".into(),
                        position: [600.0, 100.0],
                        kind: ShaderNodeKind::OutputColor,
                    },
                ],
                vec![
                    ShaderGraphLink {
                        from_node: "src".into(),
                        to_node: "add".into(),
                        to_port: "a".into(),
                    },
                    ShaderGraphLink {
                        from_node: "wave".into(),
                        to_node: "add".into(),
                        to_port: "b".into(),
                    },
                    ShaderGraphLink {
                        from_node: "add".into(),
                        to_node: "out".into(),
                        to_port: "in".into(),
                    },
                ],
            ),
        };
        Self {
            enabled: true,
            preset,
            blend_opacity: default_shader_blend(),
            nodes,
            links,
            sync_hot_shader_filename: None,
        }
    }
}

/// ビジュアルシェーダーグラフ AST をトポロジカルソートして Naga 検証対応 WGSL コンピュートシェーダーを生成する
pub fn compile_visual_shader_graph_to_wgsl(
    graph: &VisualShaderGraphConfig,
) -> Result<String, String> {
    if graph.nodes.is_empty() {
        return Err("visual shader graph has no nodes".into());
    }
    let node_map: HashMap<&str, &ShaderGraphNode> =
        graph.nodes.iter().map(|n| (n.id.as_str(), n)).collect();

    let mut indeg: HashMap<&str, usize> = graph.nodes.iter().map(|n| (n.id.as_str(), 0)).collect();
    let mut adj: HashMap<&str, Vec<&str>> = HashMap::new();
    for l in &graph.links {
        if node_map.contains_key(l.from_node.as_str()) && node_map.contains_key(l.to_node.as_str())
        {
            adj.entry(l.from_node.as_str())
                .or_default()
                .push(l.to_node.as_str());
            *indeg.entry(l.to_node.as_str()).or_insert(0) += 1;
        }
    }

    let mut queue: VecDeque<&str> = graph
        .nodes
        .iter()
        .filter(|n| indeg.get(n.id.as_str()).copied().unwrap_or(0) == 0)
        .map(|n| n.id.as_str())
        .collect();
    let mut order = Vec::with_capacity(graph.nodes.len());
    while let Some(id) = queue.pop_front() {
        order.push(id);
        if let Some(nexts) = adj.get(id) {
            for &nx in nexts {
                if let Some(d) = indeg.get_mut(nx) {
                    *d -= 1;
                    if *d == 0 {
                        queue.push_back(nx);
                    }
                }
            }
        }
    }
    if order.len() != graph.nodes.len() {
        return Err("visual shader graph contains a cycle".into());
    }

    let sanitize_ident = |s: &str, idx: usize| -> String {
        let mut out = String::from("n_");
        for ch in s.chars() {
            if ch.is_ascii_alphanumeric() {
                out.push(ch.to_ascii_lowercase());
            } else {
                out.push('_');
            }
        }
        out.push_str(&format!("_{idx}"));
        out
    };

    let var_names: HashMap<&str, String> = order
        .iter()
        .enumerate()
        .map(|(i, &id)| (id, sanitize_ident(id, i)))
        .collect();

    let upstream_var = |to_id: &str, port: &str| -> Option<String> {
        graph
            .links
            .iter()
            .find(|l| l.to_node == to_id && l.to_port == port)
            .and_then(|l| var_names.get(l.from_node.as_str()).cloned())
    };

    let mut body = String::new();
    let mut final_var = String::from("src_col");

    for &nid in &order {
        let node = node_map[nid];
        let v = &var_names[nid];
        match &node.kind {
            ShaderNodeKind::InputColor => {
                body.push_str(&format!("    let {v} = src_col;\n"));
            }
            ShaderNodeKind::ColorConst { color } => {
                body.push_str(&format!(
                    "    let {v} = vec4<f32>({:.4}, {:.4}, {:.4}, {:.4});\n",
                    color.r, color.g, color.b, color.a
                ));
            }
            ShaderNodeKind::SinWave { freq, amp } => {
                body.push_str(&format!(
                    "    let {v}_s = 0.5 + 0.5 * sin(uv.y * {:.4} + u.params.x * 6.28318);\n",
                    freq.clamp(1.0, 200.0)
                ));
                body.push_str(&format!(
                    "    let {v} = vec4<f32>({v}_s * {:.4}, (1.0 - {v}_s) * {:.4}, {v}_s * {:.4}, 1.0);\n",
                    amp.clamp(0.0, 2.0),
                    amp.clamp(0.0, 2.0) * 0.7,
                    amp.clamp(0.0, 2.0) * 1.1
                ));
            }
            ShaderNodeKind::Noise2D { scale } => {
                body.push_str(&format!(
                    "    let {v}_n = hash21(floor(uv * {:.4}) + vec2<f32>(floor(u.params.x * 4.0), 0.0));\n",
                    scale.clamp(1.0, 128.0)
                ));
                body.push_str(&format!(
                    "    let {v} = vec4<f32>({v}_n, {v}_n * 0.96, {v}_n * 0.90, 1.0);\n"
                ));
            }
            ShaderNodeKind::HexShield { scale, glow } => {
                body.push_str(&format!(
                    "    let {v}_h = hex_edge(uv * {:.4}, u.params.x);\n",
                    scale.clamp(2.0, 64.0)
                ));
                body.push_str(&format!(
                    "    let {v} = vec4<f32>(0.10 * {v}_h, 0.88 * {v}_h, 1.0 * {v}_h, 1.0) * {:.4};\n",
                    glow.clamp(0.0, 3.0)
                ));
            }
            ShaderNodeKind::CrtScanline { lines, strength } => {
                let inp = upstream_var(nid, "in").unwrap_or_else(|| "src_col".into());
                body.push_str(&format!(
                    "    let {v}_scan = 1.0 - {:.4} * (0.5 + 0.5 * sin(uv.y * {:.4} * 3.14159));\n",
                    strength.clamp(0.0, 1.0),
                    lines.clamp(16.0, 1080.0)
                ));
                body.push_str(&format!(
                    "    let {v} = vec4<f32>({inp}.rgb * {v}_scan, {inp}.a);\n"
                ));
            }
            ShaderNodeKind::Posterize { levels } => {
                let inp = upstream_var(nid, "in").unwrap_or_else(|| "src_col".into());
                let lv = levels.clamp(2.0, 32.0);
                body.push_str(&format!(
                    "    let {v} = vec4<f32>(floor({inp}.rgb * {lv:.4} + 0.5) / {lv:.4}, {inp}.a);\n"
                ));
            }
            ShaderNodeKind::FresnelRim { power, color } => {
                let pw = power.clamp(0.5, 8.0);
                body.push_str(&format!(
                    "    let {v}_d = clamp(length(uv - vec2<f32>(0.5, 0.5)) * 1.4142, 0.0, 1.0);\n"
                ));
                body.push_str(&format!("    let {v}_f = pow({v}_d, {pw:.4});\n"));
                body.push_str(&format!(
                    "    let {v} = vec4<f32>({:.4} * {v}_f, {:.4} * {v}_f, {:.4} * {v}_f, 1.0);\n",
                    color.r, color.g, color.b
                ));
            }
            ShaderNodeKind::Mix { factor } => {
                let a = upstream_var(nid, "a").unwrap_or_else(|| "src_col".into());
                let b = upstream_var(nid, "b").unwrap_or_else(|| "src_col".into());
                body.push_str(&format!(
                    "    let {v} = mix({a}, {b}, {:.4});\n",
                    factor.clamp(0.0, 1.0)
                ));
            }
            ShaderNodeKind::Add { gain } => {
                let a = upstream_var(nid, "a").unwrap_or_else(|| "src_col".into());
                let b = upstream_var(nid, "b").unwrap_or_else(|| "vec4<f32>(0.0)".into());
                body.push_str(&format!(
                    "    let {v} = vec4<f32>(max({a}.rgb + {b}.rgb * {:.4}, vec3<f32>(0.0)), {a}.a);\n",
                    gain.clamp(0.0, 3.0)
                ));
            }
            ShaderNodeKind::Multiply => {
                let a = upstream_var(nid, "a").unwrap_or_else(|| "src_col".into());
                let b = upstream_var(nid, "b").unwrap_or_else(|| "vec4<f32>(1.0)".into());
                body.push_str(&format!(
                    "    let {v} = vec4<f32>({a}.rgb * {b}.rgb, {a}.a);\n"
                ));
            }
            ShaderNodeKind::OutputColor => {
                let inp = upstream_var(nid, "in").unwrap_or_else(|| "src_col".into());
                body.push_str(&format!("    let {v} = {inp};\n"));
                final_var = v.clone();
            }
        }
    }

    let wgsl = format!(
        r#"// Auto-generated by ve-core v13.0 #70 Visual WGSL Shader Graph
struct VisualShaderUniforms {{
    dims: vec4<u32>,
    params: vec4<f32>, // x=time_sec, y=blend_opacity, z=reserved, w=reserved
}};

@group(0) @binding(0) var<storage, read> src_rgba: array<vec4<f32>>;
@group(0) @binding(1) var<storage, read_write> dst_rgba: array<vec4<f32>>;
@group(0) @binding(2) var<uniform> u: VisualShaderUniforms;

fn hash21(p: vec2<f32>) -> f32 {{
    let p2 = fract(p * vec2<f32>(123.34, 456.21));
    let d = dot(p2, p2 + vec2<f32>(45.32, 45.32));
    return fract((p2.x + d) * (p2.y + d));
}}

fn hex_edge(p: vec2<f32>, t: f32) -> f32 {{
    let q = vec2<f32>(p.x * 1.1547, p.y + 0.5 * floor(p.x * 1.1547));
    let f = abs(fract(q) - vec2<f32>(0.5, 0.5));
    let edge = smoothstep(0.36, 0.49, max(f.x, f.y));
    let pulse = 0.65 + 0.35 * sin(t * 4.0 + p.x * 0.5 + p.y * 0.5);
    return edge * pulse;
}}

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {{
    let w = u.dims.x;
    let h = u.dims.y;
    if (gid.x >= w || gid.y >= h) {{
        return;
    }}
    let idx = gid.y * w + gid.x;
    let uv = vec2<f32>((f32(gid.x) + 0.5) / f32(max(w, 1u)), (f32(gid.y) + 0.5) / f32(max(h, 1u)));
    let src_col = src_rgba[idx];
{body}    let blended = mix(src_col, {final_var}, clamp(u.params.y, 0.0, 1.0));
    dst_rgba[idx] = vec4<f32>(max(blended.rgb, vec3<f32>(0.0)), clamp(blended.a, 0.0, 1.0));
}}
"#
    );

    Ok(wgsl)
}

// ============================================================================
// #71: Voronoi 破砕（3D/2D 破壊シミュレーション）＆ 流体-剛体・クロス連成物理
// ============================================================================

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VoronoiFracturePreset {
    #[default]
    GlassShatter,
    ConcreteImpact,
    TitleExplosion,
    RadialBlast,
}

impl VoronoiFracturePreset {
    pub const ALL: &'static [Self] = &[
        Self::GlassShatter,
        Self::ConcreteImpact,
        Self::TitleExplosion,
        Self::RadialBlast,
    ];

    pub fn display_name(self) -> &'static str {
        match self {
            Self::GlassShatter => "💎 ガラス粉砕 (Glass Shatter)",
            Self::ConcreteImpact => "🧱 コンクリート衝撃破壊 (Concrete)",
            Self::TitleExplosion => "💥 タイトル爆散 (Title Explosion)",
            Self::RadialBlast => "🌀 ラジアルブラスト (Radial Blast)",
        }
    }
}

/// タイムライン上の Voronoi 破砕アイテム設定（`ItemKind::VoronoiFracture`）
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VoronoiFractureConfig {
    #[serde(default)]
    pub preset: VoronoiFracturePreset,
    #[serde(default = "default_frac_seed")]
    pub seed: u64,
    #[serde(default = "default_frac_cells")]
    pub cell_count: u32,
    /// 衝撃中心（正規化 0..1）
    #[serde(default = "default_frac_center")]
    pub impact_center: [f32; 2],
    /// 破砕開始時刻（クリップ内秒）
    #[serde(default = "default_frac_impact_time")]
    pub impact_time_sec: f32,
    #[serde(default = "default_frac_blast")]
    pub blast_force: f32,
    #[serde(default = "default_frac_gravity")]
    pub gravity_px_s2: f32,
    #[serde(default = "default_frac_ang")]
    pub angular_impulse: f32,
    #[serde(default = "default_frac_drag")]
    pub drag: f32,
    /// 疑似 3D シャード押し出し厚み (px)
    #[serde(default = "default_frac_depth")]
    pub extrude_3d_depth: f32,
    #[serde(default = "default_frac_floor")]
    pub floor_y_norm: f32,
    #[serde(default = "default_frac_restitution")]
    pub restitution: f32,
    #[serde(default = "default_frac_w")]
    pub width: f32,
    #[serde(default = "default_frac_h")]
    pub height: f32,
    #[serde(default = "default_frac_color")]
    pub base_color: RgbaColor,
    #[serde(default = "default_frac_glow")]
    pub edge_glow_color: RgbaColor,
    /// #58 流体速度場との連成強度 (0.0..=2.0)
    #[serde(default = "default_frac_coupling")]
    pub fluid_coupling_strength: f32,
}

fn default_frac_seed() -> u64 {
    13071
}
fn default_frac_cells() -> u32 {
    20
}
fn default_frac_center() -> [f32; 2] {
    [0.5, 0.5]
}
fn default_frac_impact_time() -> f32 {
    0.35
}
fn default_frac_blast() -> f32 {
    340.0
}
fn default_frac_gravity() -> f32 {
    780.0
}
fn default_frac_ang() -> f32 {
    5.5
}
fn default_frac_drag() -> f32 {
    0.18
}
fn default_frac_depth() -> f32 {
    10.0
}
fn default_frac_floor() -> f32 {
    0.92
}
fn default_frac_restitution() -> f32 {
    0.42
}
fn default_frac_w() -> f32 {
    480.0
}
fn default_frac_h() -> f32 {
    280.0
}
fn default_frac_color() -> RgbaColor {
    RgbaColor {
        r: 0.72,
        g: 0.88,
        b: 1.0,
        a: 0.92,
    }
}
fn default_frac_glow() -> RgbaColor {
    RgbaColor {
        r: 1.0,
        g: 0.65,
        b: 0.25,
        a: 1.0,
    }
}
fn default_frac_coupling() -> f32 {
    0.65
}

impl Default for VoronoiFractureConfig {
    fn default() -> Self {
        Self {
            preset: VoronoiFracturePreset::GlassShatter,
            seed: default_frac_seed(),
            cell_count: default_frac_cells(),
            impact_center: default_frac_center(),
            impact_time_sec: default_frac_impact_time(),
            blast_force: default_frac_blast(),
            gravity_px_s2: default_frac_gravity(),
            angular_impulse: default_frac_ang(),
            drag: default_frac_drag(),
            extrude_3d_depth: default_frac_depth(),
            floor_y_norm: default_frac_floor(),
            restitution: default_frac_restitution(),
            width: default_frac_w(),
            height: default_frac_h(),
            base_color: default_frac_color(),
            edge_glow_color: default_frac_glow(),
            fluid_coupling_strength: default_frac_coupling(),
        }
    }
}

impl VoronoiFractureConfig {
    pub fn from_preset(preset: VoronoiFracturePreset) -> Self {
        let mut cfg = Self {
            preset,
            ..Self::default()
        };
        match preset {
            VoronoiFracturePreset::GlassShatter => {
                cfg.cell_count = 26;
                cfg.blast_force = 320.0;
                cfg.gravity_px_s2 = 760.0;
                cfg.base_color = RgbaColor {
                    r: 0.76,
                    g: 0.92,
                    b: 1.0,
                    a: 0.88,
                };
            }
            VoronoiFracturePreset::ConcreteImpact => {
                cfg.cell_count = 16;
                cfg.blast_force = 240.0;
                cfg.gravity_px_s2 = 1120.0;
                cfg.extrude_3d_depth = 16.0;
                cfg.base_color = RgbaColor {
                    r: 0.56,
                    g: 0.54,
                    b: 0.52,
                    a: 1.0,
                };
            }
            VoronoiFracturePreset::TitleExplosion => {
                cfg.cell_count = 32;
                cfg.blast_force = 520.0;
                cfg.gravity_px_s2 = 420.0;
                cfg.base_color = RgbaColor {
                    r: 0.98,
                    g: 0.78,
                    b: 0.24,
                    a: 1.0,
                };
                cfg.edge_glow_color = RgbaColor {
                    r: 1.0,
                    g: 0.32,
                    b: 0.12,
                    a: 1.0,
                };
            }
            VoronoiFracturePreset::RadialBlast => {
                cfg.cell_count = 24;
                cfg.blast_force = 440.0;
                cfg.gravity_px_s2 = 160.0;
                cfg.angular_impulse = 8.5;
                cfg.base_color = RgbaColor {
                    r: 0.42,
                    g: 0.86,
                    b: 0.96,
                    a: 0.95,
                };
            }
        }
        cfg
    }
}

/// シーン全体の #58 Navier-Stokes 流体 → 剛体/クロス/破砕連成物理設定
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FluidCouplingConfig {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub fluid_source_item_id: Option<ItemId>,
    #[serde(default = "default_one")]
    pub wind_drag_gain: f32,
    #[serde(default = "default_coupling_lift")]
    pub turbulence_lift: f32,
    #[serde(default = "default_true")]
    pub affect_cloth: bool,
    #[serde(default = "default_true")]
    pub affect_fracture: bool,
}

fn default_coupling_lift() -> f32 {
    0.45
}
fn default_true() -> bool {
    true
}

impl Default for FluidCouplingConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            fluid_source_item_id: None,
            wind_drag_gain: 1.0,
            turbulence_lift: default_coupling_lift(),
            affect_cloth: true,
            affect_fracture: true,
        }
    }
}

/// 2D Voronoi 凸多角形セル（正規化座標 `[0..1, 0..1]`）
#[derive(Debug, Clone, PartialEq)]
pub struct VoronoiCell2D {
    pub cell_id: usize,
    pub site: [f32; 2],
    pub polygon: Vec<[f32; 2]>,
    pub centroid: [f32; 2],
    pub area: f32,
}

/// ある時刻における破砕シャードの物理状態
#[derive(Debug, Clone, PartialEq)]
pub struct FractureShardState {
    pub cell_id: usize,
    /// 重心位置（ローカル px 空間）
    pub pos_px: [f32; 2],
    pub z_offset: f32,
    pub vel_px: [f32; 2],
    pub angle_rad: f32,
    pub angular_vel: f32,
    /// 重心基準の凸多角形頂点（px）
    pub polygon_local_px: Vec<[f32; 2]>,
    pub heat_glow: f32,
}

fn lcg_next_f32(state: &mut u64) -> f32 {
    *state = state
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    let bits = ((*state >> 40) & 0x00FF_FFFF) as u32;
    bits as f32 / 16_777_216.0
}

fn clip_polygon_half_plane(
    poly: &[[f32; 2]],
    mid: [f32; 2],
    normal_to_keep: [f32; 2],
) -> Vec<[f32; 2]> {
    if poly.is_empty() {
        return Vec::new();
    }
    let signed_dist = |p: [f32; 2]| -> f32 {
        (p[0] - mid[0]) * normal_to_keep[0] + (p[1] - mid[1]) * normal_to_keep[1]
    };
    let mut out = Vec::with_capacity(poly.len() + 1);
    let n = poly.len();
    for i in 0..n {
        let a = poly[i];
        let b = poly[(i + 1) % n];
        let da = signed_dist(a);
        let db = signed_dist(b);
        let a_in = da >= -1e-6;
        let b_in = db >= -1e-6;
        if a_in && b_in {
            out.push(b);
        } else if a_in && !b_in {
            let t = (da / (da - db).max(1e-7)).clamp(0.0, 1.0);
            out.push([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]);
        } else if !a_in && b_in {
            let t = (da / (da - db).min(-1e-7)).clamp(0.0, 1.0);
            out.push([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]);
            out.push(b);
        }
    }
    out
}

/// Sutherland-Hodgman 半平面クリッピングによる厳密 2D Voronoi 凸多角形分割（全セル面積和 = 1.0）
pub fn generate_voronoi_cells_2d(
    seed: u64,
    cell_count: u32,
    impact_center: [f32; 2],
) -> Vec<VoronoiCell2D> {
    let n = cell_count.clamp(4, 64) as usize;
    let mut rng = seed ^ 0x9E37_79B9_7F4A_7C15;
    let cx = impact_center[0].clamp(0.05, 0.95);
    let cy = impact_center[1].clamp(0.05, 0.95);

    // 衝撃点付近にやや密にシード点を配置しつつ全域をカバー
    let mut sites = Vec::with_capacity(n);
    for i in 0..n {
        let u = lcg_next_f32(&mut rng);
        let v = lcg_next_f32(&mut rng);
        let (sx, sy) = if i < n / 3 {
            let ang = (i as f32 / (n / 3).max(1) as f32) * TAU + u * 0.4;
            let rad = 0.06 + v * 0.24;
            (
                (cx + ang.cos() * rad).clamp(0.03, 0.97),
                (cy + ang.sin() * rad).clamp(0.03, 0.97),
            )
        } else {
            (0.04 + u * 0.92, 0.04 + v * 0.92)
        };
        sites.push([sx, sy]);
    }

    let unit_square = vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
    let mut cells = Vec::with_capacity(n);

    for (i, &si) in sites.iter().enumerate() {
        let mut poly = unit_square.clone();
        for (j, &sj) in sites.iter().enumerate() {
            if i == j {
                continue;
            }
            let mid = [(si[0] + sj[0]) * 0.5, (si[1] + sj[1]) * 0.5];
            let dir = [si[0] - sj[0], si[1] - sj[1]];
            if dir[0] * dir[0] + dir[1] * dir[1] < 1e-8 {
                continue;
            }
            poly = clip_polygon_half_plane(&poly, mid, dir);
            if poly.len() < 3 {
                break;
            }
        }
        if poly.len() < 3 {
            continue;
        }
        // Shoelace 公式で面積・重心を厳密計算
        let mut area2 = 0.0f32;
        let mut gx = 0.0f32;
        let mut gy = 0.0f32;
        let m = poly.len();
        for k in 0..m {
            let a = poly[k];
            let b = poly[(k + 1) % m];
            let cross = a[0] * b[1] - b[0] * a[1];
            area2 += cross;
            gx += (a[0] + b[0]) * cross;
            gy += (a[1] + b[1]) * cross;
        }
        let area = (area2 * 0.5).abs();
        if area < 1e-6 {
            continue;
        }
        let centroid = [gx / (3.0 * area2), gy / (3.0 * area2)];
        cells.push(VoronoiCell2D {
            cell_id: i,
            site: si,
            polygon: poly,
            centroid,
            area,
        });
    }
    cells
}

/// 決定論 60Hz Voronoi 破砕物理シミュレータ（#58 流体速度場外力連成対応）
pub fn simulate_voronoi_fracture_at_time(
    cfg: &VoronoiFractureConfig,
    fluid_cfg: Option<&FluidSimConfig>,
    time_sec: f32,
) -> Vec<FractureShardState> {
    let cells = generate_voronoi_cells_2d(cfg.seed, cfg.cell_count, cfg.impact_center);
    let w = cfg.width.clamp(32.0, 4096.0);
    let h = cfg.height.clamp(32.0, 4096.0);
    let impact_px = [cfg.impact_center[0] * w, cfg.impact_center[1] * h];
    let floor_y = cfg.floor_y_norm.clamp(0.4, 1.4) * h;

    let elapsed = (time_sec - cfg.impact_time_sec).max(0.0);
    let dt = 1.0 / 60.0f32;
    let steps = ((elapsed / dt).floor() as usize).min(360);

    // 流体連成が有効なら代表フレームの流体速度場を 1 回だけ評価して全ステップへ適用（高速・決定論）
    let fluid_field = fluid_cfg
        .filter(|_| cfg.fluid_coupling_strength > 0.01 && steps > 0)
        .map(|fc| simulate_fluid_2d_at_time(fc, time_sec.max(0.05)));

    let mut states = Vec::with_capacity(cells.len());
    for cell in &cells {
        let cx = cell.centroid[0] * w;
        let cy = cell.centroid[1] * h;
        let local_poly: Vec<[f32; 2]> = cell
            .polygon
            .iter()
            .map(|p| [p[0] * w - cx, p[1] * h - cy])
            .collect();

        let dx = cx - impact_px[0];
        let dy = cy - impact_px[1];
        let dist = (dx * dx + dy * dy).sqrt().max(6.0);
        let max_r = (w * w + h * h).sqrt() * 0.5;
        let falloff = (1.0 - (dist / max_r).clamp(0.0, 0.92)).max(0.18);
        let dir_x = dx / dist;
        let dir_y = dy / dist;

        let mut rng = cfg.seed ^ ((cell.cell_id as u64 + 1).wrapping_mul(0x517C_C1B7_2722_0A95));
        let jitter = 0.75 + lcg_next_f32(&mut rng) * 0.5;
        let ang_sign = if lcg_next_f32(&mut rng) >= 0.5 {
            1.0
        } else {
            -1.0
        };

        let mut pos = [cx, cy];
        let mut vel = if steps > 0 {
            [
                dir_x * cfg.blast_force * falloff * jitter,
                dir_y * cfg.blast_force * falloff * jitter - cfg.blast_force * 0.22 * falloff,
            ]
        } else {
            [0.0, 0.0]
        };
        let mut angle = 0.0f32;
        let mut ang_vel = if steps > 0 {
            ang_sign * cfg.angular_impulse * falloff * jitter
        } else {
            0.0
        };
        let mut z_off = 0.0f32;
        let z_vel = if steps > 0 {
            (0.4 + falloff) * 0.65
        } else {
            0.0
        };

        let drag_mul = (1.0 - cfg.drag.clamp(0.0, 0.95) * dt).clamp(0.85, 1.0);
        let rest = cfg.restitution.clamp(0.0, 0.95);

        for _ in 0..steps {
            // 流体速度場 (u, v)＋密度サンプリングによる外力連成
            if let Some(ref field) = fluid_field
                && field.width > 0
                && field.height > 0
            {
                let u = (pos[0] / w).clamp(0.0, 0.999);
                let v = (pos[1] / h).clamp(0.0, 0.999);
                let gx = ((u * field.width as f32) as usize).min(field.width - 1);
                let gy = ((v * field.height as f32) as usize).min(field.height - 1);
                let fi = gy * field.width + gx;
                let dens = field.density[fi].clamp(0.0, 2.0);
                let fu = field.u.get(fi).copied().unwrap_or(0.0);
                let fv = field.v.get(fi).copied().unwrap_or(0.0);
                // 煙・爆風の Navier-Stokes 速度場 (u, v) ＋ 対流上昇外力
                let fx = (fu * 240.0 + (u - 0.5) * 320.0 * dens) * cfg.fluid_coupling_strength;
                let fy = (fv * 240.0 - (140.0 + 280.0 * dens)) * cfg.fluid_coupling_strength;
                vel[0] += fx * dt;
                vel[1] += fy * dt;
            }

            vel[1] += cfg.gravity_px_s2 * dt;
            vel[0] *= drag_mul;
            vel[1] *= drag_mul;
            pos[0] += vel[0] * dt;
            pos[1] += vel[1] * dt;
            angle += ang_vel * dt;
            ang_vel *= drag_mul;
            z_off += z_vel * dt;

            if pos[1] > floor_y {
                pos[1] = floor_y;
                if vel[1] > 0.0 {
                    vel[1] = -vel[1] * rest;
                    vel[0] *= 0.84;
                    ang_vel *= 0.78;
                }
            }
        }

        let heat_glow = if steps == 0 {
            0.0
        } else {
            ((-elapsed * 2.2).exp() * falloff).clamp(0.0, 1.0)
        };

        states.push(FractureShardState {
            cell_id: cell.cell_id,
            pos_px: pos,
            z_offset: z_off,
            vel_px: vel,
            angle_rad: angle,
            angular_vel: ang_vel,
            polygon_local_px: local_poly,
            heat_glow,
        });
    }

    states
}

/// #58 流体密度・対流場から PBD クロス設定へ連成風力を合成した有効クロス設定を生成する
pub fn couple_cloth_config_with_fluid(
    cloth_cfg: &ClothSimConfig,
    fluid_cfg: &FluidSimConfig,
    coupling: &FluidCouplingConfig,
    time_sec: f32,
) -> ClothSimConfig {
    if !coupling.enabled || !coupling.affect_cloth {
        return cloth_cfg.clone();
    }
    let field = simulate_fluid_2d_at_time(fluid_cfg, time_sec.max(0.05));
    let avg_density = if field.density.is_empty() {
        0.0
    } else {
        field.density.iter().sum::<f32>() / field.density.len() as f32
    };
    let mut coupled = cloth_cfg.clone();
    let gain = coupling.wind_drag_gain.clamp(0.0, 4.0);
    let lift = coupling.turbulence_lift.clamp(0.0, 2.0);
    coupled.wind_strength =
        (cloth_cfg.wind_strength + avg_density * 220.0 * gain).clamp(0.0, 800.0);
    coupled.wind_turbulence =
        (cloth_cfg.wind_turbulence + avg_density * 1.4 * lift).clamp(0.0, 3.0);
    coupled
}

/// Voronoi 破砕の代表中心揺れ（カメラショック＆スケール）を 1-Undo キーフレームへベイクする
pub fn build_fracture_bake_keyframes_command(
    item_id: ItemId,
    cfg: &VoronoiFractureConfig,
    start_sec: f64,
    duration_sec: f64,
    fps: FrameRate,
) -> EditCommand {
    let steps = 12usize;
    let dur = duration_sec.clamp(0.2, 10.0);
    let fps_f = fps.as_f64().max(1.0);
    let mut cmds = Vec::new();
    for s in 0..=steps {
        let local_t = dur * (s as f64 / steps as f64);
        let frame_idx = ((start_sec + local_t) * fps_f).round() as i64;
        let t_global = RationalTime::from_frame(frame_idx, fps);
        let elapsed = (local_t as f32 - cfg.impact_time_sec).max(0.0);
        let shock = if elapsed > 0.0 {
            (-elapsed * 8.0).exp() * (elapsed * 42.0).sin() * (cfg.blast_force * 0.035)
        } else {
            0.0
        };
        cmds.push(EditCommand::SetKeyframe {
            item_id,
            property: "rotation_deg".into(),
            keyframe: Keyframe {
                time: t_global,
                value: shock,
                interpolation: Interpolation::Linear,
            },
        });
    }
    EditCommand::Batch {
        label: "v13.0 Voronoi 破砕衝撃キーフレームベイク".into(),
        commands: cmds,
    }
}

// ============================================================================
// #72: フォトリアル・カメラ合成（深度/法線マップ駆動 3D リライティング ＆ OpenEXR 16-bit Multi-Channel）
// ============================================================================

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExrCompressionMode {
    #[default]
    None,
    Rle,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExrChannelKind {
    #[default]
    BeautyRgba,
    DepthZ,
    NormalRgb,
    Alpha,
}

impl ExrChannelKind {
    pub const ALL: &'static [Self] =
        &[Self::BeautyRgba, Self::DepthZ, Self::NormalRgb, Self::Alpha];

    pub fn label(self) -> &'static str {
        match self {
            Self::BeautyRgba => "Beauty (RGBA)",
            Self::DepthZ => "Z-Depth (Z)",
            Self::NormalRgb => "World Normal (N.xyz)",
            Self::Alpha => "Alpha (A)",
        }
    }
}

/// OpenEXR 2.0 互換 16-bit Half-Float マルチチャンネルフレーム（Beauty RGBA + Z-Depth + Normal XYZ）
#[derive(Debug, Clone, PartialEq)]
pub struct ExrMultiChannelFrame {
    pub width: u32,
    pub height: u32,
    pub compression: ExrCompressionMode,
    /// リニア RGBA (`[r, g, b, a]`)
    pub beauty_rgba: Vec<[f32; 4]>,
    /// カメラ深度 (`0.0` = 最前面 〜 `10.0` = 遠景)
    pub depth_z: Vec<f32>,
    /// 正規化法線ベクトル (`[-1..1, -1..1, -1..1]`)
    pub normal_xyz: Vec<[f32; 3]>,
}

impl ExrMultiChannelFrame {
    /// テスト・プレビュー用のフォトリアル 3D 球体＋背景 G-Buffer (Beauty / Z-Depth / Normal) をプロシージャル生成する
    pub fn synthetic_studio_sphere(width: u32, height: u32) -> Self {
        let w = width.clamp(8, 2048);
        let h = height.clamp(8, 2048);
        let n = (w as usize) * (h as usize);
        let mut beauty_rgba = vec![[0.08, 0.10, 0.14, 1.0]; n];
        let mut depth_z = vec![4.5f32; n];
        let mut normal_xyz = vec![[0.0, 0.0, 1.0]; n];
        let min_dim = w.min(h) as f32;
        let cx = w as f32 * 0.5;
        let cy = h as f32 * 0.5;
        let rad = min_dim * 0.34;
        for y in 0..h {
            for x in 0..w {
                let idx = (y * w + x) as usize;
                let dx = (x as f32 + 0.5 - cx) / rad;
                let dy = (cy - (y as f32 + 0.5)) / rad;
                let r2 = dx * dx + dy * dy;
                if r2 <= 1.0 {
                    let nz = (1.0 - r2).sqrt();
                    normal_xyz[idx] = [dx, dy, nz];
                    depth_z[idx] = 2.0 - nz * 0.9;
                    beauty_rgba[idx] = [0.68, 0.54, 0.44, 1.0];
                } else {
                    let bg_grad = y as f32 / h as f32;
                    beauty_rgba[idx] = [
                        0.06 + bg_grad * 0.08,
                        0.08 + bg_grad * 0.10,
                        0.14 + bg_grad * 0.14,
                        1.0,
                    ];
                }
            }
        }
        Self {
            width: w,
            height: h,
            compression: ExrCompressionMode::Rle,
            beauty_rgba,
            depth_z,
            normal_xyz,
        }
    }
}

/// 3D ポストリライティング用ポイント／ディレクショナルライト
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RelightLight3D {
    #[serde(default = "default_true")]
    pub enabled: bool,
    /// 正規化画面座標 `[x (0..1), y (0..1), z (高さ 0.05..2.0)]`
    #[serde(default = "default_relight_pos")]
    pub position_norm: [f32; 3],
    #[serde(default = "default_relight_color")]
    pub color: RgbaColor,
    #[serde(default = "default_relight_intensity")]
    pub intensity: f32,
    #[serde(default = "default_relight_spec")]
    pub specular_power: f32,
}

fn default_relight_pos() -> [f32; 3] {
    [0.28, 0.25, 0.65]
}
fn default_relight_color() -> RgbaColor {
    RgbaColor {
        r: 1.0,
        g: 0.86,
        b: 0.68,
        a: 1.0,
    }
}
fn default_relight_intensity() -> f32 {
    1.35
}
fn default_relight_spec() -> f32 {
    32.0
}

impl Default for RelightLight3D {
    fn default() -> Self {
        Self {
            enabled: true,
            position_norm: default_relight_pos(),
            color: default_relight_color(),
            intensity: default_relight_intensity(),
            specular_power: default_relight_spec(),
        }
    }
}

/// v13.0 #72: 深度/法線マップ駆動 3D リライティング ＆ OpenEXR 16-bit Multi-Channel 合成設定
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PhotoRelightConfig {
    #[serde(default)]
    pub enabled: bool,
    /// 読み込む OpenEXR 16-bit Multi-Channel ファイルパス（未指定時はフレーム輝度勾配から G-Buffer 自動推定）
    #[serde(default)]
    pub exr_path: Option<String>,
    #[serde(default = "default_relight_lights")]
    pub lights: Vec<RelightLight3D>,
    #[serde(default = "default_relight_ambient")]
    pub ambient_strength: f32,
    #[serde(default = "default_one")]
    pub normal_strength: f32,
    /// Z-Depth フォーカス距離 (`0.5..=6.0`)
    #[serde(default = "default_depth_focus")]
    pub depth_focus_z: f32,
    /// 深度ボケ強度 (`0.0..=1.0`)
    #[serde(default = "default_depth_bokeh")]
    pub depth_bokeh_strength: f32,
    /// Z-Depth 大気フォグ強度 (`0.0..=1.0`)
    #[serde(default = "default_depth_fog")]
    pub depth_fog_strength: f32,
    #[serde(default = "default_vol_fog_color")]
    pub depth_fog_color: RgbaColor,
    #[serde(default = "default_true")]
    pub composite_exr_beauty_over_scene: bool,
}

fn default_relight_lights() -> Vec<RelightLight3D> {
    vec![
        RelightLight3D::default(),
        RelightLight3D {
            enabled: true,
            position_norm: [0.80, 0.35, 0.55],
            color: RgbaColor {
                r: 0.36,
                g: 0.74,
                b: 1.0,
                a: 1.0,
            },
            intensity: 0.85,
            specular_power: 24.0,
        },
    ]
}
fn default_relight_ambient() -> f32 {
    0.35
}
fn default_depth_focus() -> f32 {
    1.6
}
fn default_depth_bokeh() -> f32 {
    0.25
}
fn default_depth_fog() -> f32 {
    0.18
}

impl Default for PhotoRelightConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            exr_path: None,
            lights: default_relight_lights(),
            ambient_strength: default_relight_ambient(),
            normal_strength: 1.0,
            depth_focus_z: default_depth_focus(),
            depth_bokeh_strength: default_depth_bokeh(),
            depth_fog_strength: default_depth_fog(),
            depth_fog_color: default_vol_fog_color(),
            composite_exr_beauty_over_scene: true,
        }
    }
}

/// OpenEXR RLE 圧縮（OpenEXR 仕様準拠: バイト分離並び替え → 差分 Predictor → PackBits RLE）
fn exr_rle_compress(raw: &[u8]) -> Vec<u8> {
    if raw.is_empty() {
        return Vec::new();
    }
    // 1. 偶数/奇数バイト並び替え（half-float 上位/下位バイトを分離して圧縮率向上）
    let mut reordered = vec![0u8; raw.len()];
    let half_len = raw.len().div_ceil(2);
    for (i, &b) in raw.iter().enumerate() {
        if i % 2 == 0 {
            reordered[i / 2] = b;
        } else {
            reordered[half_len + i / 2] = b;
        }
    }
    // 2. 差分 Predictor
    let mut pred = vec![0u8; reordered.len()];
    pred[0] = reordered[0];
    for i in 1..reordered.len() {
        let diff = (reordered[i] as i32) - (reordered[i - 1] as i32) + 128;
        pred[i] = (diff & 0xFF) as u8;
    }
    // 3. OpenEXR PackBits RLE (count >= 0 => run of count+1; count < 0 => -count literals)
    let mut out = Vec::with_capacity(pred.len());
    let mut i = 0usize;
    while i < pred.len() {
        let mut run = 1usize;
        while i + run < pred.len() && run < 127 && pred[i + run] == pred[i] {
            run += 1;
        }
        if run >= 3 {
            out.push((run - 1) as u8);
            out.push(pred[i]);
            i += run;
        } else {
            let start = i;
            let mut lit = 0usize;
            while i < pred.len() && lit < 127 {
                if i + 2 < pred.len() && pred[i] == pred[i + 1] && pred[i] == pred[i + 2] {
                    break;
                }
                i += 1;
                lit += 1;
            }
            if lit == 0 {
                lit = 1;
                i += 1;
            }
            out.push((-(lit as i8)) as u8);
            out.extend_from_slice(&pred[start..start + lit]);
        }
    }
    out
}

/// OpenEXR RLE 伸長（`exr_rle_compress` の完全逆変換）
fn exr_rle_decompress(compressed: &[u8], expected_len: usize) -> Result<Vec<u8>, String> {
    let mut pred = Vec::with_capacity(expected_len);
    let mut i = 0usize;
    while i < compressed.len() && pred.len() < expected_len {
        let ctrl = compressed[i] as i8;
        i += 1;
        if ctrl >= 0 {
            let run_len = (ctrl as usize) + 1;
            if i >= compressed.len() {
                return Err("truncated EXR RLE run byte".into());
            }
            let val = compressed[i];
            i += 1;
            for _ in 0..run_len {
                if pred.len() < expected_len {
                    pred.push(val);
                }
            }
        } else {
            let lit_len = (-(ctrl as i32)) as usize;
            if i + lit_len > compressed.len() {
                return Err("truncated EXR RLE literal bytes".into());
            }
            let take = lit_len.min(expected_len - pred.len());
            pred.extend_from_slice(&compressed[i..i + take]);
            i += lit_len;
        }
    }
    if pred.len() != expected_len {
        return Err(format!(
            "EXR RLE decoded length mismatch: got {}, expected {expected_len}",
            pred.len()
        ));
    }
    // Predictor 逆変換
    let mut reordered = vec![0u8; expected_len];
    if expected_len > 0 {
        reordered[0] = pred[0];
        for k in 1..expected_len {
            let val = (reordered[k - 1] as i32) + (pred[k] as i32) - 128;
            reordered[k] = (val & 0xFF) as u8;
        }
    }
    // バイト並び替え逆変換
    let mut raw = vec![0u8; expected_len];
    let half_len = expected_len.div_ceil(2);
    for (k, slot) in raw.iter_mut().enumerate() {
        *slot = if k % 2 == 0 {
            reordered[k / 2]
        } else {
            reordered[half_len + k / 2]
        };
    }
    Ok(raw)
}

/// Pure-Rust OpenEXR 2.0 互換 16-bit Half-Float マルチチャンネル（A/B/G/N.x/N.y/N.z/R/Z）エンコーダ
pub fn encode_openexr_half_multichannel(frame: &ExrMultiChannelFrame) -> Result<Vec<u8>, String> {
    let w = frame.width as usize;
    let h = frame.height as usize;
    let count = w * h;
    if w == 0 || h == 0 {
        return Err("EXR dimensions must be non-zero".into());
    }
    if frame.beauty_rgba.len() != count
        || frame.depth_z.len() != count
        || frame.normal_xyz.len() != count
    {
        return Err("EXR channel buffer sizes do not match width*height".into());
    }

    // OpenEXR 仕様ではチャンネルは ASCII 辞書順に格納する
    let channel_names = ["A", "B", "G", "N.x", "N.y", "N.z", "R", "Z"];
    let mut out = Vec::with_capacity(count * channel_names.len() * 2 + 512);

    // マジックナンバー + バージョン 2 (single-part scanline)
    out.extend_from_slice(&[0x76, 0x2F, 0x31, 0x01]);
    out.extend_from_slice(&2u32.to_le_bytes());

    let push_attr = |buf: &mut Vec<u8>, name: &str, ty: &str, value: &[u8]| {
        buf.extend_from_slice(name.as_bytes());
        buf.push(0);
        buf.extend_from_slice(ty.as_bytes());
        buf.push(0);
        buf.extend_from_slice(&(value.len() as u32).to_le_bytes());
        buf.extend_from_slice(value);
    };

    // channels (chlist)
    let mut chlist = Vec::new();
    for ch in channel_names {
        chlist.extend_from_slice(ch.as_bytes());
        chlist.push(0);
        chlist.extend_from_slice(&1i32.to_le_bytes()); // HALF = 1
        chlist.push(0); // pLinear
        chlist.extend_from_slice(&[0u8; 3]); // reserved
        chlist.extend_from_slice(&1i32.to_le_bytes()); // xSampling
        chlist.extend_from_slice(&1i32.to_le_bytes()); // ySampling
    }
    chlist.push(0); // chlist 終端
    push_attr(&mut out, "channels", "chlist", &chlist);

    let comp_byte = match frame.compression {
        ExrCompressionMode::None => 0u8,
        ExrCompressionMode::Rle => 1u8,
    };
    push_attr(&mut out, "compression", "compression", &[comp_byte]);

    let mut box2i = Vec::with_capacity(16);
    box2i.extend_from_slice(&0i32.to_le_bytes());
    box2i.extend_from_slice(&0i32.to_le_bytes());
    box2i.extend_from_slice(&((w as i32) - 1).to_le_bytes());
    box2i.extend_from_slice(&((h as i32) - 1).to_le_bytes());
    push_attr(&mut out, "dataWindow", "box2i", &box2i);
    push_attr(&mut out, "displayWindow", "box2i", &box2i);
    push_attr(&mut out, "lineOrder", "lineOrder", &[0u8]); // INCREASING_Y
    push_attr(&mut out, "pixelAspectRatio", "float", &1.0f32.to_le_bytes());
    let mut swc = Vec::with_capacity(8);
    swc.extend_from_slice(&0.0f32.to_le_bytes());
    swc.extend_from_slice(&0.0f32.to_le_bytes());
    push_attr(&mut out, "screenWindowCenter", "v2f", &swc);
    push_attr(
        &mut out,
        "screenWindowWidth",
        "float",
        &1.0f32.to_le_bytes(),
    );
    out.push(0); // ヘッダ終端

    // スキャンラインオフセットテーブルのプレースホルダ確保
    let offset_table_pos = out.len();
    out.resize(offset_table_pos + h * 8, 0);

    let mut raw_line = Vec::with_capacity(w * channel_names.len() * 2);
    for y in 0..h {
        let line_offset = out.len() as u64;
        out[offset_table_pos + y * 8..offset_table_pos + (y + 1) * 8]
            .copy_from_slice(&line_offset.to_le_bytes());

        raw_line.clear();
        let row_start = y * w;
        // A, B, G, N.x, N.y, N.z, R, Z の順で各チャンネルの全 X ピクセルを連続格納
        for ch_idx in 0..channel_names.len() {
            for x in 0..w {
                let idx = row_start + x;
                let val = match ch_idx {
                    0 => frame.beauty_rgba[idx][3],
                    1 => frame.beauty_rgba[idx][2],
                    2 => frame.beauty_rgba[idx][1],
                    3 => frame.normal_xyz[idx][0],
                    4 => frame.normal_xyz[idx][1],
                    5 => frame.normal_xyz[idx][2],
                    6 => frame.beauty_rgba[idx][0],
                    _ => frame.depth_z[idx],
                };
                raw_line.extend_from_slice(&f32_to_f16_le(val));
            }
        }

        let payload = match frame.compression {
            ExrCompressionMode::None => raw_line.clone(),
            ExrCompressionMode::Rle => {
                let comp = exr_rle_compress(&raw_line);
                if comp.len() < raw_line.len() {
                    comp
                } else {
                    raw_line.clone()
                }
            }
        };

        out.extend_from_slice(&(y as i32).to_le_bytes());
        out.extend_from_slice(&(payload.len() as u32).to_le_bytes());
        out.extend_from_slice(&payload);
    }

    Ok(out)
}

/// Pure-Rust OpenEXR 2.0 互換 16-bit Half-Float マルチチャンネルデコーダ
pub fn decode_openexr_half_multichannel(bytes: &[u8]) -> Result<ExrMultiChannelFrame, String> {
    if bytes.len() < 16 || bytes[0..4] != [0x76, 0x2F, 0x31, 0x01] {
        return Err("invalid OpenEXR magic header".into());
    }
    let version = u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]) & 0xFF;
    if version != 2 {
        return Err(format!("unsupported OpenEXR version: {version}"));
    }

    let read_cstr = |pos: &mut usize| -> Result<String, String> {
        let start = *pos;
        while *pos < bytes.len() && bytes[*pos] != 0 {
            *pos += 1;
        }
        if *pos >= bytes.len() {
            return Err("unterminated EXR header string".into());
        }
        let s = String::from_utf8_lossy(&bytes[start..*pos]).into_owned();
        *pos += 1;
        Ok(s)
    };

    let mut pos = 8usize;
    let mut channels: Vec<(String, i32)> = Vec::new();
    let mut compression = ExrCompressionMode::None;
    let mut width = 0u32;
    let mut height = 0u32;
    let mut min_y = 0i32;

    while pos < bytes.len() {
        if bytes[pos] == 0 {
            pos += 1;
            break;
        }
        let attr_name = read_cstr(&mut pos)?;
        let _attr_type = read_cstr(&mut pos)?;
        if pos + 4 > bytes.len() {
            return Err("truncated EXR attribute size".into());
        }
        let attr_size =
            u32::from_le_bytes([bytes[pos], bytes[pos + 1], bytes[pos + 2], bytes[pos + 3]])
                as usize;
        pos += 4;
        if pos + attr_size > bytes.len() {
            return Err("truncated EXR attribute payload".into());
        }
        let val = &bytes[pos..pos + attr_size];
        pos += attr_size;

        match attr_name.as_str() {
            "channels" => {
                let mut cp = 0usize;
                while cp < val.len() && val[cp] != 0 {
                    let s0 = cp;
                    while cp < val.len() && val[cp] != 0 {
                        cp += 1;
                    }
                    let cname = String::from_utf8_lossy(&val[s0..cp]).into_owned();
                    cp += 1; // null
                    if cp + 16 > val.len() {
                        return Err("truncated EXR chlist entry".into());
                    }
                    let pixel_type =
                        i32::from_le_bytes([val[cp], val[cp + 1], val[cp + 2], val[cp + 3]]);
                    cp += 16;
                    channels.push((cname, pixel_type));
                }
            }
            "compression" if !val.is_empty() => {
                compression = match val[0] {
                    0 => ExrCompressionMode::None,
                    1 => ExrCompressionMode::Rle,
                    other => return Err(format!("unsupported EXR compression code: {other}")),
                };
            }
            "dataWindow" if val.len() >= 16 => {
                let x0 = i32::from_le_bytes([val[0], val[1], val[2], val[3]]);
                let y0 = i32::from_le_bytes([val[4], val[5], val[6], val[7]]);
                let x1 = i32::from_le_bytes([val[8], val[9], val[10], val[11]]);
                let y1 = i32::from_le_bytes([val[12], val[13], val[14], val[15]]);
                if x1 < x0 || y1 < y0 {
                    return Err("invalid EXR dataWindow".into());
                }
                width = (x1 - x0 + 1) as u32;
                height = (y1 - y0 + 1) as u32;
                min_y = y0;
            }
            _ => {}
        }
    }

    if width == 0 || height == 0 || channels.is_empty() {
        return Err("EXR missing valid dataWindow or channels".into());
    }
    let w = width as usize;
    let h = height as usize;
    if pos + h * 8 > bytes.len() {
        return Err("truncated EXR scanline offset table".into());
    }

    let bytes_per_pixel_total: usize = channels
        .iter()
        .map(|(_, pt)| if *pt == 1 { 2 } else { 4 })
        .sum();
    let expected_raw_len = w * bytes_per_pixel_total;

    let mut beauty_rgba = vec![[0.0, 0.0, 0.0, 1.0]; w * h];
    let mut depth_z = vec![2.0f32; w * h];
    let mut normal_xyz = vec![[0.0, 0.0, 1.0]; w * h];

    for line_i in 0..h {
        let off_pos = pos + line_i * 8;
        let line_off = u64::from_le_bytes([
            bytes[off_pos],
            bytes[off_pos + 1],
            bytes[off_pos + 2],
            bytes[off_pos + 3],
            bytes[off_pos + 4],
            bytes[off_pos + 5],
            bytes[off_pos + 6],
            bytes[off_pos + 7],
        ]) as usize;
        if line_off + 8 > bytes.len() {
            return Err("EXR scanline offset out of bounds".into());
        }
        let y_coord = i32::from_le_bytes([
            bytes[line_off],
            bytes[line_off + 1],
            bytes[line_off + 2],
            bytes[line_off + 3],
        ]);
        let packed_len = u32::from_le_bytes([
            bytes[line_off + 4],
            bytes[line_off + 5],
            bytes[line_off + 6],
            bytes[line_off + 7],
        ]) as usize;
        let data_start = line_off + 8;
        if data_start + packed_len > bytes.len() {
            return Err("truncated EXR scanline payload".into());
        }
        let packed = &bytes[data_start..data_start + packed_len];
        let raw = if compression == ExrCompressionMode::Rle && packed_len < expected_raw_len {
            exr_rle_decompress(packed, expected_raw_len)?
        } else if packed_len == expected_raw_len {
            packed.to_vec()
        } else {
            return Err("EXR scanline payload size mismatch".into());
        };

        let y = (y_coord - min_y).clamp(0, (h - 1) as i32) as usize;
        let row_start = y * w;
        let mut cursor = 0usize;
        for (cname, pt) in &channels {
            let elem_bytes = if *pt == 1 { 2 } else { 4 };
            for x in 0..w {
                let val = if *pt == 1 {
                    f16_le_to_f32([raw[cursor], raw[cursor + 1]])
                } else {
                    f32::from_le_bytes([
                        raw[cursor],
                        raw[cursor + 1],
                        raw[cursor + 2],
                        raw[cursor + 3],
                    ])
                };
                cursor += elem_bytes;
                let idx = row_start + x;
                match cname.as_str() {
                    "R" => beauty_rgba[idx][0] = val,
                    "G" => beauty_rgba[idx][1] = val,
                    "B" => beauty_rgba[idx][2] = val,
                    "A" => beauty_rgba[idx][3] = val,
                    "Z" => depth_z[idx] = val,
                    "N.x" => normal_xyz[idx][0] = val,
                    "N.y" => normal_xyz[idx][1] = val,
                    "N.z" => normal_xyz[idx][2] = val,
                    _ => {}
                }
            }
        }
    }

    Ok(ExrMultiChannelFrame {
        width,
        height,
        compression,
        beauty_rgba,
        depth_z,
        normal_xyz,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn v130_skinned_mesh_lbs_morph_and_glb_roundtrip() {
        let mesh = build_humanoid_skinned_mesh(SkinnedCharPreset::StylizedVtuberVrm);
        assert_eq!(mesh.bones.len(), 12);
        assert_eq!(mesh.morph_targets.len(), 6);

        // GLB バイナリ往復（JOINTS_0 / WEIGHTS_0 / skins / targets）
        let glb = encode_skinned_mesh_to_glb(&mesh);
        assert_eq!(&glb[0..4], b"glTF");
        let parsed = parse_gltf_or_vrm_skinned(&glb, None).unwrap();
        assert_eq!(parsed.vertices.len(), mesh.vertices.len());
        assert_eq!(parsed.bones.len(), mesh.bones.len());
        assert_eq!(parsed.morph_targets.len(), mesh.morph_targets.len());

        // LBS ＆ モーフ適用で頂点が実際に変形する
        let mut cfg_rest = SkinnedCharacter3DConfig {
            pose_preset: SkinnedCharPosePreset::CustomPose,
            ..SkinnedCharacter3DConfig::default()
        };
        cfg_rest.morph_weights.clear();
        let rest_mesh = evaluate_skinned_mesh_lbs(&parsed, &cfg_rest, 0.0);

        let mut cfg_posed = cfg_rest.clone();
        cfg_posed
            .bone_rotations_deg
            .insert("RightUpperArm".into(), [0.0, 0.0, 65.0]);
        cfg_posed.morph_weights.insert("A".into(), 1.0);
        let posed_mesh = evaluate_skinned_mesh_lbs(&parsed, &cfg_posed, 0.5);
        assert_ne!(rest_mesh.vertices, posed_mesh.vertices);
    }

    #[test]
    fn v130_visual_shader_graph_compiles_all_five_presets_to_wgsl() {
        for &preset in ShaderGraphPreset::ALL {
            let g = VisualShaderGraphConfig::from_preset(preset);
            let wgsl = compile_visual_shader_graph_to_wgsl(&g).unwrap();
            assert!(wgsl.contains("@compute @workgroup_size(8, 8, 1)"));
            assert!(wgsl.contains("dst_rgba[idx]"));
        }
    }

    #[test]
    fn v130_voronoi_cells_partition_unit_square_and_simulate_deterministically() {
        let cells = generate_voronoi_cells_2d(42, 24, [0.5, 0.5]);
        assert!(cells.len() >= 18);
        let total_area: f32 = cells.iter().map(|c| c.area).sum();
        assert!(
            (total_area - 1.0).abs() < 1e-3,
            "Voronoi cells must partition unit square cleanly, got area={total_area}"
        );

        let cfg = VoronoiFractureConfig::from_preset(VoronoiFracturePreset::TitleExplosion);
        let fluid = FluidSimConfig::default();
        let s1 = simulate_voronoi_fracture_at_time(&cfg, Some(&fluid), 0.9);
        let s2 = simulate_voronoi_fracture_at_time(&cfg, Some(&fluid), 0.9);
        assert_eq!(s1, s2);
        let s0 = simulate_voronoi_fracture_at_time(&cfg, Some(&fluid), 0.1);
        assert_ne!(s0[0].pos_px, s1[0].pos_px);
    }

    #[test]
    fn v130_openexr_16bit_multichannel_none_and_rle_roundtrip() {
        for mode in [ExrCompressionMode::None, ExrCompressionMode::Rle] {
            let mut frame = ExrMultiChannelFrame::synthetic_studio_sphere(48, 32);
            frame.compression = mode;
            let bytes = encode_openexr_half_multichannel(&frame).unwrap();
            assert_eq!(&bytes[0..4], &[0x76, 0x2F, 0x31, 0x01]);
            let decoded = decode_openexr_half_multichannel(&bytes).unwrap();
            assert_eq!(decoded.width, 48);
            assert_eq!(decoded.height, 32);
            assert_eq!(decoded.compression, mode);
            for i in 0..(48 * 32) {
                assert!((decoded.depth_z[i] - frame.depth_z[i]).abs() < 1e-2);
                assert!((decoded.normal_xyz[i][2] - frame.normal_xyz[i][2]).abs() < 1e-2);
                assert!((decoded.beauty_rgba[i][0] - frame.beauty_rgba[i][0]).abs() < 1e-2);
            }
        }
    }
}

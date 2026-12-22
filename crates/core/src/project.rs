use crate::animation::{CubicBezier, Keyframe, evaluate_track};
use crate::camera::{Camera3D, Transform3D};
use crate::lipsync::{CharacterSpriteConfig, PhonemeSegment};
use crate::preset::ColorPalette;
use crate::time::{FrameRate, RationalTime};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;
use uuid::Uuid;

fn default_one_f32() -> f32 {
    1.0
}

fn default_transition_softness() -> f32 {
    0.08
}

pub type AssetId = Uuid;
pub type SceneId = Uuid;
pub type LayerId = Uuid;
pub type ItemId = Uuid;
pub type EffectId = Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct RgbaColor {
    /// sRGB 0.0..=1.0
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl RgbaColor {
    pub const WHITE: Self = Self {
        r: 1.0,
        g: 1.0,
        b: 1.0,
        a: 1.0,
    };
    pub const BLACK: Self = Self {
        r: 0.0,
        g: 0.0,
        b: 0.0,
        a: 1.0,
    };
    pub const TRANSPARENT: Self = Self {
        r: 0.0,
        g: 0.0,
        b: 0.0,
        a: 0.0,
    };

    /// `#RRGGBB` または `#RRGGBBAA`（先頭 `#` 任意）を `RgbaColor` へ変換する
    pub fn from_hex(hex: &str) -> Option<Self> {
        let s = hex.trim().strip_prefix('#').unwrap_or(hex.trim());
        match s.len() {
            6 => {
                let r = u8::from_str_radix(&s[0..2], 16).ok()?;
                let g = u8::from_str_radix(&s[2..4], 16).ok()?;
                let b = u8::from_str_radix(&s[4..6], 16).ok()?;
                Some(Self {
                    r: f32::from(r) / 255.0,
                    g: f32::from(g) / 255.0,
                    b: f32::from(b) / 255.0,
                    a: 1.0,
                })
            }
            8 => {
                let r = u8::from_str_radix(&s[0..2], 16).ok()?;
                let g = u8::from_str_radix(&s[2..4], 16).ok()?;
                let b = u8::from_str_radix(&s[4..6], 16).ok()?;
                let a = u8::from_str_radix(&s[6..8], 16).ok()?;
                Some(Self {
                    r: f32::from(r) / 255.0,
                    g: f32::from(g) / 255.0,
                    b: f32::from(b) / 255.0,
                    a: f32::from(a) / 255.0,
                })
            }
            _ => None,
        }
    }

    pub fn to_hex_rgb(self) -> String {
        format!(
            "#{:02x}{:02x}{:02x}",
            (self.r.clamp(0.0, 1.0) * 255.0).round() as u8,
            (self.g.clamp(0.0, 1.0) * 255.0).round() as u8,
            (self.b.clamp(0.0, 1.0) * 255.0).round() as u8
        )
    }

    pub fn to_hex_rgba(self) -> String {
        format!(
            "#{:02x}{:02x}{:02x}{:02x}",
            (self.r.clamp(0.0, 1.0) * 255.0).round() as u8,
            (self.g.clamp(0.0, 1.0) * 255.0).round() as u8,
            (self.b.clamp(0.0, 1.0) * 255.0).round() as u8,
            (self.a.clamp(0.0, 1.0) * 255.0).round() as u8
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Transform2D {
    pub x: f32,
    pub y: f32,
    pub scale_x: f32,
    pub scale_y: f32,
    pub rotation_deg: f32,
    pub opacity: f32,
}

impl Default for Transform2D {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            scale_x: 1.0,
            scale_y: 1.0,
            rotation_deg: 0.0,
            opacity: 1.0,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BlendMode {
    #[default]
    Normal,
    Add,
    Multiply,
    Screen,
}

/// トラックマット（アルファ／ルミナンスおよび各反転）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TrackMatteMode {
    Alpha,
    AlphaInverted,
    Luma,
    LumaInverted,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrackMatte {
    pub mode: TrackMatteMode,
    pub source_layer_index: usize,
}

/// テキストの文字ごとアニメーター（仕様書 2.2）
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct TextAnimator {
    pub enabled: bool,
    /// 各文字の出現前オフセット（出現完了時に 0 へ補間）
    pub start_offset_x: f32,
    pub start_offset_y: f32,
    /// 各文字の出現前スケール（出現完了時に 1.0 へ補間）
    pub start_scale: f32,
    /// 各文字の出現前回転角（度）
    pub start_rotation_deg: f32,
    /// 各文字の出現前不透明度（出現完了時に 1.0 へ補間）
    pub start_opacity: f32,
    /// 1文字あたりの出現ディレイ（秒）
    pub delay_per_char_sec: f32,
    /// 1文字あたりのアニメーション時間（秒）
    pub duration_per_char_sec: f32,
    pub easing: CubicBezier,
}

impl Default for TextAnimator {
    fn default() -> Self {
        Self {
            enabled: false,
            start_offset_x: 0.0,
            start_offset_y: 28.0,
            start_scale: 0.7,
            start_rotation_deg: 0.0,
            start_opacity: 0.0,
            delay_per_char_sec: 0.06,
            duration_per_char_sec: 0.35,
            easing: CubicBezier::EASE_OUT,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MediaKind {
    Video,
    Audio,
    Image,
    Font,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AssetRef {
    pub id: AssetId,
    pub name: String,
    pub kind: MediaKind,
    /// プロジェクトフォルダ基準の相対パス（優先解決）
    pub relative_path: Option<PathBuf>,
    /// 別ドライブ等でのフォールバック絶対パス
    pub fallback_absolute_path: Option<PathBuf>,
    /// プロジェクト収集（assets/へコピー済み）かどうか
    pub collected: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EffectNode {
    pub id: EffectId,
    pub effect_type: String,
    pub enabled: bool,
    pub params: BTreeMap<String, f32>,
}

/// 音声 DSP エフェクトノード（Utsbox Audio Effect 相当）
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AudioEffectNode {
    pub id: EffectId,
    /// `"low_cut"`, `"high_cut"`, `"eq_3band"`, `"compressor"`, `"limiter"`, `"delay"`, `"reverb"`, `"radio_voice"`
    pub effect_type: String,
    pub enabled: bool,
    pub params: BTreeMap<String, f32>,
}

impl AudioEffectNode {
    pub fn with_defaults(effect_type: impl Into<String>) -> Self {
        let effect_type = effect_type.into();
        let mut params = BTreeMap::new();
        match effect_type.as_str() {
            "low_cut" => {
                params.insert("cutoff_hz".into(), 100.0);
            }
            "high_cut" => {
                params.insert("cutoff_hz".into(), 8000.0);
            }
            "eq_3band" => {
                params.insert("low_db".into(), 0.0);
                params.insert("mid_db".into(), 0.0);
                params.insert("high_db".into(), 0.0);
            }
            "compressor" => {
                params.insert("threshold_db".into(), -18.0);
                params.insert("ratio".into(), 4.0);
                params.insert("makeup_db".into(), 3.0);
            }
            "limiter" => {
                params.insert("ceiling_db".into(), -1.0);
            }
            "delay" => {
                params.insert("delay_ms".into(), 240.0);
                params.insert("feedback".into(), 0.35);
                params.insert("mix".into(), 0.3);
            }
            "reverb" => {
                params.insert("room_size".into(), 0.55);
                params.insert("damping".into(), 0.4);
                params.insert("mix".into(), 0.25);
            }
            "radio_voice" => {
                params.insert("drive".into(), 2.5);
                params.insert("mix".into(), 0.85);
            }
            "noise_reduction" => {
                params.insert("strength".into(), 0.75);
                params.insert("noise_floor_db".into(), -42.0);
                params.insert("smoothing".into(), 0.65);
            }
            "de_esser" => {
                params.insert("freq_hz".into(), 6500.0);
                params.insert("threshold_db".into(), -22.0);
                params.insert("reduction_db".into(), -9.0);
            }
            "spatial_3d" => {
                params.insert("azimuth_deg".into(), 0.0);
                params.insert("elevation_deg".into(), 0.0);
                params.insert("distance".into(), 1.5);
                params.insert("room_mix".into(), 0.15);
            }
            "multiband_comp" => {
                params.insert("low_thresh_db".into(), -20.0);
                params.insert("mid_thresh_db".into(), -18.0);
                params.insert("high_thresh_db".into(), -22.0);
                params.insert("ratio".into(), 3.0);
                params.insert("makeup_db".into(), 2.0);
            }
            "true_peak_limiter" => {
                params.insert("ceiling_dbtp".into(), -1.0);
                params.insert("release_ms".into(), 60.0);
            }
            "hum_remove" => {
                params.insert("base_hz".into(), 50.0);
                params.insert("harmonics".into(), 5.0);
                params.insert("q".into(), 28.0);
                params.insert("mix".into(), 1.0);
            }
            "declick" => {
                params.insert("sensitivity".into(), 4.5);
                params.insert("max_click_samples".into(), 8.0);
            }
            "dereverb" => {
                params.insert("strength".into(), 0.55);
                params.insert("decay_ms".into(), 160.0);
                params.insert("floor_db".into(), -24.0);
            }
            _ => {}
        }
        Self {
            id: Uuid::new_v4(),
            effect_type,
            enabled: true,
            params,
        }
    }
}

/// 字幕リッチ装飾スタイル（縁取り・ドロップシャドウ・座布団背景）
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct TextStyle {
    #[serde(default)]
    pub outline_width: f32,
    #[serde(default = "default_black_color")]
    pub outline_color: RgbaColor,
    #[serde(default)]
    pub shadow_offset: [f32; 2],
    #[serde(default)]
    pub shadow_blur: f32,
    #[serde(default = "default_shadow_color")]
    pub shadow_color: RgbaColor,
    #[serde(default)]
    pub box_enabled: bool,
    #[serde(default = "default_box_color")]
    pub box_color: RgbaColor,
    #[serde(default = "default_box_padding")]
    pub box_padding: [f32; 2],
    #[serde(default = "default_box_radius")]
    pub box_radius: f32,
}

fn default_black_color() -> RgbaColor {
    RgbaColor::BLACK
}

fn default_shadow_color() -> RgbaColor {
    RgbaColor {
        r: 0.0,
        g: 0.0,
        b: 0.0,
        a: 0.65,
    }
}

fn default_box_color() -> RgbaColor {
    RgbaColor {
        r: 0.05,
        g: 0.06,
        b: 0.09,
        a: 0.72,
    }
}

fn default_box_padding() -> [f32; 2] {
    [16.0, 10.0]
}

fn default_box_radius() -> f32 {
    10.0
}

impl Default for TextStyle {
    fn default() -> Self {
        Self {
            outline_width: 0.0,
            outline_color: default_black_color(),
            shadow_offset: [0.0, 0.0],
            shadow_blur: 0.0,
            shadow_color: default_shadow_color(),
            box_enabled: false,
            box_color: default_box_color(),
            box_padding: default_box_padding(),
            box_radius: default_box_radius(),
        }
    }
}

/// 動画・音声の再生速度・ループ・ソース尺設定（AviUtl2 再生速度＆時間制御相当）
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PlaybackSettings {
    /// 再生倍率（正: 通常/倍速/スロー、負: 逆再生。0.0 は静止）
    #[serde(default = "default_one_f32")]
    pub speed: f32,
    #[serde(default)]
    pub loop_playback: bool,
    /// 既知の元素材長（ループ折り返し・逆再生基準に使用）
    #[serde(default)]
    pub source_duration: Option<RationalTime>,
    /// v2.0 #22: スロー再生時のオプティカルフロー中間フレーム補間を有効化
    #[serde(default)]
    pub optical_flow_interp: bool,
}

impl Default for PlaybackSettings {
    fn default() -> Self {
        Self {
            speed: 1.0,
            loop_playback: false,
            source_duration: None,
            optical_flow_interp: false,
        }
    }
}

/// AviUtl2 シーンチェンジ（トランジション）種別
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TransitionKind {
    CrossFade,
    WipeLeft,
    WipeRight,
    WipeUp,
    WipeDown,
    SlideLeft,
    SlideRight,
    Flash,
    RandomLines,
}

impl TransitionKind {
    pub const ALL: [Self; 9] = [
        Self::CrossFade,
        Self::WipeLeft,
        Self::WipeRight,
        Self::WipeUp,
        Self::WipeDown,
        Self::SlideLeft,
        Self::SlideRight,
        Self::Flash,
        Self::RandomLines,
    ];

    pub fn display_name(self) -> &'static str {
        match self {
            Self::CrossFade => "クロスフェード",
            Self::WipeLeft => "ワイプ (左→右)",
            Self::WipeRight => "ワイプ (右→左)",
            Self::WipeUp => "ワイプ (上→下)",
            Self::WipeDown => "ワイプ (下→上)",
            Self::SlideLeft => "スライドイン (左)",
            Self::SlideRight => "スライドイン (右)",
            Self::Flash => "発光 (フラッシュ)",
            Self::RandomLines => "ランダムライン",
        }
    }
}

/// AviUtl2風フィルタオブジェクトの適用範囲
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "mode", rename_all = "snake_case")]
pub enum FilterTargetScope {
    /// 直上（または直下）の1レイヤーのみ
    ImmediateLayer,
    /// 指定したレイヤー数分へ適用
    LayerRange { count: usize },
    /// 以降の全対象レイヤーへ適用
    AllRemaining,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ShapeKind {
    Rectangle,
    RoundedRectangle,
    Ellipse,
}

/// v0.9 #16: 決定論的パーティクルプリセット種別
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ParticlePreset {
    #[default]
    Confetti,
    Snow,
    Sparks,
    LightOrbs,
    SpeedLines,
    ActionLines,
}

impl ParticlePreset {
    pub const ALL: &'static [Self] = &[
        Self::Confetti,
        Self::Snow,
        Self::Sparks,
        Self::LightOrbs,
        Self::SpeedLines,
        Self::ActionLines,
    ];

    pub fn display_name(self) -> &'static str {
        match self {
            Self::Confetti => "🎊 紙吹雪 (Confetti)",
            Self::Snow => "❄ 雪 (Snow)",
            Self::Sparks => "✨ 火花 (Sparks)",
            Self::LightOrbs => "🌟 光粒・ボケ玉 (Light Orbs)",
            Self::SpeedLines => "⚡ 集中線 (Speed Lines)",
            Self::ActionLines => "💨 スピードライン (Action Lines)",
        }
    }
}

/// v0.9 #16: 決定論的シード 2D/3D パーティクルエミッター設定
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ParticleConfig {
    pub preset: ParticlePreset,
    pub seed: u64,
    pub count: u32,
    pub speed: f32,
    pub size_px: f32,
    pub spread_deg: f32,
    pub gravity: f32,
    pub wind_x: f32,
    pub lifetime_sec: f32,
    pub color_primary: RgbaColor,
    pub color_secondary: RgbaColor,
    /// 0.0=完全2D, 1.0=強めのZ奥行きサイズ＆不透明度パララックス
    pub depth_3d: f32,
}

impl Default for ParticleConfig {
    fn default() -> Self {
        Self::for_preset(ParticlePreset::Confetti)
    }
}

impl ParticleConfig {
    pub fn for_preset(preset: ParticlePreset) -> Self {
        match preset {
            ParticlePreset::Confetti => Self {
                preset,
                seed: 202609,
                count: 90,
                speed: 220.0,
                size_px: 14.0,
                spread_deg: 60.0,
                gravity: 240.0,
                wind_x: 35.0,
                lifetime_sec: 3.5,
                color_primary: RgbaColor {
                    r: 1.0,
                    g: 0.34,
                    b: 0.45,
                    a: 1.0,
                },
                color_secondary: RgbaColor {
                    r: 0.25,
                    g: 0.82,
                    b: 1.0,
                    a: 1.0,
                },
                depth_3d: 0.65,
            },
            ParticlePreset::Snow => Self {
                preset,
                seed: 1001,
                count: 140,
                speed: 95.0,
                size_px: 8.0,
                spread_deg: 25.0,
                gravity: 40.0,
                wind_x: 28.0,
                lifetime_sec: 6.0,
                color_primary: RgbaColor::WHITE,
                color_secondary: RgbaColor {
                    r: 0.78,
                    g: 0.90,
                    b: 1.0,
                    a: 0.85,
                },
                depth_3d: 0.85,
            },
            ParticlePreset::Sparks => Self {
                preset,
                seed: 7777,
                count: 110,
                speed: 520.0,
                size_px: 6.0,
                spread_deg: 110.0,
                gravity: 420.0,
                wind_x: 0.0,
                lifetime_sec: 1.4,
                color_primary: RgbaColor {
                    r: 1.0,
                    g: 0.92,
                    b: 0.55,
                    a: 1.0,
                },
                color_secondary: RgbaColor {
                    r: 1.0,
                    g: 0.35,
                    b: 0.08,
                    a: 1.0,
                },
                depth_3d: 0.4,
            },
            ParticlePreset::LightOrbs => Self {
                preset,
                seed: 4040,
                count: 45,
                speed: 55.0,
                size_px: 34.0,
                spread_deg: 360.0,
                gravity: -22.0,
                wind_x: 12.0,
                lifetime_sec: 5.5,
                color_primary: RgbaColor {
                    r: 1.0,
                    g: 0.86,
                    b: 0.56,
                    a: 0.65,
                },
                color_secondary: RgbaColor {
                    r: 0.48,
                    g: 0.82,
                    b: 1.0,
                    a: 0.55,
                },
                depth_3d: 0.9,
            },
            ParticlePreset::SpeedLines => Self {
                preset,
                seed: 8888,
                count: 72,
                speed: 18.0,
                size_px: 5.0,
                spread_deg: 360.0,
                gravity: 0.0,
                wind_x: 0.0,
                lifetime_sec: 0.5,
                color_primary: RgbaColor::WHITE,
                color_secondary: RgbaColor {
                    r: 0.15,
                    g: 0.15,
                    b: 0.18,
                    a: 0.9,
                },
                depth_3d: 0.2,
            },
            ParticlePreset::ActionLines => Self {
                preset,
                seed: 9999,
                count: 48,
                speed: 1600.0,
                size_px: 4.5,
                spread_deg: 0.0,
                gravity: 0.0,
                wind_x: 0.0,
                lifetime_sec: 0.8,
                color_primary: RgbaColor::WHITE,
                color_secondary: RgbaColor {
                    r: 0.45,
                    g: 0.88,
                    b: 1.0,
                    a: 0.85,
                },
                depth_3d: 0.5,
            },
        }
    }
}

/// v0.9 #16: ベクターシェイプの塗りつぶし種別
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(tag = "mode", rename_all = "snake_case")]
pub enum VectorFillMode {
    None,
    Solid(RgbaColor),
    LinearGradient {
        start_color: RgbaColor,
        end_color: RgbaColor,
        angle_deg: f32,
    },
}

impl Default for VectorFillMode {
    fn default() -> Self {
        Self::LinearGradient {
            start_color: RgbaColor {
                r: 0.22,
                g: 0.62,
                b: 1.0,
                a: 0.95,
            },
            end_color: RgbaColor {
                r: 0.72,
                g: 0.30,
                b: 0.98,
                a: 0.95,
            },
            angle_deg: 35.0,
        }
    }
}

/// v0.9 #16: 自由ベジェベクターシェイプ（塗り・グラデーション・破線ストローク・トリムパス対応）
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VectorShapeConfig {
    pub width: f32,
    pub height: f32,
    pub closed: bool,
    pub vertices: Vec<MaskVertex>,
    #[serde(default)]
    pub fill: VectorFillMode,
    pub stroke_color: RgbaColor,
    pub stroke_width: f32,
    /// 0 以下で実線、正値で破線ダッシュ長 (px)
    #[serde(default)]
    pub dash_length: f32,
    /// 破線の隙間長 (px)
    #[serde(default)]
    pub dash_gap: f32,
    /// トリムパス開始位置 (0.0..=1.0)
    #[serde(default)]
    pub trim_start: f32,
    /// トリムパス終了位置 (0.0..=1.0)
    #[serde(default = "default_one_f32")]
    pub trim_end: f32,
    /// トリムパスオフセット（周回シフト）
    #[serde(default)]
    pub trim_offset: f32,
}

impl Default for VectorShapeConfig {
    fn default() -> Self {
        Self::star()
    }
}

impl VectorShapeConfig {
    /// 五芒星プリセット
    pub fn star() -> Self {
        let mut verts = Vec::with_capacity(10);
        for i in 0..10 {
            let angle = -std::f32::consts::FRAC_PI_2 + (i as f32) * std::f32::consts::PI / 5.0;
            let r = if i % 2 == 0 { 0.44 } else { 0.19 };
            verts.push(MaskVertex::corner(
                0.5 + angle.cos() * r,
                0.5 + angle.sin() * r,
            ));
        }
        Self {
            width: 360.0,
            height: 360.0,
            closed: true,
            vertices: verts,
            fill: VectorFillMode::default(),
            stroke_color: RgbaColor::WHITE,
            stroke_width: 6.0,
            dash_length: 0.0,
            dash_gap: 0.0,
            trim_start: 0.0,
            trim_end: 1.0,
            trim_offset: 0.0,
        }
    }

    /// 矢印プリセット
    pub fn arrow() -> Self {
        Self {
            width: 420.0,
            height: 220.0,
            closed: true,
            vertices: vec![
                MaskVertex::corner(0.06, 0.34),
                MaskVertex::corner(0.60, 0.34),
                MaskVertex::corner(0.60, 0.12),
                MaskVertex::corner(0.94, 0.50),
                MaskVertex::corner(0.60, 0.88),
                MaskVertex::corner(0.60, 0.66),
                MaskVertex::corner(0.06, 0.66),
            ],
            fill: VectorFillMode::LinearGradient {
                start_color: RgbaColor {
                    r: 1.0,
                    g: 0.52,
                    b: 0.16,
                    a: 1.0,
                },
                end_color: RgbaColor {
                    r: 1.0,
                    g: 0.84,
                    b: 0.22,
                    a: 1.0,
                },
                angle_deg: 0.0,
            },
            stroke_color: RgbaColor::WHITE,
            stroke_width: 5.0,
            dash_length: 0.0,
            dash_gap: 0.0,
            trim_start: 0.0,
            trim_end: 1.0,
            trim_offset: 0.0,
        }
    }

    /// 手描き風ウェーブ下線（開パス・トリムパス演出向け）
    pub fn underline_wave(color: RgbaColor) -> Self {
        Self {
            width: 800.0,
            height: 90.0,
            closed: false,
            vertices: vec![
                MaskVertex {
                    x: 0.04,
                    y: 0.55,
                    in_handle: [0.0, 0.0],
                    out_handle: [0.14, -0.35],
                },
                MaskVertex {
                    x: 0.36,
                    y: 0.50,
                    in_handle: [-0.12, 0.32],
                    out_handle: [0.12, -0.32],
                },
                MaskVertex {
                    x: 0.68,
                    y: 0.52,
                    in_handle: [-0.12, 0.30],
                    out_handle: [0.12, -0.28],
                },
                MaskVertex {
                    x: 0.96,
                    y: 0.45,
                    in_handle: [-0.10, 0.24],
                    out_handle: [0.0, 0.0],
                },
            ],
            fill: VectorFillMode::None,
            stroke_color: color,
            stroke_width: 10.0,
            dash_length: 0.0,
            dash_gap: 0.0,
            trim_start: 0.0,
            trim_end: 1.0,
            trim_offset: 0.0,
        }
    }

    /// 吹き出しプリセット
    pub fn speech_bubble() -> Self {
        Self {
            width: 480.0,
            height: 260.0,
            closed: true,
            vertices: vec![
                MaskVertex::corner(0.10, 0.12),
                MaskVertex::corner(0.90, 0.12),
                MaskVertex::corner(0.90, 0.72),
                MaskVertex::corner(0.36, 0.72),
                MaskVertex::corner(0.20, 0.92),
                MaskVertex::corner(0.24, 0.72),
                MaskVertex::corner(0.10, 0.72),
            ],
            fill: VectorFillMode::Solid(RgbaColor {
                r: 0.98,
                g: 0.98,
                b: 1.0,
                a: 0.95,
            }),
            stroke_color: RgbaColor {
                r: 0.14,
                g: 0.18,
                b: 0.26,
                a: 1.0,
            },
            stroke_width: 7.0,
            dash_length: 0.0,
            dash_gap: 0.0,
            trim_start: 0.0,
            trim_end: 1.0,
            trim_offset: 0.0,
        }
    }

    /// 破線リング（ローディング／強調枠向け）
    pub fn circle_ring() -> Self {
        let r = 0.40_f32;
        let k = 0.552_284_8 * r;
        Self {
            width: 320.0,
            height: 320.0,
            closed: true,
            vertices: vec![
                MaskVertex {
                    x: 0.5,
                    y: 0.5 - r,
                    in_handle: [-k, 0.0],
                    out_handle: [k, 0.0],
                },
                MaskVertex {
                    x: 0.5 + r,
                    y: 0.5,
                    in_handle: [0.0, -k],
                    out_handle: [0.0, k],
                },
                MaskVertex {
                    x: 0.5,
                    y: 0.5 + r,
                    in_handle: [k, 0.0],
                    out_handle: [-k, 0.0],
                },
                MaskVertex {
                    x: 0.5 - r,
                    y: 0.5,
                    in_handle: [0.0, k],
                    out_handle: [0.0, -k],
                },
            ],
            fill: VectorFillMode::None,
            stroke_color: RgbaColor {
                r: 0.26,
                g: 0.92,
                b: 0.85,
                a: 1.0,
            },
            stroke_width: 10.0,
            dash_length: 22.0,
            dash_gap: 12.0,
            trim_start: 0.0,
            trim_end: 1.0,
            trim_offset: 0.0,
        }
    }
}

/// v0.9 #16: シャッター角度ベース サブフレーム合成モーションブラー設定
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct MotionBlurConfig {
    pub enabled: bool,
    /// シャッター角度（0.0..=360.0 度、映画標準 180.0°）
    pub shutter_angle_deg: f32,
    /// シャッター位相（-180.0..=180.0 度、既定 -90.0° で中央揃え）
    pub shutter_phase_deg: f32,
    /// プレビュー時の軽量サブフレーム分割数（1..=8, 既定 3）
    pub preview_samples: u32,
    /// 書き出し時の高品質サブフレーム分割数（1..=16, 既定 8）
    pub export_samples: u32,
}

impl Default for MotionBlurConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            shutter_angle_deg: 180.0,
            shutter_phase_deg: -90.0,
            preview_samples: 3,
            export_samples: 8,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ItemKind {
    Video {
        asset_id: AssetId,
        source_offset: RationalTime,
        volume: f32,
    },
    Audio {
        asset_id: AssetId,
        source_offset: RationalTime,
        volume: f32,
    },
    Image {
        asset_id: AssetId,
    },
    Text {
        content: String,
        font_family: String,
        font_size: f32,
        color: RgbaColor,
        #[serde(default)]
        animator: TextAnimator,
    },
    Shape {
        shape: ShapeKind,
        width: f32,
        height: f32,
        color: RgbaColor,
    },
    /// AviUtl2方式のタイムライン上フィルタオブジェクト（個別エフェクトチェーンとは別系統）
    FilterObject {
        effect_type: String,
        scope: FilterTargetScope,
        params: BTreeMap<String, f32>,
    },
    /// AviUtl2風シーンチェンジ（トランジションオブジェクト）
    Transition {
        transition: TransitionKind,
        scope: FilterTargetScope,
        #[serde(default = "default_transition_softness")]
        softness: f32,
    },
    /// AviUtl2風グループ制御（指定レイヤー数分の位置・拡大率・回転・不透明度を一括制御）
    GroupControl {
        target_layer_count: usize,
    },
    /// Phase 3: PNG差分立ち絵オブジェクト（音量連動／母音連動自動口パク）
    CharacterSprite {
        config: CharacterSpriteConfig,
        width: f32,
        height: f32,
    },
    /// v0.6 #4: オーディオスペクトラム ビジュアライザー（音声レイヤーの周波数帯域バー描画）
    AudioSpectrum {
        linked_audio_layer: usize,
        width: f32,
        height: f32,
        bar_count: usize,
        color: RgbaColor,
        peak_color: RgbaColor,
        sensitivity: f32,
    },
    /// v0.9 #16: 決定論的シード 2D/3D パーティクルエミッター
    ParticleEmitter {
        config: ParticleConfig,
    },
    /// v0.9 #16: 自由ベジェベクターシェイプ（グラデーション塗り・破線・トリムパス対応）
    VectorShape {
        config: VectorShapeConfig,
    },
    /// v3.0 #30: 3D メッシュ / glTF 2.0 モデル / 3D 立体押し出しテキスト（PBR 描画対応）
    Mesh3D {
        config: crate::scene3d::Mesh3DConfig,
    },
    /// v4.0 #35: オフライン・プロシージャル背景ジェネレーター（オーロラ・ボケ・サイバーグリッド等）
    GenerativeBg {
        config: crate::generative::GenerativeBgConfig,
    },
    /// v5.0 #37: 2D スケルトンボーン＆2-Bone IK パペットリグ（二次揺れ対応）
    RiggedPuppet {
        config: Box<crate::rigging::Rig2DConfig>,
    },
    /// v6.0 #41: データ駆動モーショングラフィックス（棒グラフ・折れ線・ドーナツ・KPI カウンター）
    DataChart {
        config: Box<crate::data_viz::DataChartConfig>,
    },
    /// v8.0 #50: SVG `<path>` インポート＆等弧長パスモーフィング
    SvgMorph {
        config: Box<crate::motion_foundry::SvgMorphConfig>,
    },
    /// v9.0 #54: VTuber 2D 三角メッシュ変形（ブレンドシェイプ）・Verlet 物理揺れ・VMC 連携
    VtuberAvatar {
        config: Box<crate::vtuber_rig::VtuberMeshConfig>,
    },
    /// v10.0 #58: 決定論 2D Navier-Stokes 流体シミュレーション（煙・炎・インク・プラズマ）
    FluidSim {
        config: Box<crate::fluid_cloth::FluidSimConfig>,
    },
    /// v10.0 #58: 決定論 PBD クロス物理シミュレーション（バナー・マント・カーテン・旗）
    ClothSim {
        config: Box<crate::fluid_cloth::ClothSimConfig>,
    },
    /// v13.0 #69: スケルタル 3D キャラクター（glTF / VRM スキニング LBS ＋ モーフターゲット表情制御）
    SkinnedCharacter3D {
        config: Box<crate::v130_cinema3d::SkinnedCharacter3DConfig>,
    },
    /// v13.0 #71: Voronoi 破砕（3D/2D 破壊シミュレーション＋流体連成剛体飛散）
    VoronoiFracture {
        config: Box<crate::v130_cinema3d::VoronoiFractureConfig>,
    },
    /// v15.0 #79: 3D ガウシアンスプラッティング（3DGS `.ply`）＆ 簡易 NeRF ボリューム合成
    GaussianSplat3D {
        config: Box<crate::v150_hyperreal::GaussianSplat3DConfig>,
    },
    Precomp {
        scene_id: SceneId,
    },
}

/// オーディオリアクティブ連動対象の周波数帯域
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AudioReactiveBand {
    #[default]
    Rms,
    Low,
    Mid,
    High,
}

/// v0.6 #4: 音声エネルギーに応じて拡大率・Yバウンス・不透明度を自動連動する設定
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct AudioReactiveConfig {
    pub enabled: bool,
    pub linked_audio_layer: usize,
    pub band: AudioReactiveBand,
    pub sensitivity: f32,
    /// エネルギーに応じた拡大率加算量（例: 0.25 で最大 +25% 拡大）
    pub scale_amount: f32,
    /// エネルギーに応じた Y 座標バウンス（px、負値で上方向へ跳ねる）
    pub y_bounce_px: f32,
    /// エネルギーに応じた不透明度ブースト
    pub opacity_amount: f32,
}

impl Default for AudioReactiveConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            linked_audio_layer: 3,
            band: AudioReactiveBand::Low,
            sensitivity: 2.0,
            scale_amount: 0.18,
            y_bounce_px: -24.0,
            opacity_amount: 0.0,
        }
    }
}

/// v0.6 #4: 発話レイヤー（サイドチェイン）に応じて BGM レイヤーを自動減衰するダッキング設定
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct AudioDuckingConfig {
    pub enabled: bool,
    /// 発話（声）が入っているサイドチェイン入力レイヤー
    pub voice_layer_index: usize,
    /// 自動減衰させる BGM レイヤー
    pub bgm_layer_index: usize,
    /// 発話検出の RMS しきい値（既定 0.03）
    pub threshold_rms: f32,
    /// 減衰量 dB（負値、既定 -12.0 dB）
    pub reduction_db: f32,
    /// アタック時間（秒、既定 0.03s）
    pub attack_sec: f32,
    /// リリース時間（秒、既定 0.25s）
    pub release_sec: f32,
}

impl Default for AudioDuckingConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            voice_layer_index: 3,
            bgm_layer_index: 2,
            threshold_rms: 0.03,
            reduction_db: -12.0,
            attack_sec: 0.03,
            release_sec: 0.25,
        }
    }
}

/// v0.7 #8: ベジェマスクの合成モード（加算／減算）
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MaskMode {
    #[default]
    Add,
    Subtract,
}

/// v0.7 #8: 自由ベジェマスクの頂点（アイテムローカル正規化座標 0.0..=1.0）
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct MaskVertex {
    pub x: f32,
    pub y: f32,
    /// 頂点からの相対インハンドル（[0, 0] で鋭角コーナー）
    pub in_handle: [f32; 2],
    /// 頂点からの相対アウトハンドル（[0, 0] で鋭角コーナー）
    pub out_handle: [f32; 2],
}

impl MaskVertex {
    pub fn corner(x: f32, y: f32) -> Self {
        Self {
            x,
            y,
            in_handle: [0.0, 0.0],
            out_handle: [0.0, 0.0],
        }
    }
}

/// v0.7 #8: 閉曲線自由ベジェマスク（フェザー・反転・加算/減算対応）
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BezierMask {
    pub id: Uuid,
    pub name: String,
    pub enabled: bool,
    pub mode: MaskMode,
    pub inverted: bool,
    pub feather_px: f32,
    pub opacity: f32,
    pub vertices: Vec<MaskVertex>,
}

impl BezierMask {
    /// 矩形プリセットマスク（0.15..0.85）
    pub fn rectangle() -> Self {
        Self {
            id: Uuid::new_v4(),
            name: "矩形マスク".to_string(),
            enabled: true,
            mode: MaskMode::Add,
            inverted: false,
            feather_px: 0.0,
            opacity: 1.0,
            vertices: vec![
                MaskVertex::corner(0.15, 0.15),
                MaskVertex::corner(0.85, 0.15),
                MaskVertex::corner(0.85, 0.85),
                MaskVertex::corner(0.15, 0.85),
            ],
        }
    }

    /// 楕円プリセットマスク（3次ベジェ曲線による正確な円近似 κ=0.55228475）
    pub fn ellipse() -> Self {
        let r = 0.38_f32;
        let k = 0.552_284_8 * r;
        Self {
            id: Uuid::new_v4(),
            name: "楕円マスク".to_string(),
            enabled: true,
            mode: MaskMode::Add,
            inverted: false,
            feather_px: 4.0,
            opacity: 1.0,
            vertices: vec![
                MaskVertex {
                    x: 0.5,
                    y: 0.5 - r,
                    in_handle: [-k, 0.0],
                    out_handle: [k, 0.0],
                },
                MaskVertex {
                    x: 0.5 + r,
                    y: 0.5,
                    in_handle: [0.0, -k],
                    out_handle: [0.0, k],
                },
                MaskVertex {
                    x: 0.5,
                    y: 0.5 + r,
                    in_handle: [k, 0.0],
                    out_handle: [-k, 0.0],
                },
                MaskVertex {
                    x: 0.5 - r,
                    y: 0.5,
                    in_handle: [0.0, k],
                    out_handle: [0.0, -k],
                },
            ],
        }
    }

    /// ひし形プリセットマスク
    pub fn diamond() -> Self {
        Self {
            id: Uuid::new_v4(),
            name: "ひし形マスク".to_string(),
            enabled: true,
            mode: MaskMode::Add,
            inverted: false,
            feather_px: 2.0,
            opacity: 1.0,
            vertices: vec![
                MaskVertex::corner(0.5, 0.10),
                MaskVertex::corner(0.90, 0.5),
                MaskVertex::corner(0.5, 0.90),
                MaskVertex::corner(0.10, 0.5),
            ],
        }
    }

    /// 3次ベジェ閉曲線をポリゴン頂点列（正規化座標）へ分割展開する
    pub fn flatten_polygon(&self, samples_per_segment: usize) -> Vec<[f32; 2]> {
        let n = self.vertices.len();
        if n < 3 {
            return Vec::new();
        }
        let steps = samples_per_segment.clamp(2, 64);
        let mut pts = Vec::with_capacity(n * steps);
        for i in 0..n {
            let v0 = self.vertices[i];
            let v1 = self.vertices[(i + 1) % n];
            let p0 = [v0.x, v0.y];
            let p1 = [v0.x + v0.out_handle[0], v0.y + v0.out_handle[1]];
            let p2 = [v1.x + v1.in_handle[0], v1.y + v1.in_handle[1]];
            let p3 = [v1.x, v1.y];
            for s in 0..steps {
                let t = s as f32 / steps as f32;
                let u = 1.0 - t;
                let b0 = u * u * u;
                let b1 = 3.0 * u * u * t;
                let b2 = 3.0 * u * t * t;
                let b3 = t * t * t;
                pts.push([
                    b0 * p0[0] + b1 * p1[0] + b2 * p2[0] + b3 * p3[0],
                    b0 * p0[1] + b1 * p1[1] + b2 * p2[1] + b3 * p3[1],
                ]);
            }
        }
        pts
    }
}

/// v0.7 #8: 1ポイント自動モーショントラッキング設定
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct MotionTrackConfig {
    pub start_time: RationalTime,
    pub end_time: RationalTime,
    /// 何フレームおきに追跡サンプルを取得するか（既定 2 フレーム）
    pub step_frames: u32,
    /// 開始フレームでの追跡アンカー位置（シーン座標 px）
    pub anchor_x: f32,
    pub anchor_y: f32,
    /// テンプレートパッチ半径（px、既定 12）
    pub patch_radius: u32,
    /// フレーム間探索半径（px、既定 28）
    pub search_radius: u32,
}

impl Default for MotionTrackConfig {
    fn default() -> Self {
        Self {
            start_time: RationalTime::ZERO,
            end_time: RationalTime::from_seconds(2.0),
            step_frames: 2,
            anchor_x: 640.0,
            anchor_y: 360.0,
            patch_radius: 12,
            search_radius: 28,
        }
    }
}

/// v0.7 #8: 追跡された1サンプル点
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct TrackPointSample {
    pub time: RationalTime,
    pub x: f32,
    pub y: f32,
    pub confidence: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TimelineItem {
    pub id: ItemId,
    pub name: String,
    pub start: RationalTime,
    pub duration: RationalTime,
    pub transform: Transform2D,
    /// Phase 3: 3D 空間配置（Z座標・3軸回転）
    #[serde(default)]
    pub transform_3d: Transform3D,
    #[serde(default)]
    pub blend_mode: BlendMode,
    /// プロパティ名（"x", "y", "scale_x", "scale_y", "rotation_deg", "opacity", "z", "time_remap"）ごとのキーフレーム列
    #[serde(default)]
    pub keyframes: BTreeMap<String, Vec<Keyframe>>,
    /// TTS / 文字起こし由来の音素タイミング列（立ち絵の母音連動口パク参照用）
    #[serde(default)]
    pub phoneme_segments: Vec<PhonemeSegment>,
    /// オブジェクト個別のAE風エフェクトチェーン
    pub effect_chain: Vec<EffectNode>,
    /// 動画・音声の再生速度・ループ・時間制御設定
    #[serde(default)]
    pub playback: PlaybackSettings,
    /// 字幕のリッチ装飾スタイル（縁取り・シャドウ・座布団背景）
    #[serde(default)]
    pub text_style: TextStyle,
    /// クリップ単位の音声 DSP エフェクトチェーン
    #[serde(default)]
    pub audio_effects: Vec<AudioEffectNode>,
    /// v0.6 #4: オーディオリアクティブ（音声エネルギー連動アニメーション）
    #[serde(default)]
    pub audio_reactive: AudioReactiveConfig,
    /// v0.7 #8: 自由ベジェマスク列（加算・減算・フェザー・反転）
    #[serde(default)]
    pub masks: Vec<BezierMask>,
    /// v0.9 #14: プロパティごとのエクスプレッション式（"x", "y", "scale_x", "rotation_deg", "opacity", "z", "trim_end" 等）
    #[serde(default)]
    pub expressions: BTreeMap<String, String>,
    /// v0.9 #15: モーショングラフィックス テンプレート紐づけメタデータ（Precomp 用）
    #[serde(default)]
    pub template_binding: Option<crate::template::TemplateBinding>,
    /// v1.0 #19: クリップグルーピング／映像・音声リンク識別子（同一 group_id で連動移動・削除）
    #[serde(default)]
    pub group_id: Option<Uuid>,
    /// v2.1 #26: 平面 4 点コーナーピン合成（ホモグラフィ射影変換）
    #[serde(default)]
    pub corner_pin: CornerPinConfig,
    /// v2.1 #28: ワード単位ダイナミック・キネティック字幕設定
    #[serde(default)]
    pub kinetic_subtitle: crate::kinetic_sub::KineticSubtitleConfig,
    /// v5.0 #39: スピードランプ（Time-Remapping 速度曲線）設定
    #[serde(default)]
    pub speed_ramp: crate::speed_ramp::SpeedRampConfig,
    /// v6.0 #42: 非破壊 VFX ペイント / クローンスタンプ / ワイヤー消し / 秘匿ぼかし設定
    #[serde(default)]
    pub vfx_paint: crate::vfx_paint::VfxPaintConfig,
    /// v8.0 #49: エッジ吸着キーフレームロトブラシ設定
    #[serde(default)]
    pub roto_brush: crate::v80_vfx::RotoBrushConfig,
    /// v8.0 #50: テキスト曲線配置（Text-on-Path）設定
    #[serde(default)]
    pub text_on_path: crate::motion_foundry::TextOnPathConfig,
    /// v8.0 #50: ディスプレイスメント／4×4 グリッドワープ設定
    #[serde(default)]
    pub warp_displace: crate::motion_foundry::WarpDisplaceConfig,
    /// v12.0 #68: 縦書き・ルビ・縦中横・JIS 禁則処理タイポグラフィ設定
    #[serde(default)]
    pub vertical_typography: crate::v120_studio::VerticalTypographyConfig,
    /// v12.0 #68: `VectorShape` 幾何学リピーター設定（放射状/グリッド/螺旋/リニア）
    #[serde(default)]
    pub shape_repeater: crate::v120_studio::ShapeRepeaterConfig,
    pub kind: ItemKind,
}

/// v2.1 #26: 平面 4 点コーナーピン（モニター・スマホ・看板への射影合成用正規化四隅座標）
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CornerPinConfig {
    #[serde(default)]
    pub enabled: bool,
    /// 左上 (0..=1)
    #[serde(default = "default_pin_tl")]
    pub tl: [f32; 2],
    /// 右上 (0..=1)
    #[serde(default = "default_pin_tr")]
    pub tr: [f32; 2],
    /// 右下 (0..=1)
    #[serde(default = "default_pin_br")]
    pub br: [f32; 2],
    /// 左下 (0..=1)
    #[serde(default = "default_pin_bl")]
    pub bl: [f32; 2],
    /// エッジのアンチエイリアス／フェザー幅 (px)
    #[serde(default = "default_pin_feather")]
    pub feather_px: f32,
}

fn default_pin_tl() -> [f32; 2] {
    [0.0, 0.0]
}
fn default_pin_tr() -> [f32; 2] {
    [1.0, 0.0]
}
fn default_pin_br() -> [f32; 2] {
    [1.0, 1.0]
}
fn default_pin_bl() -> [f32; 2] {
    [0.0, 1.0]
}
fn default_pin_feather() -> f32 {
    1.0
}

impl Default for CornerPinConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            tl: default_pin_tl(),
            tr: default_pin_tr(),
            br: default_pin_br(),
            bl: default_pin_bl(),
            feather_px: default_pin_feather(),
        }
    }
}

impl TimelineItem {
    pub fn new(
        name: impl Into<String>,
        start: RationalTime,
        duration: RationalTime,
        kind: ItemKind,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            name: name.into(),
            start,
            duration,
            transform: Transform2D::default(),
            transform_3d: Transform3D::default(),
            blend_mode: BlendMode::Normal,
            keyframes: BTreeMap::new(),
            phoneme_segments: Vec::new(),
            effect_chain: Vec::new(),
            playback: PlaybackSettings::default(),
            text_style: TextStyle::default(),
            audio_effects: Vec::new(),
            audio_reactive: AudioReactiveConfig::default(),
            masks: Vec::new(),
            expressions: BTreeMap::new(),
            template_binding: None,
            group_id: None,
            corner_pin: CornerPinConfig::default(),
            kinetic_subtitle: crate::kinetic_sub::KineticSubtitleConfig::default(),
            speed_ramp: crate::speed_ramp::SpeedRampConfig::default(),
            vfx_paint: crate::vfx_paint::VfxPaintConfig::default(),
            roto_brush: crate::v80_vfx::RotoBrushConfig::default(),
            text_on_path: crate::motion_foundry::TextOnPathConfig::default(),
            warp_displace: crate::motion_foundry::WarpDisplaceConfig::default(),
            vertical_typography: crate::v120_studio::VerticalTypographyConfig::default(),
            shape_repeater: crate::v120_studio::ShapeRepeaterConfig::default(),
            kind,
        }
    }

    pub fn end(&self) -> RationalTime {
        self.start + self.duration
    }

    pub fn contains(&self, t: RationalTime) -> bool {
        t >= self.start && t < self.end()
    }

    /// 再生速度・逆再生・ループ・`time_remap` キーフレーム・v5.0 スピードランプを考慮して元素材の参照時刻（秒）を算出する
    pub fn evaluate_source_time_sec(
        &self,
        local_time: RationalTime,
        source_offset: RationalTime,
        fallback_source_dur_sec: Option<f64>,
    ) -> f64 {
        let loop_len = self
            .playback
            .source_duration
            .map(RationalTime::as_seconds)
            .or(fallback_source_dur_sec)
            .filter(|d| *d > 1e-4);

        let raw_sec = if let Some(kfs) = self.keyframes.get("time_remap")
            && !kfs.is_empty()
        {
            f64::from(evaluate_track(
                (local_time + source_offset).as_seconds() as f32,
                kfs,
                local_time,
            ))
        } else if self.speed_ramp.enabled {
            let ramped = crate::speed_ramp::evaluate_speed_ramp_source_time(
                local_time.as_seconds(),
                self.duration.as_seconds(),
                &self.speed_ramp,
            );
            source_offset.as_seconds() + ramped
        } else {
            let speed = f64::from(self.playback.speed);
            if speed < 0.0 {
                let anchor = loop_len.unwrap_or_else(|| self.duration.as_seconds().max(0.0));
                (anchor - local_time.as_seconds() * speed.abs()) + source_offset.as_seconds()
            } else {
                source_offset.as_seconds() + local_time.as_seconds() * speed
            }
        };

        if self.playback.loop_playback
            && let Some(len) = loop_len
        {
            raw_sec.rem_euclid(len)
        } else {
            raw_sec.max(0.0)
        }
    }

    /// 指定グローバル時刻でのアニメーション済み Transform2D を評価する
    pub fn eval_transform(&self, global_time: RationalTime) -> Transform2D {
        let local = global_time - self.start;
        let eval = |prop: &str, base: f32| -> f32 {
            self.keyframes
                .get(prop)
                .map(|kfs| evaluate_track(base, kfs, local))
                .unwrap_or(base)
        };
        Transform2D {
            x: eval("x", self.transform.x),
            y: eval("y", self.transform.y),
            scale_x: eval("scale_x", self.transform.scale_x),
            scale_y: eval("scale_y", self.transform.scale_y),
            rotation_deg: eval("rotation_deg", self.transform.rotation_deg),
            opacity: eval("opacity", self.transform.opacity).clamp(0.0, 1.0),
        }
    }

    /// v8.0 #49: 4 点平面トラッキングでベイクされた `pin_tl_x`〜`pin_bl_y` キーフレームを考慮して
    /// 指定時刻の `CornerPinConfig` を評価する
    pub fn eval_corner_pin(&self, global_time: RationalTime) -> CornerPinConfig {
        let mut pin = self.corner_pin;
        if !pin.enabled {
            return pin;
        }
        let local = global_time - self.start;
        let eval = |prop: &str, base: f32| -> f32 {
            self.keyframes
                .get(prop)
                .map(|kfs| evaluate_track(base, kfs, local))
                .unwrap_or(base)
        };
        pin.tl = [eval("pin_tl_x", pin.tl[0]), eval("pin_tl_y", pin.tl[1])];
        pin.tr = [eval("pin_tr_x", pin.tr[0]), eval("pin_tr_y", pin.tr[1])];
        pin.br = [eval("pin_br_x", pin.br[0]), eval("pin_br_y", pin.br[1])];
        pin.bl = [eval("pin_bl_x", pin.bl[0]), eval("pin_bl_y", pin.bl[1])];
        pin
    }

    /// 指定グローバル時刻でのアニメーション済み Transform3D を評価する
    pub fn eval_transform_3d(&self, global_time: RationalTime) -> Transform3D {
        let local = global_time - self.start;
        let eval = |prop: &str, base: f32| -> f32 {
            self.keyframes
                .get(prop)
                .map(|kfs| evaluate_track(base, kfs, local))
                .unwrap_or(base)
        };
        Transform3D {
            enable_3d: self.transform_3d.enable_3d,
            z: eval("z", self.transform_3d.z),
            rotation_x_deg: eval("rotation_x_deg", self.transform_3d.rotation_x_deg),
            rotation_y_deg: eval("rotation_y_deg", self.transform_3d.rotation_y_deg),
        }
    }
}

fn default_audio_bus() -> String {
    "Master".to_string()
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Layer {
    pub id: LayerId,
    pub name: String,
    pub visible: bool,
    pub muted: bool,
    /// v1.0 #19: トラックミキサー ソロ状態
    #[serde(default)]
    pub solo: bool,
    /// AviUtl2 準拠のレイヤー一括 X/Y オフセット
    #[serde(default)]
    pub offset_x: f32,
    #[serde(default)]
    pub offset_y: f32,
    /// AviUtl2 準拠のレイヤー一括音量倍率（既定 1.0）
    #[serde(default = "default_one_f32")]
    pub volume: f32,
    /// v1.0 #19: ステレオパン（-1.0 左 〜 0.0 中央 〜 +1.0 右）
    #[serde(default)]
    pub pan: f32,
    /// v1.0 #19: 出力バス名（"Master", "Voice", "BGM", "SE" 等）
    #[serde(default = "default_audio_bus")]
    pub bus: String,
    /// v1.0 #19: Aux リバーブセンド量（0.0..=1.0）
    #[serde(default)]
    pub send_reverb: f32,
    /// レイヤー識別用のカラータグ
    #[serde(default)]
    pub color_tag: Option<RgbaColor>,
    #[serde(default)]
    pub track_matte: Option<TrackMatte>,
    pub items: Vec<TimelineItem>,
}

impl Layer {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            id: Uuid::new_v4(),
            name: name.into(),
            visible: true,
            muted: false,
            solo: false,
            offset_x: 0.0,
            offset_y: 0.0,
            volume: 1.0,
            pan: 0.0,
            bus: default_audio_bus(),
            send_reverb: 0.0,
            color_tag: None,
            track_matte: None,
            items: Vec::new(),
        }
    }
}

/// タイムラインマーカー（`M` キー追加・クリックジャンプ・YouTube チャプター自動出力対応）
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TimelineMarker {
    pub id: Uuid,
    pub time: RationalTime,
    pub label: String,
    #[serde(default = "default_marker_color")]
    pub color: RgbaColor,
}

fn default_marker_color() -> RgbaColor {
    RgbaColor {
        r: 0.25,
        g: 0.85,
        b: 0.55,
        a: 1.0,
    }
}

impl TimelineMarker {
    pub fn new(time: RationalTime, label: impl Into<String>) -> Self {
        Self {
            id: Uuid::new_v4(),
            time: time.max(RationalTime::ZERO),
            label: label.into(),
            color: default_marker_color(),
        }
    }
}

/// v2.1 #25: RGB / マスタートーンカーブ（モノトーン3次スプライン補間用制御点列）
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ColorCurves {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default = "default_curve_identity")]
    pub master: Vec<[f32; 2]>,
    #[serde(default = "default_curve_identity")]
    pub red: Vec<[f32; 2]>,
    #[serde(default = "default_curve_identity")]
    pub green: Vec<[f32; 2]>,
    #[serde(default = "default_curve_identity")]
    pub blue: Vec<[f32; 2]>,
}

fn default_curve_identity() -> Vec<[f32; 2]> {
    vec![[0.0, 0.0], [0.5, 0.5], [1.0, 1.0]]
}

impl Default for ColorCurves {
    fn default() -> Self {
        Self {
            enabled: false,
            master: default_curve_identity(),
            red: default_curve_identity(),
            green: default_curve_identity(),
            blue: default_curve_identity(),
        }
    }
}

impl ColorCurves {
    pub fn preset_s_curve() -> Self {
        Self {
            enabled: true,
            master: vec![
                [0.0, 0.0],
                [0.25, 0.19],
                [0.5, 0.5],
                [0.75, 0.82],
                [1.0, 1.0],
            ],
            ..Self::default()
        }
    }

    pub fn preset_film_fade() -> Self {
        Self {
            enabled: true,
            master: vec![
                [0.0, 0.06],
                [0.25, 0.24],
                [0.5, 0.52],
                [0.75, 0.78],
                [1.0, 0.96],
            ],
            ..Self::default()
        }
    }

    pub fn preset_warm_cinema() -> Self {
        Self {
            enabled: true,
            master: vec![[0.0, 0.02], [0.5, 0.52], [1.0, 1.0]],
            red: vec![[0.0, 0.0], [0.5, 0.55], [1.0, 1.0]],
            green: default_curve_identity(),
            blue: vec![[0.0, 0.04], [0.5, 0.45], [1.0, 0.94]],
        }
    }
}

/// v2.1 #25: HSL 二次色補正（特定色相レンジ抽出＋色相シフト・彩度・輝度調整＋マットハイライト可視化）
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct HslQualifier {
    #[serde(default)]
    pub enabled: bool,
    /// 抽出する中心色相（0..360 度、例: 肌色=25°, 青空=210°, 緑=120°）
    #[serde(default = "default_hsl_center")]
    pub hue_center_deg: f32,
    /// 抽出幅（片側度数 5..=120°）
    #[serde(default = "default_hsl_width")]
    pub hue_width_deg: f32,
    /// 最低彩度しきい値 (0.0..=1.0)
    #[serde(default = "default_hsl_sat_min")]
    pub sat_min: f32,
    /// 最低輝度しきい値 (0.0..=1.0)
    #[serde(default)]
    pub luma_min: f32,
    /// キー境界のソフト幅 (0.02..=1.0)
    #[serde(default = "default_hsl_softness")]
    pub softness: f32,
    /// 抽出領域へ適用する色相シフト（-180..=180 度）
    #[serde(default)]
    pub hue_shift_deg: f32,
    /// 抽出領域へ適用する彩度倍率（0.0..=2.5）
    #[serde(default = "default_one_f32")]
    pub sat_scale: f32,
    /// 抽出領域へ適用する輝度オフセット（-0.5..=0.5）
    #[serde(default)]
    pub luma_offset: f32,
    /// true のとき非選択領域をモノクロ暗転させ、キー抽出範囲を視覚確認する
    #[serde(default)]
    pub show_matte_overlay: bool,
}

fn default_hsl_center() -> f32 {
    25.0
}
fn default_hsl_width() -> f32 {
    30.0
}
fn default_hsl_sat_min() -> f32 {
    0.12
}
fn default_hsl_softness() -> f32 {
    0.25
}

impl Default for HslQualifier {
    fn default() -> Self {
        Self {
            enabled: false,
            hue_center_deg: default_hsl_center(),
            hue_width_deg: default_hsl_width(),
            sat_min: default_hsl_sat_min(),
            luma_min: 0.05,
            softness: default_hsl_softness(),
            hue_shift_deg: 0.0,
            sat_scale: 1.0,
            luma_offset: 0.0,
            show_matte_overlay: false,
        }
    }
}

/// v0.8 #13 + v2.1 #25: 非破壊シーンカラーグレーディング（3-Way・RGBカーブ・HSL二次補正・.cube 3D LUT）
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SceneColorGrade {
    pub enabled: bool,
    /// 露出補正 (EV: -3.0..=3.0)
    pub exposure: f32,
    /// コントラスト (0.2..=2.5, 既定 1.0)
    pub contrast: f32,
    /// 彩度 (0.0..=2.5, 既定 1.0)
    pub saturation: f32,
    /// 色温度 (-1.0 青〜+1.0 暖色)
    pub temperature: f32,
    /// ティント (-1.0 緑〜+1.0 マゼンタ)
    pub tint: f32,
    /// 3-Way カラーホイール Lift（シャドウ RGB オフセット -0.5..=0.5）
    pub lift: [f32; 3],
    /// 3-Way カラーホイール Gamma（ミッドトーン RGB オフセット -0.5..=0.5）
    pub gamma: [f32; 3],
    /// 3-Way カラーホイール Gain（ハイライト RGB 乗算 0.2..=2.5, 既定 [1,1,1]）
    pub gain: [f32; 3],
    /// 適用する `.cube` 3D LUT（ファイルパスまたは `builtin:<id>`）
    #[serde(default)]
    pub lut_path: Option<String>,
    /// 3D LUT 適用強度 (0.0..=1.0)
    #[serde(default = "default_one_f32")]
    pub lut_intensity: f32,
    /// v2.1 #25: RGB / マスタートーンカーブ
    #[serde(default)]
    pub curves: ColorCurves,
    /// v2.1 #25: HSL 二次色補正クオリファイア
    #[serde(default)]
    pub hsl_qualifier: HslQualifier,
}

impl Default for SceneColorGrade {
    fn default() -> Self {
        Self {
            enabled: false,
            exposure: 0.0,
            contrast: 1.0,
            saturation: 1.0,
            temperature: 0.0,
            tint: 0.0,
            lift: [0.0, 0.0, 0.0],
            gamma: [0.0, 0.0, 0.0],
            gain: [1.0, 1.0, 1.0],
            lut_path: None,
            lut_intensity: 1.0,
            curves: ColorCurves::default(),
            hsl_qualifier: HslQualifier::default(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Scene {
    pub id: SceneId,
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub fps: FrameRate,
    #[serde(default)]
    pub camera: Camera3D,
    /// シーンマスター音声 DSP エフェクトチェーン
    #[serde(default)]
    pub master_audio_effects: Vec<AudioEffectNode>,
    /// 書き出し時の目標ラウドネス正規化（例: `Some(-14.0)` で YouTube 基準 -14 LUFS）
    #[serde(default)]
    pub target_lufs: Option<f32>,
    /// v0.6 #4: 発話レイヤー連動 BGM 自動ダッキング設定
    #[serde(default)]
    pub audio_ducking: AudioDuckingConfig,
    /// v0.8 #13: シーン全体のカラーグレーディング＆`.cube` 3D LUT 設定
    #[serde(default)]
    pub color_grade: SceneColorGrade,
    /// v4.0 #33: ACEScg / OpenColorIO プロカラー管理（カメラ Log IDT・ガマット圧縮・AgX/ACES トーンマップ）
    #[serde(default)]
    pub color_management: crate::color_mgmt::ColorManagementConfig,
    /// v5.0 #40: シネマフィニッシング（ハレーション・アナモルフィックフレア・フィルムグレイン・レターボックス・バーンイン）
    #[serde(default)]
    pub cinema_finishing: crate::finishing::CinemaFinishingConfig,
    /// v0.9 #16: シャッター角度ベース サブフレーム合成モーションブラー設定
    #[serde(default)]
    pub motion_blur: MotionBlurConfig,
    /// タイムラインマーカー一覧（YouTube チャプター生成対応）
    #[serde(default)]
    pub markers: Vec<TimelineMarker>,
    /// v2.0 #21: ノードベース合成グラフ（Fusion / Nuke スタイル）
    #[serde(default)]
    pub node_graph: crate::node_graph::NodeCompositeGraph,
    /// v2.0 #24: タイムコード付きレビューコメント（Frame.io / YouTube 互換）
    #[serde(default)]
    pub review_comments: Vec<crate::collab::ReviewComment>,
    /// v7.0 #48: A/B スプリット比較ビュー設定（垂直/水平/斜めワイプ・差分強調・基準ソース）
    #[serde(default)]
    pub ab_compare: crate::studio_hub::AbCompareConfig,
    /// v8.0 #51: シネマ光学 VFX（擬似深度ボケ Rack Focus・ゴッドレイ・Brown-Conrady レンズ歪み＆色収差）
    #[serde(default)]
    pub optical_vfx: crate::v80_vfx::OpticalVfxConfig,
    /// v8.0 #52: ADR カウント収録セッション（3-2-1 映像ストリーマ＆テイク管理）
    #[serde(default)]
    pub adr_session: crate::v80_vfx::AdrSessionConfig,
    /// v8.0 #52: 5.1ch サラウンド / FOA Ambisonics (AmbiX) 空間音声バス設定
    #[serde(default)]
    pub spatial_bus: crate::v80_vfx::SpatialBusConfig,
    /// v9.0 #53: プログラム／プレビュー 2 バスライブスイッチャー＆NLE 同時収録設定
    #[serde(default)]
    pub live_switcher: crate::live_switcher::LiveSwitcherConfig,
    /// v10.0 #57: 360° 全天球動画（OverCapture / Tiny Planet / 水平ロック）＆ ステレオスコピック空間 3D 設定
    #[serde(default)]
    pub spatial_video: crate::spatial_video::SpatialVideoConfig,
    /// v10.0 #58: 3D シャドウマップ（PCF ソフトシャドウ）＆ Equirectangular HDRI IBL 環境照明設定
    #[serde(default)]
    pub lighting_3d_adv: crate::fluid_cloth::Lighting3DAdvConfig,
    /// v11.0 #61: 完全ゼロコピー GPU レンダリンググラフ設定（VRAM 常駐テクスチャ連結・8K タイル実行）
    #[serde(default)]
    pub gpu_graph: crate::perf_engine::GpuRenderGraphConfig,
    /// v12.0 #65: HDR マスタリング設定（PQ ST 2084 / HLG ARIB STD-B67 / 4000nit / Dolby Vision XML）
    #[serde(default)]
    pub hdr_mastering: crate::v120_studio::HdrMasteringConfig,
    /// v12.0 #66: プロ・カラリスト設定（パワーウィンドウ・6×6 カラーワーパー・Kodak 2383/Fuji 3513）
    #[serde(default)]
    pub pro_colorist: crate::v120_studio::ProColoristConfig,
    /// v12.0 #67: 統合プロ DAW ミキサー設定（8 バンド EQ・Phase Vocoder・サイドチェインコンプ）
    #[serde(default)]
    pub pro_daw: crate::v120_studio::ProDawConfig,
    /// v13.0 #70: 3D ボリューメトリック VFX（レイマーチング霧・雲・レーザー光）設定
    #[serde(default)]
    pub volumetric_vfx: crate::v130_cinema3d::VolumetricVfxConfig,
    /// v13.0 #70: ノードベース・ビジュアル WGSL シェーダーグラフ設定
    #[serde(default)]
    pub visual_shader_graph: crate::v130_cinema3d::VisualShaderGraphConfig,
    /// v13.0 #71: #58 Navier-Stokes 流体 → 剛体/クロス/破砕連成物理設定
    #[serde(default)]
    pub fluid_coupling: crate::v130_cinema3d::FluidCouplingConfig,
    /// v13.0 #72: 深度/法線マップ駆動 3D リライティング ＆ OpenEXR 16-bit Multi-Channel 合成設定
    #[serde(default)]
    pub photo_relight: crate::v130_cinema3d::PhotoRelightConfig,
    /// v15.0 #80: Dolby Atmos 互換 ADM BWF ＆ 3D オブジェクト空間音響設定
    #[serde(default)]
    pub spatial_atmos: crate::v150_hyperreal::SpatialAtmosConfig,
    /// v16.0 #81: ローカル AI インペインティング（動画オブジェクト除去）＆ ロトマット 2.0 設定
    #[serde(default)]
    pub vfx_inpaint_roto2: crate::v160_cinema_vfx::AiInpaintRoto2Config,
    /// v16.0 #82: マルチレイヤー Deep Compositing（深度サンプル合成）設定
    #[serde(default)]
    pub deep_compositing: crate::v160_cinema_vfx::DeepCompositingConfig,
    /// v16.0 #83: 6DoF SLAM カメラトラッキング ＆ AR オクルージョン合成設定
    #[serde(default)]
    pub slam_ar: crate::v160_cinema_vfx::Slam6DofConfig,
    /// v16.0 #84: Camera RAW / CinemaDNG / ARRIRAW デベイヤ ＆ ログ現像設定
    #[serde(default)]
    pub camera_raw: crate::v160_cinema_vfx::CameraRawDevelopConfig,
    /// v17.0 #85: NDI / SMPTE ST 2110 互換 LAN 低遅延ビデオ＆オーディオバス設定
    #[serde(default)]
    pub broadcast_bus: crate::v170_broadcast_mesh::BroadcastBusConfig,
    /// v17.0 #86: ライブ字幕リアルタイム翻訳 ＆ 多言語同時焼込配信設定
    #[serde(default)]
    pub live_multilingual_captions: crate::v170_broadcast_mesh::LiveMultilingualCaptionConfig,
    /// v17.0 #87: P2P E2EE アセット同期 ＆ ライブカーソル音声通話設定
    #[serde(default)]
    pub p2p_mesh_collab: crate::v170_broadcast_mesh::P2pMeshCollabConfig,
    /// v17.0 #88: Euphonix / Tangent 互換ハードウェアカラーパネルマッピング設定
    #[serde(default)]
    pub color_panel_mapping: crate::v170_broadcast_mesh::ColorPanelMappingConfig,
    /// v18.0 #89: 自律マルチカム監督 AI ＆ 感情曲線ペーシング最適化設定
    #[serde(default)]
    pub autonomous_director: crate::v180_cinema_archive::AutonomousDirectorConfig,
    /// v18.0 #90: プロシージャル 3D 世界・気象・群衆ジェネレータ設定
    #[serde(default)]
    pub procedural_world: crate::v180_cinema_archive::ProceduralWorldConfig,
    /// v18.0 #91: SMPTE DCP ＆ IMF 劇場・配信マスタリングパッケージャー設定
    #[serde(default)]
    pub cinema_mastering: crate::v180_cinema_archive::CinemaMasteringPackageConfig,
    /// v18.0 #92: 耐量子署名 ＆ 自己修復パリティ付き長期保存アーカイブ設定
    #[serde(default)]
    pub pq_archive: crate::v180_cinema_archive::PqArchiveConfig,
    /// v19.0 #93: マルチスケール Optical Flow 2.0 ＆ 120fps/240fps リタイム設定
    #[serde(default)]
    pub optical_flow_v2: crate::v190_neural_icvfx::OpticalFlowV2Config,
    /// v19.0 #94: バーチャルプロダクション ICVFX（LED ウォール視差錐台）設定
    #[serde(default)]
    pub virtual_prod_icvfx: crate::v190_neural_icvfx::VirtualProdIcvfxConfig,
    /// v19.0 #95: 決定論プロシージャル Foley ＆ 映像同期効果音設定
    #[serde(default)]
    pub procedural_foley: crate::v190_neural_icvfx::ProceduralFoleyConfig,
    /// v19.0 #96: ゼロ知識 C2PA 風来歴証明（マークル木コミットメント）設定
    #[serde(default)]
    pub zk_provenance: crate::v190_neural_icvfx::ZkProvenanceConfig,
    /// v20.0 #97: 固有画像分解＆決定論ポートレート再ライティング設定
    #[serde(default)]
    pub neural_relight: crate::v200_neural_relight_4dgs::NeuralRelightConfig,
    /// v20.0 #98: 3DGS/4DGS ボリューメトリック彫刻＆再生設定
    #[serde(default)]
    pub volumetric_4dgs: crate::v200_neural_relight_4dgs::Volumetric4DgsConfig,
    /// v20.0 #99: 物理音響レイトレーシング室内残響＆ドップラー設定
    #[serde(default)]
    pub acoustic_ray_room: crate::v200_neural_relight_4dgs::AcousticRayRoomConfig,
    /// v20.0 #100: マルチシーン一括 QA オートパイロット設定
    #[serde(default)]
    pub qa_autopilot: crate::v200_neural_relight_4dgs::QaAutopilotConfig,
    /// v21.0 #101: 分散型 LAN マルチマシン GPU レンダーファブリック設定
    #[serde(default)]
    pub lan_render_fabric: crate::v210_live_fabric_qc::LanRenderFabricConfig,
    /// v21.0 #102: リアルタイム AR ライブスタジオ（クロマキー不要＋3D仮想セット）設定
    #[serde(default)]
    pub ar_live_studio: crate::v210_live_fabric_qc::ArLiveStudioConfig,
    /// v21.0 #103: 双方向 OSC/MIDI/DMX512 舞台照明＆SMPTE LTC 同期設定
    #[serde(default)]
    pub stage_lighting_sync: crate::v210_live_fabric_qc::StageLightingSyncConfig,
    /// v21.0 #104: プロフェッショナル QC スコープ群（CIE 1931/LUT/位相/4x True Peak）設定
    #[serde(default)]
    pub pro_qc_scopes: crate::v210_live_fabric_qc::ProQcScopeConfig,
    /// v22.0 #105: Pure-Rust OpenUSD (.usda) ネイティブシーングラフ設定
    #[serde(default)]
    pub openusd_stage: crate::v220_usd_bible_os::OpenUsdStageConfig,
    /// v22.0 #106: マルチエピソード番組バイブル一貫性監査設定
    #[serde(default)]
    pub series_bible: crate::v220_usd_bible_os::SeriesBibleConfig,
    /// v22.0 #107: 決定論バイナリ差分パッチ（.vepatch）＆ 3-Way マージ設定
    #[serde(default)]
    pub vepatch_collab: crate::v220_usd_bible_os::VepatchCollabConfig,
    /// v22.0 #108: Studio OS 統合診断コンソール設定
    #[serde(default)]
    pub studio_os_diagnostic: crate::v220_usd_bible_os::StudioOsDiagnosticConfig,
    /// v23.0 #109: Spatial Video / MV-HEVC ステレオ視差＆コンフォート最適化設定
    #[serde(default)]
    pub spatial_video_stereo: crate::v230_spatial_aces_stem_film::SpatialStereoMvHevcConfig,
    /// v23.0 #110: OpenColorIO v2 (.ocio) & ACES 2.0 Output Transform 設定
    #[serde(default)]
    pub aces20_ocio: crate::v230_spatial_aces_stem_film::Aces20ColorConfig,
    /// v23.0 #111: オフライン 4-Stem 音楽分離ミキサー設定
    #[serde(default)]
    pub music_stem_mixer: crate::v230_spatial_aces_stem_film::MusicStemMixerConfig,
    /// v23.0 #112: プロ映画ラボ（16mm/35mm/65mm フィルムグレイン・ハレーション・ゲートウィーブ）設定
    #[serde(default)]
    pub film_print_lab: crate::v230_spatial_aces_stem_film::FilmPrintLabConfig,
    /// v24.0 #113: Pure-Rust Alembic / FBX ASCII シーン相互運用設定
    #[serde(default)]
    pub alembic_fbx_interchange: crate::v240_interchange_multiview_typo_ttml::AlembicFbxConfig,
    /// v24.0 #114: リアルタイムマルチビュー監視ウォール設定
    #[serde(default)]
    pub multiview_wall: crate::v240_interchange_multiview_typo_ttml::MultiviewWallConfig,
    /// v24.0 #115: プロシージャル 2D/3D タイポグラフィ物理設定
    #[serde(default)]
    pub typography_physics: crate::v240_interchange_multiview_typo_ttml::TypographyPhysicsConfig,
    /// v24.0 #116: 放送規格サブタイトル（EBU-TT-D / TTML / IMSC1.1）設定
    #[serde(default)]
    pub broadcast_subtitles: crate::v240_interchange_multiview_typo_ttml::BroadcastSubtitleConfig,
    /// v25.0 #117: ColorChecker 24 パッチ自動カラーマッチ AI 設定
    #[serde(default)]
    pub colorchecker_match: crate::v250_finishing_shutter_surface_localize::ColorCheckerMatchConfig,
    /// v25.0 #118: スマートローリングシャッター＆レンズブリージング補正設定
    #[serde(default)]
    pub rolling_shutter_fix:
        crate::v250_finishing_shutter_surface_localize::RollingShutterBreathingConfig,
    /// v25.0 #119: MIDI 2.0 / Mackie HUI / EuCon コントロールサーフェス 3.0 設定
    #[serde(default)]
    pub control_surface_v3: crate::v250_finishing_shutter_surface_localize::ControlSurfaceV3Config,
    /// v25.0 #120: マルチリージョン自動ローカライズ・パッケージャ設定
    #[serde(default)]
    pub multi_region_localize:
        crate::v250_finishing_shutter_surface_localize::MultiRegionLocalizeConfig,
    /// v26.0 #121: 24/7 無停止オートメーション・プレイアウト（SCTE-35）設定
    #[serde(default)]
    pub live_playout: crate::v260_playout_lto_bench_certified::LivePlayoutConfig,
    /// v26.0 #122: LTO / LTFS コールドアーカイブ設定
    #[serde(default)]
    pub lto_ltfs_vault: crate::v260_playout_lto_bench_certified::LtoLtfsVaultConfig,
    /// v26.0 #123: 全 24 WGSL 統合マイクロベンチマーク設定
    #[serde(default)]
    pub wgsl_bench_suite: crate::v260_playout_lto_bench_certified::WgslBenchmarkSuiteConfig,
    /// v26.0 #124: Studio OS v26.0 完全認定スイート設定
    #[serde(default)]
    pub studio_os_v26_certified:
        crate::v260_playout_lto_bench_certified::StudioOsV26CertifiedConfig,
    /// v27.0 #125: Brown-Conrady レンズ歪み補正＆アナモルフィック光学設定
    #[serde(default)]
    pub lens_distortion: crate::v270_lens_mastering_lipsync_chapters::LensDistortionConfig,
    /// v27.0 #126: マルチバンド・マスタリングコンプ＆True-Peak リミッタ設定
    #[serde(default)]
    pub mastering_dynamics: crate::v270_lens_mastering_lipsync_chapters::MasteringDynamicsConfig,
    /// v27.0 #127: 自動リップシンク音素タイムライン＆Viseme 設定
    #[serde(default)]
    pub auto_lipsync: crate::v270_lens_mastering_lipsync_chapters::AutoLipSyncConfig,
    /// v27.0 #128: インタラクティブ動画チャプターオーサリング設定
    #[serde(default)]
    pub interactive_chapters: crate::v270_lens_mastering_lipsync_chapters::InteractiveChapterConfig,
    /// v28.0 #129: 時間軸 NLM/ウェーブレットデノイズ＆フィルムデグレイン設定
    #[serde(default)]
    pub temporal_denoise: crate::v280_denoise_projection_speech_imf::TemporalDenoiseConfig,
    /// v28.0 #130: 3D カメラプロジェクション＆マットペインティング・パララックス設定
    #[serde(default)]
    pub camera_projection: crate::v280_denoise_projection_speech_imf::CameraProjectionConfig,
    /// v28.0 #131: 対話スペクトルノイズ除去＆デエッサー／デリバーブ設定
    #[serde(default)]
    pub speech_enhancer: crate::v280_denoise_projection_speech_imf::SpeechEnhancerConfig,
    /// v28.0 #132: IMF/CPL 差分パッケージング（Supplemental IMP）設定
    #[serde(default)]
    pub supplemental_imf: crate::v280_denoise_projection_speech_imf::SupplementalImfConfig,
    /// v29.0 #133: リアルタイム・グリーンスクリーン・スピル抑制＆エッジデコンタミネーション設定
    #[serde(default)]
    pub pro_chroma_keyer: crate::v290_keyer_continuity_daw_webrtc::ProChromaKeyerConfig,
    /// v29.0 #134: AI ショット連続性チェッカー＆180 度ルール監査設定
    #[serde(default)]
    pub shot_continuity: crate::v290_keyer_continuity_daw_webrtc::ShotContinuityConfig,
    /// v29.0 #135: タイムコード同期マルチトラック MIDI/DAW 連携設定
    #[serde(default)]
    pub daw_interchange: crate::v290_keyer_continuity_daw_webrtc::DawInterchangeConfig,
    /// v29.0 #136: 低遅延 WebRTC/WHIP リモート試写ルーム設定
    #[serde(default)]
    pub webrtc_review: crate::v290_keyer_continuity_daw_webrtc::WebRtcReviewConfig,
    /// v30.0 #137: ハードウェア HDR キャリブレーション＆3D LUT ΔE2000 検証設定
    #[serde(default)]
    pub hdr_calibration: crate::v300_hdr_branch_regression_apex::HdrCalibrationConfig,
    /// v30.0 #138: クラッシュレス分散キャッシュ＆Git-like ブランチタイムライン設定
    #[serde(default)]
    pub branch_timeline: crate::v300_hdr_branch_regression_apex::BranchTimelineConfig,
    /// v30.0 #139: 全 28 WGSL ＆ 184 MCP 回帰自動ゲート設定
    #[serde(default)]
    pub zero_regression: crate::v300_hdr_branch_regression_apex::ZeroRegressionConfig,
    /// v30.0 #140: Studio OS v30.0 Apex 完全認定スイート設定
    #[serde(default)]
    pub apex_certification: crate::v300_hdr_branch_regression_apex::ApexCertificationConfig,
    pub layers: Vec<Layer>,
}

impl Scene {
    pub fn new(name: impl Into<String>, width: u32, height: u32, fps: FrameRate) -> Self {
        Self {
            id: Uuid::new_v4(),
            name: name.into(),
            width,
            height,
            fps,
            camera: Camera3D::default(),
            master_audio_effects: Vec::new(),
            target_lufs: None,
            audio_ducking: AudioDuckingConfig::default(),
            color_grade: SceneColorGrade::default(),
            color_management: crate::color_mgmt::ColorManagementConfig::default(),
            cinema_finishing: crate::finishing::CinemaFinishingConfig::default(),
            motion_blur: MotionBlurConfig::default(),
            markers: Vec::new(),
            node_graph: crate::node_graph::NodeCompositeGraph::default(),
            review_comments: Vec::new(),
            ab_compare: crate::studio_hub::AbCompareConfig::default(),
            optical_vfx: crate::v80_vfx::OpticalVfxConfig::default(),
            adr_session: crate::v80_vfx::AdrSessionConfig::default(),
            spatial_bus: crate::v80_vfx::SpatialBusConfig::default(),
            live_switcher: crate::live_switcher::LiveSwitcherConfig::default(),
            spatial_video: crate::spatial_video::SpatialVideoConfig::default(),
            lighting_3d_adv: crate::fluid_cloth::Lighting3DAdvConfig::default(),
            gpu_graph: crate::perf_engine::GpuRenderGraphConfig::default(),
            hdr_mastering: crate::v120_studio::HdrMasteringConfig::default(),
            pro_colorist: crate::v120_studio::ProColoristConfig::default(),
            pro_daw: crate::v120_studio::ProDawConfig::default(),
            volumetric_vfx: crate::v130_cinema3d::VolumetricVfxConfig::default(),
            visual_shader_graph: crate::v130_cinema3d::VisualShaderGraphConfig::default(),
            fluid_coupling: crate::v130_cinema3d::FluidCouplingConfig::default(),
            photo_relight: crate::v130_cinema3d::PhotoRelightConfig::default(),
            spatial_atmos: crate::v150_hyperreal::SpatialAtmosConfig::default(),
            vfx_inpaint_roto2: crate::v160_cinema_vfx::AiInpaintRoto2Config::default(),
            deep_compositing: crate::v160_cinema_vfx::DeepCompositingConfig::default(),
            slam_ar: crate::v160_cinema_vfx::Slam6DofConfig::default(),
            camera_raw: crate::v160_cinema_vfx::CameraRawDevelopConfig::default(),
            broadcast_bus: crate::v170_broadcast_mesh::BroadcastBusConfig::default(),
            live_multilingual_captions:
                crate::v170_broadcast_mesh::LiveMultilingualCaptionConfig::default(),
            p2p_mesh_collab: crate::v170_broadcast_mesh::P2pMeshCollabConfig::default(),
            color_panel_mapping: crate::v170_broadcast_mesh::ColorPanelMappingConfig::default(),
            autonomous_director: crate::v180_cinema_archive::AutonomousDirectorConfig::default(),
            procedural_world: crate::v180_cinema_archive::ProceduralWorldConfig::default(),
            cinema_mastering: crate::v180_cinema_archive::CinemaMasteringPackageConfig::default(),
            pq_archive: crate::v180_cinema_archive::PqArchiveConfig::default(),
            optical_flow_v2: crate::v190_neural_icvfx::OpticalFlowV2Config::default(),
            virtual_prod_icvfx: crate::v190_neural_icvfx::VirtualProdIcvfxConfig::default(),
            procedural_foley: crate::v190_neural_icvfx::ProceduralFoleyConfig::default(),
            zk_provenance: crate::v190_neural_icvfx::ZkProvenanceConfig::default(),
            neural_relight: crate::v200_neural_relight_4dgs::NeuralRelightConfig::default(),
            volumetric_4dgs: crate::v200_neural_relight_4dgs::Volumetric4DgsConfig::default(),
            acoustic_ray_room: crate::v200_neural_relight_4dgs::AcousticRayRoomConfig::default(),
            qa_autopilot: crate::v200_neural_relight_4dgs::QaAutopilotConfig::default(),
            lan_render_fabric: crate::v210_live_fabric_qc::LanRenderFabricConfig::default(),
            ar_live_studio: crate::v210_live_fabric_qc::ArLiveStudioConfig::default(),
            stage_lighting_sync: crate::v210_live_fabric_qc::StageLightingSyncConfig::default(),
            pro_qc_scopes: crate::v210_live_fabric_qc::ProQcScopeConfig::default(),
            openusd_stage: crate::v220_usd_bible_os::OpenUsdStageConfig::default(),
            series_bible: crate::v220_usd_bible_os::SeriesBibleConfig::default(),
            vepatch_collab: crate::v220_usd_bible_os::VepatchCollabConfig::default(),
            studio_os_diagnostic: crate::v220_usd_bible_os::StudioOsDiagnosticConfig::default(),
            spatial_video_stereo:
                crate::v230_spatial_aces_stem_film::SpatialStereoMvHevcConfig::default(),
            aces20_ocio: crate::v230_spatial_aces_stem_film::Aces20ColorConfig::default(),
            music_stem_mixer: crate::v230_spatial_aces_stem_film::MusicStemMixerConfig::default(),
            film_print_lab: crate::v230_spatial_aces_stem_film::FilmPrintLabConfig::default(),
            alembic_fbx_interchange:
                crate::v240_interchange_multiview_typo_ttml::AlembicFbxConfig::default(),
            multiview_wall:
                crate::v240_interchange_multiview_typo_ttml::MultiviewWallConfig::default(),
            typography_physics:
                crate::v240_interchange_multiview_typo_ttml::TypographyPhysicsConfig::default(),
            broadcast_subtitles:
                crate::v240_interchange_multiview_typo_ttml::BroadcastSubtitleConfig::default(),
            colorchecker_match:
                crate::v250_finishing_shutter_surface_localize::ColorCheckerMatchConfig::default(),
            rolling_shutter_fix:
                crate::v250_finishing_shutter_surface_localize::RollingShutterBreathingConfig::default(
                ),
            control_surface_v3:
                crate::v250_finishing_shutter_surface_localize::ControlSurfaceV3Config::default(),
            multi_region_localize:
                crate::v250_finishing_shutter_surface_localize::MultiRegionLocalizeConfig::default(),
            live_playout: crate::v260_playout_lto_bench_certified::LivePlayoutConfig::default(),
            lto_ltfs_vault: crate::v260_playout_lto_bench_certified::LtoLtfsVaultConfig::default(),
            wgsl_bench_suite:
                crate::v260_playout_lto_bench_certified::WgslBenchmarkSuiteConfig::default(),
            studio_os_v26_certified:
                crate::v260_playout_lto_bench_certified::StudioOsV26CertifiedConfig::default(),
            lens_distortion:
                crate::v270_lens_mastering_lipsync_chapters::LensDistortionConfig::default(),
            mastering_dynamics:
                crate::v270_lens_mastering_lipsync_chapters::MasteringDynamicsConfig::default(),
            auto_lipsync:
                crate::v270_lens_mastering_lipsync_chapters::AutoLipSyncConfig::default(),
            interactive_chapters:
                crate::v270_lens_mastering_lipsync_chapters::InteractiveChapterConfig::default(),
            temporal_denoise:
                crate::v280_denoise_projection_speech_imf::TemporalDenoiseConfig::default(),
            camera_projection:
                crate::v280_denoise_projection_speech_imf::CameraProjectionConfig::default(),
            speech_enhancer:
                crate::v280_denoise_projection_speech_imf::SpeechEnhancerConfig::default(),
            supplemental_imf:
                crate::v280_denoise_projection_speech_imf::SupplementalImfConfig::default(),
            pro_chroma_keyer:
                crate::v290_keyer_continuity_daw_webrtc::ProChromaKeyerConfig::default(),
            shot_continuity:
                crate::v290_keyer_continuity_daw_webrtc::ShotContinuityConfig::default(),
            daw_interchange:
                crate::v290_keyer_continuity_daw_webrtc::DawInterchangeConfig::default(),
            webrtc_review:
                crate::v290_keyer_continuity_daw_webrtc::WebRtcReviewConfig::default(),
            hdr_calibration:
                crate::v300_hdr_branch_regression_apex::HdrCalibrationConfig::default(),
            branch_timeline:
                crate::v300_hdr_branch_regression_apex::BranchTimelineConfig::default(),
            zero_regression:
                crate::v300_hdr_branch_regression_apex::ZeroRegressionConfig::default(),
            apex_certification:
                crate::v300_hdr_branch_regression_apex::ApexCertificationConfig::default(),
            layers: vec![
                Layer::new("Layer 1"),
                Layer::new("Layer 2"),
                Layer::new("Layer 3"),
                Layer::new("Audio 1"),
            ],
        }
    }

    pub fn total_duration(&self) -> RationalTime {
        self.layers
            .iter()
            .flat_map(|l| l.items.iter())
            .map(TimelineItem::end)
            .max()
            .unwrap_or(RationalTime::ZERO)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProjectSettings {
    pub width: u32,
    pub height: u32,
    pub fps: FrameRate,
    pub audio_sample_rate: u32,
    /// キャッシュ容量上限（バイト、既定 8 GiB）
    pub cache_max_bytes: u64,
}

/// 動画サイズ・アスペクト比プリセット（横動画 / 4K / YouTube Shorts・TikTok 縦動画 / 正方形）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScenePreset {
    Hd720,
    FullHd1080,
    Uhd4k,
    Shorts9x16,
    Square1x1,
}

impl ScenePreset {
    pub const ALL: &'static [Self] = &[
        Self::Hd720,
        Self::FullHd1080,
        Self::Uhd4k,
        Self::Shorts9x16,
        Self::Square1x1,
    ];

    pub fn display_name(self) -> &'static str {
        match self {
            Self::Hd720 => "HD 720p (1280×720 / 16:9)",
            Self::FullHd1080 => "Full HD 1080p (1920×1080 / 16:9)",
            Self::Uhd4k => "4K UHD (3840×2160 / 16:9)",
            Self::Shorts9x16 => "📱 Shorts / TikTok 縦 (1080×1920 / 9:16)",
            Self::Square1x1 => "⬜ 正方形 SNS (1080×1080 / 1:1)",
        }
    }

    pub fn dimensions(self) -> (u32, u32) {
        match self {
            Self::Hd720 => (1280, 720),
            Self::FullHd1080 => (1920, 1080),
            Self::Uhd4k => (3840, 2160),
            Self::Shorts9x16 => (1080, 1920),
            Self::Square1x1 => (1080, 1080),
        }
    }

    pub fn default_fps(self) -> FrameRate {
        match self {
            Self::Uhd4k => FrameRate::FPS_30,
            _ => FrameRate::FPS_60,
        }
    }

    pub fn is_vertical(self) -> bool {
        let (w, h) = self.dimensions();
        h > w
    }
}

impl Default for ProjectSettings {
    fn default() -> Self {
        Self {
            width: 1920,
            height: 1080,
            fps: FrameRate::FPS_60,
            audio_sample_rate: 48_000,
            cache_max_bytes: 8 * 1024 * 1024 * 1024,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Project {
    pub schema_version: u32,
    pub name: String,
    pub settings: ProjectSettings,
    pub assets: Vec<AssetRef>,
    /// v7.0 #48: アセット別のリール名・SMPTE 開始タイムコード・プロキシ連携メタデータ
    #[serde(default)]
    pub conform_meta: BTreeMap<AssetId, crate::conform::AssetConformMeta>,
    pub scenes: Vec<Scene>,
    pub active_scene_id: SceneId,
    /// AviUtl2 名前付きカラーパレット
    #[serde(default)]
    pub color_palette: ColorPalette,
    /// お気に入りフォント一覧（フォント視覚化ピッカーでピン留め表示）
    #[serde(default)]
    pub favorite_fonts: Vec<String>,
    /// v9.0 #55: OSC / MIDI-over-UDP / Stream Deck WebSocket ハードウェアコントローラー設定
    #[serde(default)]
    pub hardware_ctrl: crate::hardware_ctrl::HardwareControllerConfig,
    /// v9.0 #56: ローカル スマート DAM 索引データベース（代表色/BPM/LUFS/SHA-256 指紋）
    #[serde(default)]
    pub smart_dam: crate::smart_dam::SmartDamIndex,
    /// v10.0 #60: LAN 分散レンダーファーム設定（HMAC-SHA256 チャンク分散＆並列結合）
    #[serde(default)]
    pub render_farm: crate::cinema_os::RenderFarmConfig,
    /// v11.0 #62: 適応解像度プロキシ自動切替＆スマート事前レンダリング設定
    #[serde(default)]
    pub adaptive_playback: crate::perf_engine::AdaptivePlaybackConfig,
    /// v11.0 #64: リアルタイム・パフォーマンスプロファイラ HUD 設定
    #[serde(default)]
    pub profiler_hud: crate::perf_engine::ProfilerHudConfig,
    /// v14.0 #73: マルチプロジェクト・シリーズ制作＆ブランドデザインシステム設定
    #[serde(default)]
    pub brand_system: crate::v140_ecosystem::BrandDesignSystem,
    /// v14.0 #74: ローカル統計学習済みクリエイター編集スタイルプロファイル
    #[serde(default)]
    pub style_profile: crate::v140_ecosystem::EditingStyleProfile,
    /// v14.0 #76: WCAG 2.1 AAA アクセシビリティ＆色覚多様性プレビュー設定
    #[serde(default)]
    pub accessibility: crate::v140_ecosystem::AccessibilityConfig,
    /// v15.0 #77: リアルタイム GPU プレビュー直結 ＆ スワップチェーン最適化設定
    #[serde(default)]
    pub gpu_surface: crate::v150_hyperreal::GpuSurfacePresentConfig,
    /// v15.0 #78: マルチスレッド非同期フィルムストリップ ＆ マルチ解像度波形ピラミッド設定
    #[serde(default)]
    pub media_pyramid: crate::v150_hyperreal::MediaThumbnailWaveformConfig,
}

impl Project {
    pub const CURRENT_SCHEMA_VERSION: u32 = 1;

    pub fn new(name: impl Into<String>, settings: ProjectSettings) -> Self {
        let main_scene = Scene::new("Main", settings.width, settings.height, settings.fps);
        let active_scene_id = main_scene.id;
        Self {
            schema_version: Self::CURRENT_SCHEMA_VERSION,
            name: name.into(),
            settings,
            assets: Vec::new(),
            conform_meta: BTreeMap::new(),
            scenes: vec![main_scene],
            active_scene_id,
            color_palette: ColorPalette::default(),
            favorite_fonts: Vec::new(),
            hardware_ctrl: crate::hardware_ctrl::HardwareControllerConfig::default(),
            smart_dam: crate::smart_dam::SmartDamIndex::default(),
            render_farm: crate::cinema_os::RenderFarmConfig::default(),
            adaptive_playback: crate::perf_engine::AdaptivePlaybackConfig::default(),
            profiler_hud: crate::perf_engine::ProfilerHudConfig::default(),
            brand_system: crate::v140_ecosystem::BrandDesignSystem::default(),
            style_profile: crate::v140_ecosystem::EditingStyleProfile::default(),
            accessibility: crate::v140_ecosystem::AccessibilityConfig::default(),
            gpu_surface: crate::v150_hyperreal::GpuSurfacePresentConfig::default(),
            media_pyramid: crate::v150_hyperreal::MediaThumbnailWaveformConfig::default(),
        }
    }

    pub fn scene(&self, id: SceneId) -> Option<&Scene> {
        self.scenes.iter().find(|s| s.id == id)
    }

    pub fn active_scene(&self) -> Option<&Scene> {
        self.scenes.iter().find(|s| s.id == self.active_scene_id)
    }

    pub fn active_scene_mut(&mut self) -> Option<&mut Scene> {
        self.scenes
            .iter_mut()
            .find(|s| s.id == self.active_scene_id)
    }

    pub fn asset(&self, id: AssetId) -> Option<&AssetRef> {
        self.assets.iter().find(|a| a.id == id)
    }
}

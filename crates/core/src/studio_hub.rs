//! v7.0 #45: 役割別 6 スタジオ Hub UX カタログ ＆ `Ctrl+K` ファジー検索コマンドパレット
//! ＋ v7.0 #48: A/B スプリット比較ビュー設定モデル (`AbCompareConfig`)

use crate::project::SceneId;
use crate::settings::UiLanguage;
use serde::{Deserialize, Serialize};

/// v7.0 #45: トップバー統合用の役割別 6 スタジオ Hub 識別子
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StudioHubId {
    Edit,
    VfxMotion,
    Color,
    Audio,
    AiCollab,
    Deliver,
}

impl StudioHubId {
    pub const ALL: &'static [Self] = &[
        Self::Edit,
        Self::VfxMotion,
        Self::Color,
        Self::Audio,
        Self::AiCollab,
        Self::Deliver,
    ];

    pub fn slug(self) -> &'static str {
        match self {
            Self::Edit => "edit",
            Self::VfxMotion => "vfx_motion",
            Self::Color => "color",
            Self::Audio => "audio",
            Self::AiCollab => "ai_collab",
            Self::Deliver => "deliver",
        }
    }

    pub fn from_slug(slug: &str) -> Option<Self> {
        match slug.trim().to_ascii_lowercase().as_str() {
            "edit" | "nle" => Some(Self::Edit),
            "vfx_motion" | "vfx" | "motion" => Some(Self::VfxMotion),
            "color" | "grading" => Some(Self::Color),
            "audio" | "sound" => Some(Self::Audio),
            "ai_collab" | "ai" | "collab" => Some(Self::AiCollab),
            "deliver" | "export" => Some(Self::Deliver),
            _ => None,
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Self::Edit => "✂",
            Self::VfxMotion => "✨",
            Self::Color => "🎨",
            Self::Audio => "🎧",
            Self::AiCollab => "🤖",
            Self::Deliver => "📦",
        }
    }

    pub fn button_label(self, lang: UiLanguage) -> &'static str {
        match (self, lang) {
            (Self::Edit, UiLanguage::Japanese) => "✂ Edit",
            (Self::Edit, UiLanguage::English) => "✂ Edit",
            (Self::VfxMotion, UiLanguage::Japanese) => "✨ VFX & Motion",
            (Self::VfxMotion, UiLanguage::English) => "✨ VFX & Motion",
            (Self::Color, UiLanguage::Japanese) => "🎨 Color",
            (Self::Color, UiLanguage::English) => "🎨 Color",
            (Self::Audio, UiLanguage::Japanese) => "🎧 Audio",
            (Self::Audio, UiLanguage::English) => "🎧 Audio",
            (Self::AiCollab, UiLanguage::Japanese) => "🤖 AI & Collab",
            (Self::AiCollab, UiLanguage::English) => "🤖 AI & Collab",
            (Self::Deliver, UiLanguage::Japanese) => "📦 Deliver",
            (Self::Deliver, UiLanguage::English) => "📦 Deliver",
        }
    }

    pub fn summary(self, lang: UiLanguage) -> &'static str {
        match (self, lang) {
            (Self::Edit, UiLanguage::Japanese) => {
                "マルチカム・速度曲線/自動カット・キネティック字幕・.mogrtテンプレート・10k区間木＆プロキシ⇔原本TCコンフォーム"
            }
            (Self::Edit, UiLanguage::English) => {
                "Multicam, Speed Ramp & Cut Detect, Kinetic Subtitles, .mogrt Templates, 10k Interval Index & Proxy TC Conform"
            }
            (Self::VfxMotion, UiLanguage::Japanese) => {
                "手ぶれ補正/4点ピン・VFXペイント/ワイヤー消し・glTF 3D・2D IKリグ・2D物理・チャート・生成背景・3D照明・GPU 4K/8Kプール"
            }
            (Self::VfxMotion, UiLanguage::English) => {
                "Stabilizer/Corner Pin, VFX Paint/Inpaint, glTF 3D, 2D IK Rig, Physics, Data Charts, Generative BG & GPU 4K/8K Pool"
            }
            (Self::Color, UiLanguage::Japanese) => {
                "3-Wayホイール＆.cube 3D LUT・RGBカーブ/HSL/自動カラーマッチ・ACEScg/OCIO・35mmハレーション/フレア・A/B比較ビュー"
            }
            (Self::Color, UiLanguage::English) => {
                "3-Way Wheels & .cube LUT, RGB Curves/HSL/Color Match, ACEScg/OCIO, 35mm Cinema Finishing & A/B Split Compare"
            }
            (Self::Audio, UiLanguage::Japanese) => {
                "トラックミキサー/NR/ボーカル分離・3Dバイノーラル/True-Peak・自動BGM作曲・オフラインAI吹替・ポッドキャスト自動編集"
            }
            (Self::Audio, UiLanguage::English) => {
                "Track Mixer/NR/Stems, 3D Binaural/True-Peak, BGM Composer, Offline AI Dubbing & Podcast Auto-Director"
            }
            (Self::AiCollab, UiLanguage::Japanese) => {
                "ローカルAIビジョン・AI編集ディレクター＆レシピ・タイムラインDiff/3-Wayマージ＆レビュー・P2P CRDT・MCPカタログ"
            }
            (Self::AiCollab, UiLanguage::English) => {
                "Local AI Vision, Multi-Agent Director Recipes, Git Diff/3-Way Merge/Review, P2P CRDT & MCP Catalog"
            }
            (Self::Deliver, UiLanguage::Japanese) => {
                "マルチプラットフォーム1クリック納品・放送QC監査＆HTML5レビュー・CMX3600 EDL/FCPXML・納品検証＆ZIP・レンダーキュー"
            }
            (Self::Deliver, UiLanguage::English) => {
                "Multi-Platform Packager, Broadcast QC & HTML5 Review, CMX3600 EDL/FCPXML, Delivery ZIP & Render Queue"
            }
        }
    }
}

/// `Ctrl+K` コマンドパレットに登録される単一操作・パネル定義
#[derive(Debug, Clone, Copy)]
pub struct PaletteCommandEntry {
    pub id: &'static str,
    pub hub: Option<StudioHubId>,
    pub title_ja: &'static str,
    pub title_en: &'static str,
    pub roadmap_tag: &'static str,
    pub shortcut_hint: Option<&'static str>,
    pub keywords: &'static [&'static str],
}

impl PaletteCommandEntry {
    pub fn title(&self, lang: UiLanguage) -> &'static str {
        match lang {
            UiLanguage::Japanese => self.title_ja,
            UiLanguage::English => self.title_en,
        }
    }
}

/// v0.1〜v7.0 の全ワークスペース・全 6 スタジオ Hub パネル・主要クイックアクションを網羅する統合カタログ（機能ゼロ欠落）
pub const STUDIO_PALETTE_CATALOG: &[PaletteCommandEntry] = &[
    // --- 3 Workspaces (Tri-Workspace UX preserved) ---
    PaletteCommandEntry {
        id: "workspace.main_edit",
        hub: None,
        title_ja: "🎬 空間切替: メイン編集空間 (AviUtl2)",
        title_en: "🎬 Switch Workspace: Main Edit (AviUtl2 NLE)",
        roadmap_tag: "Core",
        shortcut_hint: Some("F1"),
        keywords: &["workspace", "main", "aviutl", "nle", "メイン編集", "空間"],
    },
    PaletteCommandEntry {
        id: "workspace.motion_composite",
        hub: None,
        title_ja: "✨ 空間切替: モーション合成空間 (After Effects)",
        title_en: "✨ Switch Workspace: Motion Composite (AE)",
        roadmap_tag: "Core",
        shortcut_hint: Some("F2"),
        keywords: &[
            "workspace",
            "motion",
            "ae",
            "graph",
            "keyframe",
            "モーション合成",
            "グラフエディタ",
        ],
    },
    PaletteCommandEntry {
        id: "workspace.node_composite",
        hub: None,
        title_ja: "🔀 空間切替: ノード合成空間 (Fusion / Nuke)",
        title_en: "🔀 Switch Workspace: Node Composite (Fusion / Nuke)",
        roadmap_tag: "#21",
        shortcut_hint: Some("F3"),
        keywords: &[
            "workspace",
            "node",
            "fusion",
            "nuke",
            "depth",
            "ノード合成",
            "#21",
        ],
    },
    // --- Hub 1: Edit ---
    PaletteCommandEntry {
        id: "hub.edit.multicam",
        hub: Some(StudioHubId::Edit),
        title_ja: "🎥 マルチカメラ編集 ＆ 音声相互相関自動同期",
        title_en: "🎥 Multicam Studio & Audio XCorr Auto-Sync",
        roadmap_tag: "#17",
        shortcut_hint: Some("1-9"),
        keywords: &[
            "multicam",
            "sync",
            "camera",
            "switch",
            "マルチカム",
            "同期",
            "#17",
        ],
    },
    PaletteCommandEntry {
        id: "hub.edit.speed_ramp",
        hub: Some(StudioHubId::Edit),
        title_ja: "⚡ スピードランプ曲線 ＆ 自動シーンカット検出",
        title_en: "⚡ Speed Ramp Time-Remap & Scene Edit Detection",
        roadmap_tag: "#39",
        shortcut_hint: None,
        keywords: &[
            "speed",
            "ramp",
            "bullet",
            "slow",
            "scene",
            "cut",
            "detect",
            "スピードランプ",
            "速度曲線",
            "カット検出",
            "#39",
        ],
    },
    PaletteCommandEntry {
        id: "hub.edit.kinetic_sub",
        hub: Some(StudioHubId::Edit),
        title_ja: "💬 ダイナミック・キネティック字幕 ＆ 多言語 CSV ローカライズ",
        title_en: "💬 Kinetic Subtitles & Multi-Locale CSV Switcher",
        roadmap_tag: "#28",
        shortcut_hint: None,
        keywords: &[
            "kinetic",
            "subtitle",
            "karaoke",
            "localize",
            "csv",
            "translate",
            "キネティック字幕",
            "多言語",
            "翻訳",
            "#28",
        ],
    },
    PaletteCommandEntry {
        id: "hub.edit.templates",
        hub: Some(StudioHubId::Edit),
        title_ja: "📐 モーショングラフィックス (.mogrt) ＆ プロジェクトテンプレート",
        title_en: "📐 Motion Graphics (.mogrt) & Project Templates",
        roadmap_tag: "#15",
        shortcut_hint: None,
        keywords: &[
            "template",
            "mogrt",
            "title",
            "lower third",
            "テンプレート",
            "雛形",
            "#15",
        ],
    },
    PaletteCommandEntry {
        id: "hub.edit.conform_index",
        hub: Some(StudioHubId::Edit),
        title_ja: "🌲 10,000+ 区間木インデックス ＆ プロキシ⇔原本タイムコード自動コンフォーム",
        title_en: "🌲 10k+ Interval Index & Proxy/Original Timecode Auto-Conform",
        roadmap_tag: "#48",
        shortcut_hint: None,
        keywords: &[
            "interval",
            "tree",
            "10000",
            "index",
            "proxy",
            "original",
            "timecode",
            "conform",
            "smpte",
            "区間木",
            "プロキシ",
            "コンフォーム",
            "タイムコード",
            "#48",
        ],
    },
    PaletteCommandEntry {
        id: "hub.edit.smart_dam",
        hub: Some(StudioHubId::Edit),
        title_ja: "🗂 ローカル スマート DAM（代表色/BPM/LUFS 索引・類似ショット検索・一括自動再リンク）",
        title_en: "🗂 Local Smart DAM (Color/BPM/LUFS Index, Similar Shot Search & Auto-Relink)",
        roadmap_tag: "#56",
        shortcut_hint: None,
        keywords: &[
            "dam",
            "asset",
            "smart bin",
            "similar",
            "color",
            "bpm",
            "lufs",
            "relink",
            "sha256",
            "スマートビン",
            "類似ショット",
            "自動再リンク",
            "索引",
            "#56",
        ],
    },
    PaletteCommandEntry {
        id: "hub.edit.filmstrip_waveform_pyramid",
        hub: Some(StudioHubId::Edit),
        title_ja: "🎞 非同期フィルムストリップ ＆ 4 段階マルチ解像度波形ピラミッド",
        title_en: "🎞 Async Filmstrip Thumbnails & 4-Level Multi-Res Waveform Pyramid",
        roadmap_tag: "#78",
        shortcut_hint: None,
        keywords: &[
            "filmstrip",
            "thumbnail",
            "waveform",
            "pyramid",
            "mip",
            "zoom",
            "parallel",
            "フィルムストリップ",
            "サムネイル",
            "波形ピラミッド",
            "マルチ解像度",
            "#78",
        ],
    },
    PaletteCommandEntry {
        id: "hub.edit.adaptive_prerender",
        hub: Some(StudioHubId::Edit),
        title_ja: "⚡ 適応解像度プロキシ自動切替 ＆ スマート事前レンダリング",
        title_en: "⚡ Adaptive Resolution Playback & Smart Background Prerender",
        roadmap_tag: "#62",
        shortcut_hint: None,
        keywords: &[
            "adaptive",
            "playback",
            "proxy",
            "prerender",
            "hotspot",
            "8k",
            "4k",
            "適応解像度",
            "事前レンダリング",
            "先読み",
            "#62",
        ],
    },
    // --- Hub 2: VFX & Motion ---
    PaletteCommandEntry {
        id: "hub.vfx.temporal_denoise_v280",
        hub: Some(StudioHubId::VfxMotion),
        title_ja: "🧼 時間軸 NLM/ウェーブレットデノイズ ＆ フィルムデグレイン（26th WGSL）",
        title_en: "🧼 Temporal NLM/Wavelet Denoiser & Film Degrain (26th WGSL)",
        roadmap_tag: "#129",
        shortcut_hint: None,
        keywords: &[
            "denoise",
            "degrain",
            "temporal",
            "nlm",
            "wavelet",
            "iso",
            "wgsl",
            "デノイズ",
            "ノイズ除去",
            "デグレイン",
            "#129",
        ],
    },
    PaletteCommandEntry {
        id: "hub.vfx.camera_projection_v280",
        hub: Some(StudioHubId::VfxMotion),
        title_ja: "🎥 3D カメラプロジェクション ＆ マットペインティング・パララックス合成",
        title_en: "🎥 3D Camera Projection & Matte Painting Parallax Compositor",
        roadmap_tag: "#130",
        shortcut_hint: None,
        keywords: &[
            "projection",
            "matte",
            "parallax",
            "2.5d",
            "camera",
            "cyclorama",
            "プロジェクション",
            "マットペインティング",
            "視差",
            "#130",
        ],
    },
    PaletteCommandEntry {
        id: "hub.vfx.lens_distortion_v270",
        hub: Some(StudioHubId::VfxMotion),
        title_ja: "🔭 レンズ歪み補正 ＆ アナモルフィック光学キャリブレーション（25th WGSL）",
        title_en: "🔭 Lens Distortion & Anamorphic Optical Calibration (25th WGSL)",
        roadmap_tag: "#125",
        shortcut_hint: None,
        keywords: &[
            "lens",
            "distortion",
            "brown-conrady",
            "anamorphic",
            "desqueeze",
            "chromatic",
            "wgsl",
            "レンズ歪み",
            "アナモルフィック",
            "色収差",
            "#125",
        ],
    },
    PaletteCommandEntry {
        id: "hub.vfx.gpu_graph_v110",
        hub: Some(StudioHubId::VfxMotion),
        title_ja: "🚀 ゼロコピー GPU レンダリンググラフ（VRAM 連結 ＆ 全 26 WGSL 検証）",
        title_en: "🚀 Zero-Copy GPU Render Graph (VRAM Chaining & 26 WGSL Shaders)",
        roadmap_tag: "#61",
        shortcut_hint: None,
        keywords: &[
            "gpu",
            "zero copy",
            "vram",
            "wgsl",
            "dag",
            "8k",
            "tiling",
            "compute",
            "ゼロコピー",
            "レンダリンググラフ",
            "#61",
        ],
    },
    PaletteCommandEntry {
        id: "hub.vfx.skinned_3d_char",
        hub: Some(StudioHubId::VfxMotion),
        title_ja: "🦴 3D スキニングキャラクター（glTF/VRM LBS ＆ モーフ表情制御）",
        title_en: "🦴 Skeletal 3D Character (glTF/VRM LBS Skinning & Morph Expressions)",
        roadmap_tag: "#69",
        shortcut_hint: None,
        keywords: &[
            "skinned",
            "skeletal",
            "lbs",
            "vrm",
            "gltf",
            "morph",
            "blendshape",
            "3d character",
            "スキニング",
            "ボーン",
            "モーフ",
            "表情",
            "#69",
        ],
    },
    PaletteCommandEntry {
        id: "hub.vfx.volumetric_shader_graph",
        hub: Some(StudioHubId::VfxMotion),
        title_ja: "🌫 3D ボリューメトリック VFX ＆ ビジュアル WGSL シェーダーエディタ",
        title_en: "🌫 3D Volumetric VFX (Fog/Clouds/Lasers) & Visual WGSL Shader Graph",
        roadmap_tag: "#70",
        shortcut_hint: None,
        keywords: &[
            "volumetric",
            "fog",
            "clouds",
            "laser",
            "raymarch",
            "wgsl",
            "shader graph",
            "crt",
            "watercolor",
            "ボリューメトリック",
            "霧",
            "雲",
            "レーザー",
            "シェーダーエディタ",
            "#70",
        ],
    },
    PaletteCommandEntry {
        id: "hub.vfx.voronoi_fracture_coupled",
        hub: Some(StudioHubId::VfxMotion),
        title_ja: "💥 Voronoi 破砕シミュレーション ＆ 流体-剛体・クロス連成物理",
        title_en: "💥 Voronoi Fracture Destruction & Fluid-Rigid/Cloth Coupled Physics",
        roadmap_tag: "#71",
        shortcut_hint: None,
        keywords: &[
            "voronoi",
            "fracture",
            "shatter",
            "destruction",
            "explosion",
            "coupled",
            "fluid",
            "cloth",
            "破砕",
            "破壊",
            "連成物理",
            "爆散",
            "#71",
        ],
    },
    PaletteCommandEntry {
        id: "hub.vfx.gaussian_splat_nerf",
        hub: Some(StudioHubId::VfxMotion),
        title_ja: "✨ 3D ガウシアンスプラッティング（3DGS .ply）＆ 簡易 NeRF ボリューム合成",
        title_en: "✨ 3D Gaussian Splatting (3DGS .ply) & Lightweight NeRF Volume Compositing",
        roadmap_tag: "#79",
        shortcut_hint: None,
        keywords: &[
            "3dgs",
            "gaussian",
            "splat",
            "splatting",
            "ply",
            "nerf",
            "radiance",
            "volume",
            "3d",
            "ガウシアン",
            "スプラッティング",
            "#79",
        ],
    },
    PaletteCommandEntry {
        id: "hub.vfx.inpaint_roto_matte2",
        hub: Some(StudioHubId::VfxMotion),
        title_ja: "🪄 ローカル AI インペインティング（動画オブジェクト除去）＆ ロトマット 2.0",
        title_en: "🪄 Local AI Video Inpainting (Object Removal) & Roto Matte 2.0",
        roadmap_tag: "#81",
        shortcut_hint: None,
        keywords: &[
            "inpaint",
            "inpainting",
            "remove",
            "patchmatch",
            "roto",
            "matte",
            "trimap",
            "hair",
            "despill",
            "インペインティング",
            "オブジェクト除去",
            "ロトマット",
            "#81",
        ],
    },
    PaletteCommandEntry {
        id: "hub.vfx.deep_compositing",
        hub: Some(StudioHubId::VfxMotion),
        title_ja: "🧊 マルチレイヤー Deep Compositing（深度サンプル合成 ＆ VEDP）",
        title_en: "🧊 Multi-Layer Deep Compositing (Depth Sample Merge & Holdout-Free)",
        roadmap_tag: "#82",
        shortcut_hint: None,
        keywords: &[
            "deep",
            "compositing",
            "depth",
            "sample",
            "holdout",
            "fog",
            "vedeep",
            "ディープ合成",
            "深度サンプル",
            "#82",
        ],
    },
    PaletteCommandEntry {
        id: "hub.vfx.slam_6dof_ar",
        hub: Some(StudioHubId::VfxMotion),
        title_ja: "📍 6DoF SLAM カメラトラッキング ＆ AR オクルージョン合成",
        title_en: "📍 6DoF SLAM Camera Tracking & AR Depth Occlusion Compositing",
        roadmap_tag: "#83",
        shortcut_hint: None,
        keywords: &[
            "slam",
            "6dof",
            "camera track",
            "pnp",
            "ground plane",
            "ar",
            "occlusion",
            "カメラ追跡",
            "オクルージョン",
            "#83",
        ],
    },
    PaletteCommandEntry {
        id: "hub.vfx.procedural_3d_world_crowd",
        hub: Some(StudioHubId::VfxMotion),
        title_ja: "🌍 プロシージャル 3D 世界・気象（雨雪雷）・群衆 Boids ジェネレータ",
        title_en: "🌍 Procedural 3D World, Weather (Rain/Snow/Storm) & Boids Crowd Generator",
        roadmap_tag: "#90",
        shortcut_hint: None,
        keywords: &[
            "procedural",
            "world",
            "terrain",
            "fbm",
            "city",
            "weather",
            "rain",
            "snow",
            "thunder",
            "boids",
            "crowd",
            "プロシージャル",
            "群衆",
            "気象",
            "#90",
        ],
    },
    PaletteCommandEntry {
        id: "hub.vfx.optical_flow_v2_retime",
        hub: Some(StudioHubId::VfxMotion),
        title_ja: "🌊 Optical Flow 2.0 ＆ 120/240fps フレーム補間・モーションブラー再合成",
        title_en: "🌊 Optical Flow 2.0 & 120/240fps Frame Interpolation / Motion Blur",
        roadmap_tag: "#93",
        shortcut_hint: None,
        keywords: &[
            "optical flow",
            "retime",
            "120fps",
            "240fps",
            "slow motion",
            "interpolation",
            "motion blur",
            "occlusion",
            "オプティカルフロー",
            "フレーム補間",
            "スローモーション",
            "#93",
        ],
    },
    PaletteCommandEntry {
        id: "hub.vfx.virtual_prod_icvfx",
        hub: Some(StudioHubId::VfxMotion),
        title_ja: "🎥 バーチャルプロダクション ICVFX（LED ウォール視差錐台・モアレ低減）",
        title_en: "🎥 Virtual Production ICVFX (LED Wall Frustum & Moire Mitigation)",
        roadmap_tag: "#94",
        shortcut_hint: None,
        keywords: &[
            "icvfx",
            "virtual production",
            "led wall",
            "frustum",
            "genlock",
            "moire",
            "バーチャルプロダクション",
            "視差錐台",
            "モアレ",
            "#94",
        ],
    },
    PaletteCommandEntry {
        id: "hub.vfx.neural_relight_intrinsic",
        hub: Some(StudioHubId::VfxMotion),
        title_ja: "💡 固有画像分解（Albedo/Shading/Specular）＆ AI ポートレート再ライティング",
        title_en: "💡 Intrinsic Image Decomposition & Deterministic Portrait Relighting",
        roadmap_tag: "#97",
        shortcut_hint: None,
        keywords: &[
            "relight",
            "intrinsic",
            "albedo",
            "shading",
            "specular",
            "rembrandt",
            "kelvin",
            "再ライティング",
            "固有画像",
            "#97",
        ],
    },
    PaletteCommandEntry {
        id: "hub.vfx.volumetric_4dgs_sculpt",
        hub: Some(StudioHubId::VfxMotion),
        title_ja: "🧊 3DGS/4DGS ボリューメトリック彫刻・SH 色補正 ＆ 時間変形再生",
        title_en: "🧊 3DGS/4DGS Volumetric Sculpting, SH Color Grade & 4D Playback",
        roadmap_tag: "#98",
        shortcut_hint: None,
        keywords: &[
            "4dgs",
            "3dgs",
            "sculpt",
            "gaussian",
            "volumetric",
            "splat",
            "彫刻",
            "ボリューメトリック",
            "#98",
        ],
    },
    PaletteCommandEntry {
        id: "hub.vfx.ar_live_studio_3d_set",
        hub: Some(StudioHubId::VfxMotion),
        title_ja: "🎬 リアルタイム AR ライブスタジオ（クロマキー不要＋3D 仮想セット・第 19 WGSL）",
        title_en: "🎬 Realtime AR Live Studio (Keyless Matte + 3D Virtual Set, 19th WGSL)",
        roadmap_tag: "#102",
        shortcut_hint: None,
        keywords: &[
            "ar",
            "virtual studio",
            "keyless",
            "segmentation",
            "spill",
            "virtual set",
            "monitor",
            "ライブスタジオ",
            "仮想セット",
            "#102",
        ],
    },
    PaletteCommandEntry {
        id: "hub.vfx.openusd_usda_native",
        hub: Some(StudioHubId::VfxMotion),
        title_ja: "🌐 Pure-Rust OpenUSD（.usda）ネイティブシーングラフ ＆ TimeSamples 往復",
        title_en: "🌐 Pure-Rust OpenUSD (.usda) Native Scene Graph & TimeSamples Roundtrip",
        roadmap_tag: "#105",
        shortcut_hint: None,
        keywords: &[
            "usd",
            "openusd",
            "usda",
            "pixar",
            "xform",
            "camera",
            "domelight",
            "timesamples",
            "シーングラフ",
            "#105",
        ],
    },
    PaletteCommandEntry {
        id: "hub.vfx.exr_relight_3d",
        hub: Some(StudioHubId::VfxMotion),
        title_ja: "💡 OpenEXR 16-bit マルチチャンネル ＆ 深度/法線 3D リライティング",
        title_en: "💡 OpenEXR 16-bit Multi-Channel I/O & Z-Depth/Normal 3D Relighting",
        roadmap_tag: "#72",
        shortcut_hint: None,
        keywords: &[
            "exr",
            "openexr",
            "multichannel",
            "relight",
            "normal",
            "depth",
            "z-depth",
            "bokeh",
            "リライティング",
            "法線",
            "深度",
            "マルチチャンネル",
            "#72",
        ],
    },
    PaletteCommandEntry {
        id: "hub.vfx.typography_v2_repeater",
        hub: Some(StudioHubId::VfxMotion),
        title_ja: "🈳 縦書き/ルビ組版・シェイプリピーター ＆ 3D ベベルタイトル",
        title_en: "🈳 Vertical Ruby Typography, Shape Repeater & 3D Bevel Extrusion",
        roadmap_tag: "#68",
        shortcut_hint: None,
        keywords: &[
            "vertical",
            "ruby",
            "furigana",
            "kinsoku",
            "tatechuyoko",
            "repeater",
            "radial",
            "spiral",
            "bevel",
            "3d text",
            "縦書き",
            "ルビ",
            "ふりがな",
            "禁則",
            "縦中横",
            "リピーター",
            "ベベル",
            "#68",
        ],
    },
    PaletteCommandEntry {
        id: "hub.vfx.stabilize_pin",
        hub: Some(StudioHubId::VfxMotion),
        title_ja: "📹 自動 2D 手ぶれ補正 ＆ 平面 4 点コーナーピン合成",
        title_en: "📹 2D Video Stabilizer & Planar 4-Point Corner Pin",
        roadmap_tag: "#26",
        shortcut_hint: None,
        keywords: &[
            "stabilize",
            "shake",
            "corner",
            "pin",
            "homography",
            "手ぶれ補正",
            "コーナーピン",
            "#26",
        ],
    },
    PaletteCommandEntry {
        id: "hub.vfx.paint_inpaint",
        hub: Some(StudioHubId::VfxMotion),
        title_ja: "🖌 非破壊 VFX ペイント / クローンスタンプ / ワイヤー消し / 秘匿ぼかし",
        title_en: "🖌 Non-Destructive VFX Paint, Clone Stamp, Wire Erase & Redact",
        roadmap_tag: "#42",
        shortcut_hint: None,
        keywords: &[
            "vfx",
            "paint",
            "clone",
            "wire",
            "erase",
            "inpaint",
            "blur",
            "redact",
            "mosaic",
            "ペイント",
            "ワイヤー消し",
            "クローン",
            "モザイク",
            "#42",
        ],
    },
    PaletteCommandEntry {
        id: "hub.vfx.spatial_360",
        hub: Some(StudioHubId::VfxMotion),
        title_ja: "🌐 360° 全天球動画（OverCapture / Tiny Planet / 水平ロック）＆ 空間 3D",
        title_en: "🌐 360° Equirectangular OverCapture / Tiny Planet / Horizon Lock & Spatial 3D",
        roadmap_tag: "#57",
        shortcut_hint: None,
        keywords: &[
            "360",
            "vr",
            "equirectangular",
            "overcapture",
            "tiny planet",
            "horizon lock",
            "stereo",
            "sbs",
            "anaglyph",
            "全天球",
            "水平ロック",
            "空間3d",
            "#57",
        ],
    },
    PaletteCommandEntry {
        id: "hub.vfx.fluid_cloth_ibl",
        hub: Some(StudioHubId::VfxMotion),
        title_ja: "🔥 決定論 2D 流体（煙・炎・インク）・クロス物理 ＆ 3D シャドウ/HDRI IBL",
        title_en: "🔥 Deterministic 2D Navier-Stokes Fluids, PBD Cloth & 3D Shadow Map / HDRI IBL",
        roadmap_tag: "#58",
        shortcut_hint: None,
        keywords: &[
            "fluid",
            "navier",
            "stokes",
            "smoke",
            "fire",
            "ink",
            "cloth",
            "pbd",
            "shadow",
            "hdri",
            "ibl",
            "流体",
            "クロス",
            "シャドウ",
            "#58",
        ],
    },
    PaletteCommandEntry {
        id: "hub.vfx.mocap_retarget",
        hub: Some(StudioHubId::VfxMotion),
        title_ja: "🏃 BVH / 動画シルエット モーションキャプチャ → 2D/3D リターゲット（足接地ロック）",
        title_en: "🏃 BVH / Video Silhouette Motion Capture & Foot-Lock Rig Retargeting",
        roadmap_tag: "#59",
        shortcut_hint: None,
        keywords: &[
            "bvh",
            "mocap",
            "motion capture",
            "silhouette",
            "retarget",
            "foot lock",
            "skeleton",
            "モーションキャプチャ",
            "リターゲット",
            "足接地",
            "#59",
        ],
    },
    PaletteCommandEntry {
        id: "hub.vfx.scene3d",
        hub: Some(StudioHubId::VfxMotion),
        title_ja: "🧊 3D メッシュ / glTF 2.0 PBR シーン ＆ 3D カメラトラッカー",
        title_en: "🧊 3D Mesh / glTF 2.0 PBR & 3D Camera Tracker",
        roadmap_tag: "#30",
        shortcut_hint: None,
        keywords: &[
            "3d",
            "mesh",
            "gltf",
            "glb",
            "pbr",
            "extrude",
            "camera",
            "tracker",
            "立体テキスト",
            "#30",
        ],
    },
    PaletteCommandEntry {
        id: "hub.vfx.rig2d_ik",
        hub: Some(StudioHubId::VfxMotion),
        title_ja: "🦴 2D スケルトンボーン ＆ 2-Bone IK パペットリギング",
        title_en: "🦴 2D Skeleton Bones & 2-Bone IK Puppet Rigging",
        roadmap_tag: "#37",
        shortcut_hint: None,
        keywords: &[
            "rig",
            "bone",
            "ik",
            "fk",
            "puppet",
            "character",
            "ボーン",
            "パペット",
            "立ち絵",
            "#37",
        ],
    },
    PaletteCommandEntry {
        id: "hub.vfx.physics2d",
        hub: Some(StudioHubId::VfxMotion),
        title_ja: "🏀 決定論的 2D リジッドボディ物理演算 ＆ キーフレームベイク",
        title_en: "🏀 Deterministic 2D Rigid-Body Physics & Keyframe Bake",
        roadmap_tag: "#34",
        shortcut_hint: None,
        keywords: &[
            "physics",
            "gravity",
            "bounce",
            "domino",
            "vortex",
            "bake",
            "物理演算",
            "重力",
            "#34",
        ],
    },
    PaletteCommandEntry {
        id: "hub.vfx.data_chart",
        hub: Some(StudioHubId::VfxMotion),
        title_ja: "📊 データ駆動モーショングラフィックス ＆ インフォグラフィックチャート",
        title_en: "📊 Data-Driven Motion Graphics & Infographic Charts",
        roadmap_tag: "#41",
        shortcut_hint: None,
        keywords: &[
            "data",
            "chart",
            "bar",
            "line",
            "donut",
            "kpi",
            "csv",
            "infographic",
            "チャート",
            "グラフ",
            "#41",
        ],
    },
    PaletteCommandEntry {
        id: "hub.vfx.generative_bg_foley",
        hub: Some(StudioHubId::VfxMotion),
        title_ja: "🌌 プロシージャル動画背景ジェネレーター ＆ Foley/SFX 効果音シンセ",
        title_en: "🌌 Procedural Video Backgrounds & 48kHz Foley/SFX Synth",
        roadmap_tag: "#35",
        shortcut_hint: None,
        keywords: &[
            "generative",
            "background",
            "aurora",
            "bokeh",
            "foley",
            "sfx",
            "whoosh",
            "背景生成",
            "効果音",
            "#35",
        ],
    },
    PaletteCommandEntry {
        id: "hub.vfx.lighting_mblur",
        hub: Some(StudioHubId::VfxMotion),
        title_ja: "💡 3D ライティング・シャドウ ＆ シャッター角モーションブラー",
        title_en: "💡 3D Scene Lighting & Shutter-Angle Motion Blur",
        roadmap_tag: "#16",
        shortcut_hint: None,
        keywords: &[
            "light",
            "shadow",
            "motion blur",
            "shutter",
            "particle",
            "vector",
            "ライト",
            "モーションブラー",
            "#16",
        ],
    },
    PaletteCommandEntry {
        id: "hub.vfx.gpu_pool",
        hub: Some(StudioHubId::VfxMotion),
        title_ja: "⚡ GPU-Resident 4K/8K フレームプール ＆ WGSL 高速コンピュートパス",
        title_en: "⚡ GPU-Resident 4K/8K Frame Pool & WGSL Fast-Path Compute",
        roadmap_tag: "#29/#47",
        shortcut_hint: None,
        keywords: &[
            "gpu",
            "wgpu",
            "wgsl",
            "compute",
            "4k",
            "8k",
            "pool",
            "vram",
            "benchmark",
            "フレームプール",
            "#29",
            "#47",
        ],
    },
    PaletteCommandEntry {
        id: "hub.vfx.planar_roto",
        hub: Some(StudioHubId::VfxMotion),
        title_ja: "🎯 4 点平面ホモグラフィ追跡 ＆ エッジ吸着キーフレームロトブラシ",
        title_en: "🎯 4-Point Planar Homography Tracker & Edge-Snapping Roto Brush",
        roadmap_tag: "#49",
        shortcut_hint: None,
        keywords: &[
            "planar",
            "homography",
            "ransac",
            "tracker",
            "roto",
            "rotobrush",
            "sobel",
            "mask",
            "平面追跡",
            "ロトブラシ",
            "#49",
        ],
    },
    PaletteCommandEntry {
        id: "hub.vfx.motion_foundry",
        hub: Some(StudioHubId::VfxMotion),
        title_ja: "🖋 SVG パスモーフィング・Text-on-Path・グリッドワープ＆変位",
        title_en: "🖋 SVG Path Morphing, Text-on-Path & Grid Warp / Displacement",
        roadmap_tag: "#50",
        shortcut_hint: None,
        keywords: &[
            "svg",
            "morph",
            "path",
            "text on path",
            "warp",
            "grid",
            "displacement",
            "モーフィング",
            "曲線テキスト",
            "ワープ",
            "#50",
        ],
    },
    PaletteCommandEntry {
        id: "hub.vfx.optical_vfx",
        hub: Some(StudioHubId::VfxMotion),
        title_ja: "🔭 シネマ光学 VFX（擬似深度ボケ Rack Focus・ゴッドレイ・レンズ歪み/色収差）",
        title_en: "🔭 Cinema Optical VFX (Rack Focus Bokeh, God Rays, Lens Distortion & CA)",
        roadmap_tag: "#51",
        shortcut_hint: None,
        keywords: &[
            "bokeh",
            "rack focus",
            "depth",
            "god rays",
            "lens",
            "distortion",
            "brown conrady",
            "chromatic aberration",
            "ボケ",
            "ゴッドレイ",
            "レンズ歪み",
            "色収差",
            "#51",
        ],
    },
    PaletteCommandEntry {
        id: "hub.vfx.vtuber_mesh",
        hub: Some(StudioHubId::VfxMotion),
        title_ja: "🦊 VTuber 2D 三角メッシュ変形・Verlet 物理揺れ・UDP OSC / VMC 顔トラッキング",
        title_en: "🦊 VTuber 2D Triangle Mesh, Verlet Hair Physics & UDP OSC/VMC Face Tracking",
        roadmap_tag: "#54",
        shortcut_hint: None,
        keywords: &[
            "vtuber",
            "live2d",
            "mesh",
            "blendshape",
            "verlet",
            "hair",
            "vmc",
            "osc",
            "face",
            "avatar",
            "顔トラッキング",
            "物理揺れ",
            "立ち絵",
            "#54",
        ],
    },
    PaletteCommandEntry {
        id: "hub.vfx.spatial_video_stereo",
        hub: Some(StudioHubId::VfxMotion),
        title_ja: "🥽 Spatial Video / MV-HEVC ステレオ視差＆コンフォート最適化（第 21 WGSL）",
        title_en: "🥽 Spatial Video / MV-HEVC Stereo Disparity & Comfort Zone Optimizer (21st WGSL)",
        roadmap_tag: "#109",
        shortcut_hint: None,
        keywords: &[
            "spatial",
            "mv-hevc",
            "vision pro",
            "stereo",
            "sbs",
            "disparity",
            "comfort",
            "ipd",
            "立体視",
            "視差",
            "#109",
        ],
    },
    PaletteCommandEntry {
        id: "hub.vfx.alembic_fbx_interchange",
        hub: Some(StudioHubId::VfxMotion),
        title_ja: "📦 Pure-Rust Alembic / FBX ASCII 3D カメラ・メッシュ往復相互運用",
        title_en: "📦 Pure-Rust Alembic / FBX ASCII 3D Camera & Mesh Roundtrip Interchange",
        roadmap_tag: "#113",
        shortcut_hint: None,
        keywords: &[
            "alembic",
            "fbx",
            "ascii",
            "interchange",
            "3d",
            "camera",
            "mesh",
            "roundtrip",
            "相互運用",
            "#113",
        ],
    },
    PaletteCommandEntry {
        id: "hub.vfx.typography_physics_sim",
        hub: Some(StudioHubId::VfxMotion),
        title_ja: "🔤 プロシージャル 2D/3D タイポグラフィ物理（重力・ばね・流体溶解・螺旋モーフ）",
        title_en: "🔤 Procedural 2D/3D Typography Physics (Gravity, Spring, Fluid Dissolve & Morph)",
        roadmap_tag: "#115",
        shortcut_hint: None,
        keywords: &[
            "typography",
            "physics",
            "gravity",
            "spring",
            "dissolve",
            "morph",
            "text",
            "タイポグラフィ",
            "物理文字",
            "#115",
        ],
    },
    PaletteCommandEntry {
        id: "hub.vfx.wgsl_24_microbench_profiler",
        hub: Some(StudioHubId::VfxMotion),
        title_ja: "⏱ 全 24 WGSL パイプライン統合マイクロベンチマーク ＆ 回帰プロファイラ",
        title_en: "⏱ All-24 WGSL Pipeline Micro-Benchmark & Regression Trace Profiler",
        roadmap_tag: "#123",
        shortcut_hint: None,
        keywords: &[
            "wgsl",
            "benchmark",
            "profiler",
            "24",
            "microbench",
            "trace",
            "gpu",
            "ベンチマーク",
            "#123",
        ],
    },
    PaletteCommandEntry {
        id: "hub.vfx.rolling_shutter_breathing",
        hub: Some(StudioHubId::VfxMotion),
        title_ja: "📷 スマートローリングシャッター ＆ レンズブリージング自動補正",
        title_en: "📷 Smart Rolling Shutter & Lens Focus Breathing Auto-Correction",
        roadmap_tag: "#118",
        shortcut_hint: None,
        keywords: &[
            "rolling shutter",
            "jello",
            "cmos",
            "breathing",
            "focus breathing",
            "warp",
            "ローリングシャッター",
            "ブリージング",
            "#118",
        ],
    },
    // --- Hub 3: Color ---
    PaletteCommandEntry {
        id: "hub.color.primary_lut",
        hub: Some(StudioHubId::Color),
        title_ja: "🎡 3-Way カラーホイール ＆ .cube 3D LUT ＆ ビデオスコープ",
        title_en: "🎡 3-Way Color Wheels, .cube 3D LUT & Video Scopes",
        roadmap_tag: "#13",
        shortcut_hint: Some("Ctrl+Shift+S"),
        keywords: &[
            "color",
            "lut",
            "cube",
            "lift",
            "gamma",
            "gain",
            "waveform",
            "vectorscope",
            "parade",
            "カラーホイール",
            "スコープ",
            "#13",
        ],
    },
    PaletteCommandEntry {
        id: "hub.color.curves_hsl_match",
        hub: Some(StudioHubId::Color),
        title_ja: "📈 RGB トーンカーブ / HSL 二次色補正 / 自動ショットカラーマッチ",
        title_en: "📈 RGB Tone Curves, HSL Qualifier & Auto Shot Color Match",
        roadmap_tag: "#25",
        shortcut_hint: None,
        keywords: &[
            "curve",
            "hsl",
            "qualifier",
            "skin",
            "color match",
            "reinhard",
            "トーンカーブ",
            "二次色補正",
            "カラーマッチ",
            "#25",
        ],
    },
    PaletteCommandEntry {
        id: "hub.color.aces_ocio",
        hub: Some(StudioHubId::Color),
        title_ja: "🎬 ACEScg / OpenColorIO v2 プロカラー管理 ＆ カメラ Log IDT",
        title_en: "🎬 ACEScg / OpenColorIO v2 Pipeline & Camera Log IDT",
        roadmap_tag: "#33",
        shortcut_hint: None,
        keywords: &[
            "aces",
            "acescg",
            "ocio",
            "slog3",
            "vlog",
            "logc3",
            "agx",
            "p3",
            "rec2020",
            "カラー管理",
            "#33",
        ],
    },
    PaletteCommandEntry {
        id: "hub.color.cinema_finishing",
        hub: Some(StudioHubId::Color),
        title_ja: "🎞 35mm ハレーション・アナモルフィックフレア・グレイン・SMPTE バーンイン",
        title_en: "🎞 35mm Halation, Anamorphic Flare, Film Grain & Burn-In",
        roadmap_tag: "#40",
        shortcut_hint: None,
        keywords: &[
            "halation",
            "anamorphic",
            "flare",
            "grain",
            "letterbox",
            "burnin",
            "ハレーション",
            "フレア",
            "グレイン",
            "#40",
        ],
    },
    PaletteCommandEntry {
        id: "hub.color.ab_compare",
        hub: Some(StudioHubId::Color),
        title_ja: "🌓 A/B スプリット比較ビュー（垂直/水平/斜めワイプ・差分・静止画A比較）",
        title_en: "🌓 A/B Split Wipe Comparison View (Vertical / Horizontal / Diagonal / Diff)",
        roadmap_tag: "#48",
        shortcut_hint: Some("Alt+W"),
        keywords: &[
            "ab",
            "split",
            "wipe",
            "compare",
            "before",
            "after",
            "still",
            "diff",
            "スプリット",
            "比較",
            "ワイプ",
            "#48",
        ],
    },
    PaletteCommandEntry {
        id: "hub.color.hdr_mastering",
        hub: Some(StudioHubId::Color),
        title_ja: "☀ HDR マスタリング（PQ 4000nit / HLG / MaxCLL / Dolby Vision XML）",
        title_en: "☀ HDR Mastering (ST 2084 PQ 4000nit / HLG / MaxCLL / Dolby Vision XML)",
        roadmap_tag: "#65",
        shortcut_hint: None,
        keywords: &[
            "hdr",
            "hdr10",
            "pq",
            "st2084",
            "hlg",
            "dolby",
            "vision",
            "maxcll",
            "maxfall",
            "nit",
            "4000nit",
            "マスタリング",
            "トーンマップ",
            "#65",
        ],
    },
    PaletteCommandEntry {
        id: "hub.color.power_window_warper",
        hub: Some(StudioHubId::Color),
        title_ja: "🎨 パワーウィンドウ・6×6 カラーワーパー ＆ フィルムプリント (2383/3513)",
        title_en: "🎨 Tracked Power Windows, 6x6 Color Warper & Film Print (Kodak 2383 / Fuji 3513)",
        roadmap_tag: "#66",
        shortcut_hint: None,
        keywords: &[
            "power window",
            "color warper",
            "warper",
            "kodak",
            "2383",
            "fuji",
            "3513",
            "film print",
            "vignette",
            "パワーウィンドウ",
            "カラーワーパー",
            "フィルムプリント",
            "#66",
        ],
    },
    PaletteCommandEntry {
        id: "hub.color.camera_raw_debayer",
        hub: Some(StudioHubId::Color),
        title_ja: "📷 Camera RAW / CinemaDNG / ARRIRAW デベイヤ ＆ ログ現像",
        title_en: "📷 Camera RAW / CinemaDNG / ARRIRAW Debayer & ACEScg Log Develop",
        roadmap_tag: "#84",
        shortcut_hint: None,
        keywords: &[
            "raw",
            "dng",
            "cinemadng",
            "arriraw",
            "bayer",
            "debayer",
            "demosaic",
            "kelvin",
            "iso",
            "acescg",
            "デベイヤ",
            "RAW現像",
            "#84",
        ],
    },
    PaletteCommandEntry {
        id: "hub.color.hardware_color_panel",
        hub: Some(StudioHubId::Color),
        title_ja: "🎛 Euphonix / Tangent 互換ハードウェアカラーパネルマッピング",
        title_en: "🎛 Euphonix / Tangent Hardware Color Panel Mapping & LED Feedback",
        roadmap_tag: "#88",
        shortcut_hint: None,
        keywords: &[
            "tangent",
            "euphonix",
            "eucon",
            "color panel",
            "trackball",
            "surface",
            "element",
            "wave2",
            "mc color",
            "カラーパネル",
            "トラックボール",
            "#88",
        ],
    },
    PaletteCommandEntry {
        id: "hub.color.pro_qc_scopes_cie_peak",
        hub: Some(StudioHubId::Color),
        title_ja: "🔬 プロフェッショナル QC スコープ群（CIE 1931 色度図 / 3D LUT / 位相相関 / 4x True Peak）",
        title_en: "🔬 Pro QC Scopes (CIE 1931 Chromaticity / 3D LUT Cube / Phase / 4x True Peak)",
        roadmap_tag: "#104",
        shortcut_hint: None,
        keywords: &[
            "qc",
            "cie",
            "cie1931",
            "gamut",
            "rec709",
            "p3",
            "rec2020",
            "lut",
            "lissajous",
            "phase",
            "true peak",
            "色度図",
            "位相相関",
            "#104",
        ],
    },
    PaletteCommandEntry {
        id: "hub.color.aces20_ocio_v2",
        hub: Some(StudioHubId::Color),
        title_ja: "🎨 OpenColorIO v2 (.ocio) ＆ ACES 2.0 Output Transform（JMh 色域圧縮 / DRT）",
        title_en: "🎨 OpenColorIO v2 (.ocio) & ACES 2.0 Output Transform (JMh Gamut Compress / DRT)",
        roadmap_tag: "#110",
        shortcut_hint: None,
        keywords: &[
            "ocio",
            "ocio v2",
            "aces2",
            "aces 2.0",
            "drt",
            "jmh",
            "gamut compress",
            "hdr",
            "色域圧縮",
            "#110",
        ],
    },
    PaletteCommandEntry {
        id: "hub.color.film_print_lab",
        hub: Some(StudioHubId::Color),
        title_ja: "🎞 プロ映画ラボ：16mm/35mm/65mm フィルムグレイン・ハレーション・ゲートウィーブ",
        title_en: "🎞 Film Print Lab: 16mm/35mm/65mm Emulsion Grain, Halation & Gate Weave",
        roadmap_tag: "#112",
        shortcut_hint: None,
        keywords: &[
            "film",
            "grain",
            "halation",
            "gate weave",
            "kodak",
            "5219",
            "imax",
            "16mm",
            "35mm",
            "65mm",
            "フィルム",
            "ハレーション",
            "#112",
        ],
    },
    PaletteCommandEntry {
        id: "hub.color.colorchecker_ccm_23wgsl",
        hub: Some(StudioHubId::Color),
        title_ja: "🎯 マルチカメラ自動カラーマッチ AI（ColorChecker 24・3×3 CCM・第 23 WGSL）",
        title_en: "🎯 Multi-Cam ColorChecker 24 Auto Color Match AI (3x3 CCM & .cube LUT, 23rd WGSL)",
        roadmap_tag: "#117",
        shortcut_hint: None,
        keywords: &[
            "colorchecker",
            "ccm",
            "color match",
            "multicam",
            "lut",
            "24 patch",
            "カラーチェッカー",
            "自動色合わせ",
            "#117",
        ],
    },
    // --- Hub 4: Audio ---
    PaletteCommandEntry {
        id: "hub.audio.speech_enhancer_v280",
        hub: Some(StudioHubId::Audio),
        title_ja: "🎙 対話・ナレーション自動ノイズ除去 ＆ デエッサー／デリバーブ",
        title_en: "🎙 Spectral Speech Enhancer (Denoise, De-Esser & De-Reverb)",
        roadmap_tag: "#131",
        shortcut_hint: None,
        keywords: &[
            "speech",
            "dialogue",
            "deesser",
            "dereverb",
            "denoise",
            "voice",
            "対話",
            "ナレーション",
            "デエッサー",
            "デリバーブ",
            "#131",
        ],
    },
    PaletteCommandEntry {
        id: "hub.audio.mastering_dynamics_v270",
        hub: Some(StudioHubId::Audio),
        title_ja: "🎚 プロ・マスタリング 3バンドコンプ ＆ True-Peak リミッタ (BS.1770-4)",
        title_en: "🎚 Pro Mastering 3-Band Compressor & True-Peak Limiter (BS.1770-4)",
        roadmap_tag: "#126",
        shortcut_hint: None,
        keywords: &[
            "mastering",
            "multiband",
            "compressor",
            "limiter",
            "true-peak",
            "lufs",
            "ebu r128",
            "マスタリング",
            "マルチバンド",
            "リミッタ",
            "#126",
        ],
    },
    PaletteCommandEntry {
        id: "hub.audio.control_surface_midi2_hui",
        hub: Some(StudioHubId::Audio),
        title_ja: "🎛 コントロールサーフェス 3.0（MIDI 2.0 UMP / Mackie HUI / EuCon モーターフェーダー）",
        title_en: "🎛 Control Surface 3.0 (MIDI 2.0 UMP / Mackie HUI / EuCon Motor Faders)",
        roadmap_tag: "#119",
        shortcut_hint: None,
        keywords: &[
            "midi 2.0",
            "ump",
            "mackie",
            "hui",
            "eucon",
            "fader",
            "motor",
            "surface",
            "フェーダー",
            "#119",
        ],
    },
    PaletteCommandEntry {
        id: "hub.audio.music_stem_mixer",
        hub: Some(StudioHubId::Audio),
        title_ja: "🎚 オフライン 4-Stem 音楽分離ミキサー（Vocals / Drums / Bass / Other リミックス）",
        title_en: "🎚 Offline 4-Stem Music Separation Mixer (Vocals / Drums / Bass / Other Remix)",
        roadmap_tag: "#111",
        shortcut_hint: None,
        keywords: &[
            "stem",
            "4-stem",
            "vocals",
            "drums",
            "bass",
            "karaoke",
            "remix",
            "hpss",
            "音楽分離",
            "ボーカル除去",
            "#111",
        ],
    },
    PaletteCommandEntry {
        id: "hub.audio.dmx_osc_midi_ltc_sync",
        hub: Some(StudioHubId::Audio),
        title_ja: "🎛 双方向 OSC / MIDI / DMX512 舞台照明 ＆ SMPTE LTC タイムコード同期",
        title_en: "🎛 Bidirectional OSC / MIDI / DMX512 Stage Lighting & SMPTE LTC Sync",
        roadmap_tag: "#103",
        shortcut_hint: None,
        keywords: &[
            "dmx",
            "dmx512",
            "artnet",
            "osc",
            "midi",
            "ltc",
            "mtc",
            "smpte",
            "lighting",
            "舞台照明",
            "タイムコード",
            "#103",
        ],
    },
    PaletteCommandEntry {
        id: "hub.audio.acoustic_ray_reverb_doppler",
        hub: Some(StudioHubId::Audio),
        title_ja: "🏛 物理音響レイトレーシング室内残響（3D 鏡像 IR ＆ 動的ドップラー）",
        title_en: "🏛 Physical Acoustic Ray-Tracing Room Reverb (3D Image-Source IR & Doppler)",
        roadmap_tag: "#99",
        shortcut_hint: None,
        keywords: &[
            "acoustic",
            "raytracing",
            "reverb",
            "ir",
            "doppler",
            "sabine",
            "rt60",
            "室内残響",
            "ドップラー",
            "#99",
        ],
    },
    PaletteCommandEntry {
        id: "hub.audio.procedural_foley_synth",
        hub: Some(StudioHubId::Audio),
        title_ja: "🔊 決定論プロシージャル Foley ＆ 映像同期効果音ジェネレータ（48kHz）",
        title_en: "🔊 Deterministic Procedural Foley & Event-Synced Sound Generator (48kHz)",
        roadmap_tag: "#95",
        shortcut_hint: None,
        keywords: &[
            "foley",
            "sfx",
            "sound design",
            "whoosh",
            "footstep",
            "impact",
            "riser",
            "procedural audio",
            "フォーリー",
            "効果音",
            "#95",
        ],
    },
    PaletteCommandEntry {
        id: "hub.audio.spatial_atmos_adm",
        hub: Some(StudioHubId::Audio),
        title_ja: "🌌 Dolby Atmos 互換 ADM BWF ＆ 3D オブジェクト空間音響ミキサー（7.1.4 / HRTF）",
        title_en: "🌌 Dolby Atmos Compatible ADM BWF & 3D Object Spatial Audio Mixer (7.1.4 / HRTF)",
        roadmap_tag: "#80",
        shortcut_hint: None,
        keywords: &[
            "atmos",
            "dolby",
            "adm",
            "bwf",
            "axml",
            "chna",
            "7.1.4",
            "spatial",
            "object",
            "hrtf",
            "binaural",
            "3d audio",
            "空間音響",
            "アトモス",
            "#80",
        ],
    },
    PaletteCommandEntry {
        id: "hub.audio.pro_daw_eq_vocoder",
        hub: Some(StudioHubId::Audio),
        title_ja: "🎛 プロ DAW（8 バンド視覚 FFT EQ・Phase Vocoder・サイドチェイン・STEM/AAF）",
        title_en: "🎛 Pro DAW Mixer (8-Band FFT EQ, Phase Vocoder Stretch/Pitch, Sidechain & STEM/AAF)",
        roadmap_tag: "#67",
        shortcut_hint: None,
        keywords: &[
            "daw",
            "eq",
            "parametric",
            "fft",
            "phase vocoder",
            "time stretch",
            "pitch shift",
            "formant",
            "sidechain",
            "stem",
            "aaf",
            "パラメトリック",
            "ボコーダー",
            "タイムストレッチ",
            "ピッチシフト",
            "サイドチェイン",
            "#67",
        ],
    },
    PaletteCommandEntry {
        id: "hub.audio.mixer_nr_stems",
        hub: Some(StudioHubId::Audio),
        title_ja: "🎚 トラックミキサー・マイク録音・STFT ノイズ除去・ディエッサー・ボーカル分離",
        title_en: "🎚 Track Mixer, Voiceover Mic, STFT NR, De-Esser & Stem Separation",
        roadmap_tag: "#19",
        shortcut_hint: None,
        keywords: &[
            "mixer",
            "mic",
            "record",
            "voiceover",
            "noise",
            "deesser",
            "vocal",
            "stem",
            "ミキサー",
            "録音",
            "ノイズ除去",
            "ボーカル分離",
            "#19",
        ],
    },
    PaletteCommandEntry {
        id: "hub.audio.spatial_master",
        hub: Some(StudioHubId::Audio),
        title_ja: "🎧 3D 空間オーディオ（バイノーラル）＆ マルチバンドコンプ ＆ True-Peak リミッター",
        title_en: "🎧 3D Binaural Spatial Audio, Multiband Comp & True-Peak Limiter",
        roadmap_tag: "#27",
        shortcut_hint: None,
        keywords: &[
            "spatial",
            "binaural",
            "3d audio",
            "multiband",
            "true peak",
            "lufs",
            "limiter",
            "空間オーディオ",
            "バイノーラル",
            "マスタリング",
            "#27",
        ],
    },
    PaletteCommandEntry {
        id: "hub.audio.bgm_composer",
        hub: Some(StudioHubId::Audio),
        title_ja: "🎼 オフライン自動プロシージャル BGM コンポーザー（6 ジャンル ＆ 小節マーカー）",
        title_en: "🎼 Offline Procedural BGM Composer (6 Genres & Bar Markers)",
        roadmap_tag: "#38",
        shortcut_hint: None,
        keywords: &[
            "bgm",
            "compose",
            "music",
            "lofi",
            "synthwave",
            "cinematic",
            "自動作曲",
            "音楽",
            "#38",
        ],
    },
    PaletteCommandEntry {
        id: "hub.audio.offline_dubbing",
        hub: Some(StudioHubId::Audio),
        title_ja: "🗣 オフライン多言語 AI 吹替 WAV 合成 ＆ 立ち絵リップシンク自動生成",
        title_en: "🗣 Offline Multi-Language AI Dubbing & Phoneme Lip-Sync",
        roadmap_tag: "#31",
        shortcut_hint: None,
        keywords: &[
            "dubbing",
            "tts",
            "voice",
            "lipsync",
            "phoneme",
            "吹替",
            "リップシンク",
            "口パク",
            "#31",
        ],
    },
    PaletteCommandEntry {
        id: "hub.audio.podcast_director",
        hub: Some(StudioHubId::Audio),
        title_ja: "🎙 マルチトラック・ポッドキャスト話者自動スイッチング ＆ -16 LUFS レベラー",
        title_en: "🎙 Multi-Track Podcast Speaker Diarization & -16 LUFS Auto-Leveler",
        roadmap_tag: "#43",
        shortcut_hint: None,
        keywords: &[
            "podcast",
            "diarization",
            "speaker",
            "leveler",
            "lufs",
            "ポッドキャスト",
            "対談",
            "話者",
            "#43",
        ],
    },
    PaletteCommandEntry {
        id: "hub.audio.restoration_adr",
        hub: Some(StudioHubId::Audio),
        title_ja: "🛠 オーディオ修復（ハム/デクリック/De-Reverb）・ADR カウント収録・5.1 / Ambisonics",
        title_en: "🛠 Audio Restoration (Hum/De-Click/De-Reverb), ADR Countdown & 5.1 / FOA Ambisonics",
        roadmap_tag: "#52",
        shortcut_hint: None,
        keywords: &[
            "hum",
            "declick",
            "dereverb",
            "restoration",
            "adr",
            "countdown",
            "5.1",
            "surround",
            "ambisonics",
            "ambix",
            "foa",
            "ハム除去",
            "デクリック",
            "残響除去",
            "アフレコ",
            "サラウンド",
            "#52",
        ],
    },
    // --- Hub 5: AI & Collab ---
    PaletteCommandEntry {
        id: "hub.ai.auto_lipsync_v270",
        hub: Some(StudioHubId::AiCollab),
        title_ja: "👄 自動リップシンク音素タイムライン ＆ Viseme キーフレーム焼き込み (JA/EN)",
        title_en: "👄 Auto Lip-Sync Phoneme Timeline & Viseme Keyframe Baker (JA/EN)",
        roadmap_tag: "#127",
        shortcut_hint: None,
        keywords: &[
            "lipsync",
            "lip sync",
            "viseme",
            "phoneme",
            "mouth",
            "avatar",
            "リップシンク",
            "音素",
            "口パク",
            "#127",
        ],
    },
    PaletteCommandEntry {
        id: "hub.ai.series_bible_producer",
        hub: Some(StudioHubId::AiCollab),
        title_ja: "📘 マルチエピソード番組バイブル ＆ キャラ/アセット一貫性自動検証 AI プロデューサー",
        title_en: "📘 Multi-Episode Series Bible & Character/Asset Consistency AI Producer",
        roadmap_tag: "#106",
        shortcut_hint: None,
        keywords: &[
            "bible",
            "series",
            "episode",
            "consistency",
            "producer",
            "lufs",
            "character",
            "番組バイブル",
            "一貫性",
            "#106",
        ],
    },
    PaletteCommandEntry {
        id: "hub.ai.vepatch_branch_merge",
        hub: Some(StudioHubId::AiCollab),
        title_ja: "🔀 決定論バイナリ差分パッチ（.vepatch）＆ 3-Way タイムライン競合ビジュアル解決",
        title_en: "🔀 Deterministic Binary Delta Patch (.vepatch) & 3-Way Timeline Conflict Merge",
        roadmap_tag: "#107",
        shortcut_hint: None,
        keywords: &[
            "vepatch",
            "patch",
            "delta",
            "binary",
            "branch",
            "merge",
            "conflict",
            "3-way",
            "差分パッチ",
            "競合解決",
            "#107",
        ],
    },
    PaletteCommandEntry {
        id: "hub.ai.local_vision",
        hub: Some(StudioHubId::AiCollab),
        title_ja: "🧠 ローカル AI ビジョン（人物切り抜き・9:16 自動リフレーム・超解像・光学フロー）",
        title_en: "🧠 Local AI Vision (Segmentation, 9:16 Auto-Reframe, Super-Res & Optical Flow)",
        roadmap_tag: "#22",
        shortcut_hint: None,
        keywords: &[
            "ai",
            "vision",
            "segment",
            "rotoscope",
            "reframe",
            "super resolution",
            "optical flow",
            "切り抜き",
            "自動リフレーム",
            "超解像",
            "#22",
        ],
    },
    PaletteCommandEntry {
        id: "hub.ai.director_recipe",
        hub: Some(StudioHubId::AiCollab),
        title_ja: "🤖 マルチエージェント AI 編集ディレクター ＆ YAML/JSON 編集レシピ",
        title_en: "🤖 Multi-Agent AI Editing Director & YAML/JSON Recipes",
        roadmap_tag: "#23",
        shortcut_hint: None,
        keywords: &[
            "director",
            "agent",
            "recipe",
            "yaml",
            "approval",
            "macro",
            "ディレクター",
            "レシピ",
            "#23",
        ],
    },
    PaletteCommandEntry {
        id: "hub.ai.collab_diff_review",
        hub: Some(StudioHubId::AiCollab),
        title_ja: "🤝 Git-Friendly タイムライン視覚 Diff・3-Way マージ ＆ Frame.io/YouTube レビュー",
        title_en: "🤝 Visual Timeline Diff, 3-Way Merge & Timecoded Review Comments",
        roadmap_tag: "#24",
        shortcut_hint: None,
        keywords: &[
            "diff",
            "merge",
            "git",
            "branch",
            "review",
            "frameio",
            "youtube",
            "comment",
            "差分",
            "マージ",
            "レビュー",
            "#24",
        ],
    },
    PaletteCommandEntry {
        id: "hub.ai.crdt_lan",
        hub: Some(StudioHubId::AiCollab),
        title_ja: "🌐 リアルタイム P2P / LAN TCP ＆ Lamport CRDT 同時共同編集",
        title_en: "🌐 Realtime P2P / LAN TCP & Op-Based CRDT Co-Editing",
        roadmap_tag: "#32",
        shortcut_hint: None,
        keywords: &[
            "crdt",
            "p2p",
            "lan",
            "collab",
            "peer",
            "cursor",
            "共同編集",
            "同時編集",
            "#32",
        ],
    },
    PaletteCommandEntry {
        id: "hub.ai.mcp_inspector",
        hub: Some(StudioHubId::AiCollab),
        title_ja: "🔌 内蔵 MCP ドメイン別ツールカタログ ＆ クライアント接続インスペクタ",
        title_en: "🔌 Embedded MCP Modular Domain Catalog & Connection Inspector",
        roadmap_tag: "#46",
        shortcut_hint: None,
        keywords: &[
            "mcp",
            "claude",
            "cursor",
            "codex",
            "tools",
            "domain",
            "catalog",
            "カタログ",
            "#46",
        ],
    },
    PaletteCommandEntry {
        id: "hub.ai.hardware_ctrl",
        hub: Some(StudioHubId::AiCollab),
        title_ja: "🎛 OSC / MIDI-over-UDP / Stream Deck WebSocket ハードウェアコントローラー連携",
        title_en: "🎛 OSC / MIDI-over-UDP / Stream Deck WebSocket Hardware Controller Bridge",
        roadmap_tag: "#55",
        shortcut_hint: None,
        keywords: &[
            "osc",
            "midi",
            "stream deck",
            "websocket",
            "hardware",
            "fader",
            "controller",
            "surface",
            "ハードウェア",
            "フェーダー",
            "#55",
        ],
    },
    PaletteCommandEntry {
        id: "hub.ai.cinema_producer",
        hub: Some(StudioHubId::AiCollab),
        title_ja: "🎬 自律 AI シネマプロデューサー（台本→絵コンテ・視聴維持率予測・A/B 自動編集）",
        title_en: "🎬 Autonomous AI Cinema Producer (Script→Storyboard, Retention Predictor & A/B Edit)",
        roadmap_tag: "#60",
        shortcut_hint: None,
        keywords: &[
            "cinema",
            "producer",
            "storyboard",
            "animatic",
            "retention",
            "ab edit",
            "autonomous",
            "100 mcp",
            "絵コンテ",
            "視聴維持率",
            "自動編集",
            "#60",
        ],
    },
    PaletteCommandEntry {
        id: "hub.ai.brand_design_system",
        hub: Some(StudioHubId::AiCollab),
        title_ja: "🏷 マルチプロジェクト・シリーズ管理 ＆ ブランドデザインシステム（共有トークン一括同期）",
        title_en: "🏷 Multi-Project Series Manager & Brand Design System (Shared Tokens)",
        roadmap_tag: "#73",
        shortcut_hint: None,
        keywords: &[
            "brand",
            "design system",
            "token",
            "series",
            "multi project",
            "palette",
            "sync",
            "ブランド",
            "トークン",
            "シリーズ",
            "一括切替",
            "#73",
        ],
    },
    PaletteCommandEntry {
        id: "hub.ai.swarm_style_verifier",
        hub: Some(StudioHubId::AiCollab),
        title_ja: "🧠 スウォーム AI 編集スタイル学習 ＆ タイムライン DSL / SSIM 視覚差分検証ループ",
        title_en: "🧠 Swarm AI Style Learning, Timeline Query DSL & SSIM Visual Diff Loop",
        roadmap_tag: "#74",
        shortcut_hint: None,
        keywords: &[
            "swarm",
            "style",
            "profile",
            "learn",
            "dsl",
            "query",
            "ssim",
            "psnr",
            "visual diff",
            "120 mcp",
            "スタイル学習",
            "視覚検証",
            "#74",
        ],
    },
    PaletteCommandEntry {
        id: "hub.ai.p2p_e2ee_mesh_voice",
        hub: Some(StudioHubId::AiCollab),
        title_ja: "🔐 P2P E2EE アセット差分同期 ＆ ライブカーソル音声通話（クラウドレス）",
        title_en: "🔐 P2P E2EE Asset Chunk Sync, Live Peer Cursors & LAN Voice Call",
        roadmap_tag: "#87",
        shortcut_hint: None,
        keywords: &[
            "p2p",
            "e2ee",
            "mesh",
            "chacha20",
            "hmac",
            "asset sync",
            "voice call",
            "cursor",
            "cloud-free",
            "暗号化",
            "音声通話",
            "共同編集",
            "#87",
        ],
    },
    PaletteCommandEntry {
        id: "hub.ai.autonomous_multicam_director",
        hub: Some(StudioHubId::AiCollab),
        title_ja: "🎬 自律マルチカム監督 AI ＆ 感情曲線ペーシング最適化",
        title_en: "🎬 Autonomous Multicam Director AI & Emotional Pacing Curve Optimizer",
        roadmap_tag: "#89",
        shortcut_hint: None,
        keywords: &[
            "director",
            "autonomous",
            "multicam",
            "emotion",
            "pacing",
            "arousal",
            "valence",
            "b-roll",
            "cue sheet",
            "自律監督",
            "感情曲線",
            "#89",
        ],
    },
    // --- Hub 6: Deliver ---
    PaletteCommandEntry {
        id: "hub.deliver.smpte_dcp_imf_master",
        hub: Some(StudioHubId::Deliver),
        title_ja: "🎞 SMPTE DCP ＆ IMF 劇場・配信マスタリングパッケージャー（XYZ D65 12-bit）",
        title_en: "🎞 SMPTE DCP & IMF Cinema/Streaming Mastering Packager (XYZ D65 12-bit)",
        roadmap_tag: "#91",
        shortcut_hint: None,
        keywords: &[
            "dcp",
            "imf",
            "smpte",
            "xyz",
            "d65",
            "12bit",
            "cpl",
            "pkl",
            "assetmap",
            "cinema",
            "mastering",
            "劇場マスタリング",
            "#91",
        ],
    },
    PaletteCommandEntry {
        id: "hub.deliver.pq_parity_long_term_archive",
        hub: Some(StudioHubId::Deliver),
        title_ja: "🛡 耐量子署名（WOTS+）＆ 自己修復パリティ（GF(2^8) RS）50 年長期アーカイブ",
        title_en: "🛡 Post-Quantum Hash Signature (WOTS+) & Self-Healing RS Parity 50-Year Archive",
        roadmap_tag: "#92",
        shortcut_hint: None,
        keywords: &[
            "post-quantum",
            "pq",
            "wots",
            "hash signature",
            "reed-solomon",
            "parity",
            "self-healing",
            "archive",
            "50-year",
            "耐量子",
            "自己修復",
            "長期保存",
            "#92",
        ],
    },
    PaletteCommandEntry {
        id: "hub.deliver.zk_c2pa_provenance",
        hub: Some(StudioHubId::Deliver),
        title_ja: "🔐 ゼロ知識 C2PA 風来歴証明（マークル木コミットメント＆選択的開示検証）",
        title_en: "🔐 Zero-Knowledge C2PA Provenance (Merkle Commitment & Selective Disclosure)",
        roadmap_tag: "#96",
        shortcut_hint: None,
        keywords: &[
            "c2pa",
            "zk",
            "zero knowledge",
            "provenance",
            "merkle",
            "disclosure",
            "integrity",
            "来歴証明",
            "ゼロ知識",
            "マークル",
            "#96",
        ],
    },
    PaletteCommandEntry {
        id: "hub.deliver.multiscene_qa_autopilot",
        hub: Some(StudioHubId::Deliver),
        title_ja: "🩺 マルチシーン一括 QA オートパイロット（PSE 光過敏/黒味/音割れ/リップシンク自動修正）",
        title_en: "🩺 Multi-Scene QA Autopilot (PSE Flash, Black Gap, True Peak & Lip-Sync Fix)",
        roadmap_tag: "#100",
        shortcut_hint: None,
        keywords: &[
            "qa",
            "autopilot",
            "pse",
            "bt1702",
            "flash",
            "true peak",
            "lipsync",
            "black frame",
            "品質監査",
            "光過敏",
            "#100",
        ],
    },
    PaletteCommandEntry {
        id: "hub.deliver.lan_gpu_render_fabric",
        hub: Some(StudioHubId::Deliver),
        title_ja: "🌐 分散型 LAN マルチマシン GPU レンダーファブリック（タイル分割・耐障害再割当・SHA-256）",
        title_en: "🌐 Distributed LAN Multi-Machine GPU Render Fabric (Tile Split, Failover & SHA-256)",
        roadmap_tag: "#101",
        shortcut_hint: None,
        keywords: &[
            "lan",
            "fabric",
            "cluster",
            "gpu",
            "tile",
            "failover",
            "sha256",
            "分散レンダー",
            "タイル分割",
            "#101",
        ],
    },
    PaletteCommandEntry {
        id: "hub.deliver.studio_os_diagnostic_console",
        hub: Some(StudioHubId::Deliver),
        title_ja: "🏥 Studio OS 統合診断コンソール（全 20 WGSL・全 152 MCP・108/108 完全統合スイート）",
        title_en: "🏥 Studio OS Integrated Health Console (20 WGSL, 152 MCP Tools & 108/108 Suite)",
        roadmap_tag: "#108",
        shortcut_hint: None,
        keywords: &[
            "studio os",
            "diagnostic",
            "health",
            "console",
            "wgsl",
            "mcp",
            "152",
            "108",
            "統合診断",
            "ヘルス",
            "#108",
        ],
    },
    PaletteCommandEntry {
        id: "hub.deliver.multiview_wall_22wgsl",
        hub: Some(StudioHubId::Deliver),
        title_ja: "📺 リアルタイムマルチビュー監視ウォール（4/9/16 分割・タリー・VU・UMD・第 22 WGSL）",
        title_en: "📺 Realtime Multi-View Monitoring Wall (4/9/16 Grid, Tally, VU & UMD, 22nd WGSL)",
        roadmap_tag: "#114",
        shortcut_hint: None,
        keywords: &[
            "multiview",
            "wall",
            "quad",
            "tally",
            "vu",
            "umd",
            "pgm",
            "pvw",
            "マルチビュー",
            "タリー",
            "#114",
        ],
    },
    PaletteCommandEntry {
        id: "hub.deliver.broadcast_ebuttd_imsc",
        hub: Some(StudioHubId::Deliver),
        title_ja: "💬 放送規格サブタイトル EBU-TT-D / TTML / IMSC1.1 入出力（ルビ・縦書き準拠）",
        title_en: "💬 Broadcast Subtitles EBU-TT-D / TTML / IMSC 1.1 I/O (Ruby & Vertical Text)",
        roadmap_tag: "#116",
        shortcut_hint: None,
        keywords: &[
            "ebu-tt-d",
            "ttml",
            "imsc",
            "imsc1.1",
            "subtitle",
            "caption",
            "ruby",
            "vertical",
            "放送字幕",
            "縦書き",
            "#116",
        ],
    },
    PaletteCommandEntry {
        id: "hub.deliver.live_playout_scte35_24wgsl",
        hub: Some(StudioHubId::Deliver),
        title_ja: "📡 24/7 無停止オートメーション・プレイアウト（SCTE-35 ＆ 第 24 WGSL）",
        title_en: "📡 24/7 Zero-Downtime Automation Play-Out (SCTE-35 & 24th WGSL)",
        roadmap_tag: "#121",
        shortcut_hint: None,
        keywords: &[
            "playout",
            "scte35",
            "24/7",
            "failover",
            "slate",
            "wgsl",
            "プレイアウト",
            "広告挿入",
            "#121",
        ],
    },
    PaletteCommandEntry {
        id: "hub.deliver.lto_ltfs_cold_vault",
        hub: Some(StudioHubId::Deliver),
        title_ja: "📼 LTO / LTFS コールドアーカイブ Vault 2.0（USTAR TAR・Index XML・パリティ）",
        title_en: "📼 LTO / LTFS Cold Storage Vault 2.0 (USTAR TAR, Index XML & Parity)",
        roadmap_tag: "#122",
        shortcut_hint: None,
        keywords: &[
            "lto",
            "ltfs",
            "tape",
            "tar",
            "ustar",
            "cold",
            "vault",
            "archive",
            "テープ",
            "#122",
        ],
    },
    PaletteCommandEntry {
        id: "hub.deliver.studio_os_v26_certified",
        hub: Some(StudioHubId::Deliver),
        title_ja: "🏆 Studio OS v26.0 Ultra 完全認定スイート（124/124・168 MCP・24 WGSL）",
        title_en: "🏆 Studio OS v26.0 Ultra Certification Suite (124/124, 168 MCP & 24 WGSL)",
        roadmap_tag: "#124",
        shortcut_hint: None,
        keywords: &[
            "certified",
            "ultra",
            "v26",
            "124/124",
            "168",
            "24",
            "完全認定",
            "証明書",
            "#124",
        ],
    },
    PaletteCommandEntry {
        id: "hub.deliver.interactive_chapters_v270",
        hub: Some(StudioHubId::Deliver),
        title_ja: "📑 インタラクティブ動画チャプター一括オーサリング (YouTube/WebVTT/FFMETA/Podcast)",
        title_en: "📑 Interactive Video Chapters Authoring (YouTube/WebVTT/FFMETA/Podcast v1.2)",
        roadmap_tag: "#128",
        shortcut_hint: None,
        keywords: &[
            "chapter",
            "chapters",
            "webvtt",
            "ffmetadata",
            "podcast",
            "youtube",
            "チャプター",
            "目次",
            "#128",
        ],
    },
    PaletteCommandEntry {
        id: "hub.deliver.supplemental_imf_v280",
        hub: Some(StudioHubId::Deliver),
        title_ja: "📦 IMF/CPL 差分パッケージング（Supplemental IMP / ST 2067-2）",
        title_en: "📦 Supplemental IMP Delta Packaging (SMPTE ST 2067-2 CPL/ASSETMAP/PKL)",
        roadmap_tag: "#132",
        shortcut_hint: None,
        keywords: &[
            "imf",
            "imp",
            "supplemental",
            "cpl",
            "pkl",
            "assetmap",
            "smpte",
            "差分納品",
            "パッケージング",
            "#132",
        ],
    },
    PaletteCommandEntry {
        id: "hub.deliver.multi_region_packager",
        hub: Some(StudioHubId::Deliver),
        title_ja: "🌍 マルチリージョン自動ローカライズ・パッケージャ（吹替尺合わせ＋字幕＋タイトル一括）",
        title_en: "🌍 Multi-Region Auto Localization Packager (Dub Stretch, Subtitles & Titles)",
        roadmap_tag: "#120",
        shortcut_hint: None,
        keywords: &[
            "localize",
            "localization",
            "region",
            "dub",
            "packager",
            "multilingual",
            "ローカライズ",
            "多言語納品",
            "#120",
        ],
    },
    PaletteCommandEntry {
        id: "hub.deliver.broadcast_lan_bus",
        hub: Some(StudioHubId::Deliver),
        title_ja: "📡 NDI / SMPTE ST 2110 互換 LAN 低遅延ビデオ＆オーディオバス（PTP 同期）",
        title_en: "📡 NDI / SMPTE ST 2110 Compatible LAN Broadcast Video/Audio Bus (PTP)",
        roadmap_tag: "#85",
        shortcut_hint: None,
        keywords: &[
            "ndi",
            "st2110",
            "smpte",
            "ptp",
            "sdp",
            "broadcast",
            "lan bus",
            "udp",
            "uyvy",
            "tally",
            "放送バス",
            "低遅延",
            "#85",
        ],
    },
    PaletteCommandEntry {
        id: "hub.deliver.live_multilingual_captions",
        hub: Some(StudioHubId::Deliver),
        title_ja: "🌐 ライブ字幕リアルタイム翻訳 ＆ 多言語同時焼込配信（WebVTT）",
        title_en: "🌐 Live Multilingual Caption Translation & Simultaneous Burn-in Streaming",
        roadmap_tag: "#86",
        shortcut_hint: None,
        keywords: &[
            "live caption",
            "translate",
            "multilingual",
            "burn-in",
            "webvtt",
            "glossary",
            "subtitle",
            "ライブ字幕",
            "リアルタイム翻訳",
            "多言語配信",
            "#86",
        ],
    },
    PaletteCommandEntry {
        id: "hub.deliver.wasm_ecosystem_v2",
        hub: Some(StudioHubId::Deliver),
        title_ja: "🧩 プラグインエコシステム v2（WASM 音声 DSP/トランジション/宣言的 UI ＆ SemVer パッケージ管理）",
        title_en: "🧩 WASM Plugin Ecosystem v2 (Audio DSP / Transition / Declarative UI & SemVer Packages)",
        roadmap_tag: "#75",
        shortcut_hint: None,
        keywords: &[
            "wasm",
            "plugin",
            "ecosystem",
            "v2",
            "audio dsp",
            "transition",
            "declarative ui",
            "semver",
            "sha256",
            "package",
            "プラグイン",
            "エコシステム",
            "#75",
        ],
    },
    PaletteCommandEntry {
        id: "hub.deliver.gpu_surface_present",
        hub: Some(StudioHubId::Deliver),
        title_ja: "⚡ リアルタイム GPU プレビュー直結 ＆ スワップチェーン最適化（全 26 WGSL）",
        title_en: "⚡ Realtime Direct GPU Surface Present & Swapchain Optimization (26 WGSL)",
        roadmap_tag: "#77",
        shortcut_hint: None,
        keywords: &[
            "gpu",
            "surface",
            "swapchain",
            "direct",
            "zero copy",
            "dma",
            "mailbox",
            "pacing",
            "hdr",
            "13 wgsl",
            "直結",
            "スワップチェーン",
            "#77",
        ],
    },
    PaletteCommandEntry {
        id: "hub.deliver.enterprise_wcag_aaa",
        hub: Some(StudioHubId::Deliver),
        title_ja: "🏛 エンタープライズ品質保証（全バージョン互換・SSIM/LUFS 回帰監査 ＆ WCAG AAA / 色覚プレビュー）",
        title_en: "🏛 Enterprise Quality Gate (All-Version Migration, SSIM/LUFS Regression & WCAG AAA / CVD)",
        roadmap_tag: "#76",
        shortcut_hint: None,
        keywords: &[
            "enterprise",
            "migration",
            "regression",
            "ssim",
            "lufs",
            "wcag",
            "aaa",
            "accessibility",
            "cvd",
            "protanopia",
            "deuteranopia",
            "tritanopia",
            "アクセシビリティ",
            "色覚多様性",
            "互換",
            "#76",
        ],
    },
    PaletteCommandEntry {
        id: "hub.deliver.memory_fastbin",
        hub: Some(StudioHubId::Deliver),
        title_ja: "🗜 大規模プロジェクト軽量化・FastBin SHA-256 ＆ メモリ監査",
        title_en: "🗜 Project Lightweighting, FastBin SHA-256 Snapshot & Memory Audit",
        roadmap_tag: "#63",
        shortcut_hint: None,
        keywords: &[
            "fastbin",
            "memory",
            "audit",
            "compact",
            "lightweight",
            "undo",
            "arc",
            "sha256",
            "cache",
            "軽量化",
            "メモリ監査",
            "スナップショット",
            "#63",
        ],
    },
    PaletteCommandEntry {
        id: "hub.deliver.profiler_hud",
        hub: Some(StudioHubId::Deliver),
        title_ja: "📊 リアルタイム・プロファイラ HUD ＆ 自動ボトルネック診断",
        title_en: "📊 Realtime Performance Profiler HUD & Auto Bottleneck Diagnosis",
        roadmap_tag: "#64",
        shortcut_hint: None,
        keywords: &[
            "profiler",
            "hud",
            "flame",
            "bottleneck",
            "fps",
            "p95",
            "p99",
            "optimize",
            "プロファイラ",
            "ボトルネック",
            "自動最適化",
            "#64",
        ],
    },
    PaletteCommandEntry {
        id: "hub.deliver.render_farm",
        hub: Some(StudioHubId::Deliver),
        title_ja: "🖥 LAN 分散レンダーファーム（HMAC-SHA256 分割レンダリング＆自動結合）",
        title_en: "🖥 LAN Distributed Render Farm (HMAC-SHA256 Chunk Partition & Auto-Concat)",
        roadmap_tag: "#60",
        shortcut_hint: None,
        keywords: &[
            "farm",
            "distributed",
            "lan",
            "cluster",
            "worker",
            "hmac",
            "chunk",
            "render",
            "分散レンダー",
            "レンダーファーム",
            "#60",
        ],
    },
    PaletteCommandEntry {
        id: "hub.deliver.live_switcher",
        hub: Some(StudioHubId::Deliver),
        title_ja: "📡 ライブスイッチャー ＆ NLE 同時収録（RTMP/SRT/スティンガー/.veproj 同時生成）",
        title_en: "📡 Live Switcher & Simultaneous NLE Record (RTMP/SRT/Stinger/.veproj)",
        roadmap_tag: "#53",
        shortcut_hint: None,
        keywords: &[
            "live",
            "switcher",
            "broadcast",
            "rtmp",
            "srt",
            "stinger",
            "pgm",
            "pvw",
            "tally",
            "ライブ配信",
            "スイッチャー",
            "スティンガー",
            "#53",
        ],
    },
    PaletteCommandEntry {
        id: "hub.deliver.multi_packager",
        hub: Some(StudioHubId::Deliver),
        title_ja: "📦 マルチプラットフォーム自動リフォーマット ＆ 1 クリック納品バンドルパッケージャー",
        title_en: "📦 Multi-Platform Auto-Reformat & 1-Click Delivery Bundle Packager",
        roadmap_tag: "#44",
        shortcut_hint: None,
        keywords: &[
            "deliver",
            "bundle",
            "package",
            "shorts",
            "9:16",
            "1:1",
            "manifest",
            "マルチ納品",
            "パッケージ",
            "#44",
        ],
    },
    PaletteCommandEntry {
        id: "hub.deliver.broadcast_qc_html",
        hub: Some(StudioHubId::Deliver),
        title_ja: "📡 放送コンプライアンス QC 監査・高 CTR サムネイル抽出・HTML5 レビュー書き出し",
        title_en: "📡 Broadcast QC Audit (BS.1770/BT.1702), Hero Thumbnail & HTML5 Review",
        roadmap_tag: "#36",
        shortcut_hint: None,
        keywords: &[
            "qc",
            "broadcast",
            "ebu",
            "flash",
            "thumbnail",
            "ctr",
            "html5",
            "放送qc",
            "サムネイル",
            "#36",
        ],
    },
    PaletteCommandEntry {
        id: "hub.deliver.edl_fcpxml",
        hub: Some(StudioHubId::Deliver),
        title_ja: "📄 CMX 3600 EDL / Final Cut Pro XML v1.10 (FCPXML) タイムライン交換書き出し",
        title_en: "📄 CMX 3600 EDL & Final Cut Pro XML v1.10 (FCPXML) Interchange Export",
        roadmap_tag: "#40",
        shortcut_hint: None,
        keywords: &[
            "edl", "cmx3600", "fcpxml", "xml", "davinci", "premiere", "fcp", "互換", "#40",
        ],
    },
    PaletteCommandEntry {
        id: "hub.deliver.validate_zip",
        hub: Some(StudioHubId::Deliver),
        title_ja: "✅ 納品前検証チェックリスト ＆ Pure-Rust ZIP アーカイブパッケージ化",
        title_en: "✅ Pre-Delivery Validation Checklist & Pure-Rust ZIP Archive",
        roadmap_tag: "#19",
        shortcut_hint: None,
        keywords: &[
            "validate",
            "check",
            "zip",
            "archive",
            "collect",
            "検証",
            "アーカイブ",
            "#19",
        ],
    },
    PaletteCommandEntry {
        id: "hub.deliver.render_queue",
        hub: Some(StudioHubId::Deliver),
        title_ja: "📋 バッチ連続書き出しレンダーキューを開く",
        title_en: "📋 Open Batch Render Queue",
        roadmap_tag: "#7",
        shortcut_hint: None,
        keywords: &[
            "render",
            "queue",
            "batch",
            "export",
            "mp4",
            "hevc",
            "hdr10",
            "レンダーキュー",
            "バッチ書き出し",
            "#7",
        ],
    },
    // --- Quick Timeline / Preview / System Actions ---
    PaletteCommandEntry {
        id: "action.jump_cut_bar",
        hub: None,
        title_ja: "✂ タイムライン: 無音区間自動カット（ジェットカット）バー切替",
        title_en: "✂ Timeline: Toggle Auto Silence Jump-Cut Bar",
        roadmap_tag: "v0.4",
        shortcut_hint: None,
        keywords: &["silence", "jump", "jet", "cut", "無音", "ジェットカット"],
    },
    PaletteCommandEntry {
        id: "action.beat_detect_bar",
        hub: None,
        title_ja: "🥁 タイムライン: BGM ビート自動検出 ＆ ビートスナップバー切替",
        title_en: "🥁 Timeline: Toggle BGM Beat Detection & Beat-Snap Bar",
        roadmap_tag: "#12",
        shortcut_hint: None,
        keywords: &["beat", "bpm", "snap", "music", "ビート", "音ハメ", "#12"],
    },
    PaletteCommandEntry {
        id: "action.search_replace_bar",
        hub: None,
        title_ja: "🔍 タイムライン: 字幕・テキスト検索＆一括置換バー切替",
        title_en: "🔍 Timeline: Toggle Subtitle Search & Replace Bar",
        roadmap_tag: "v0.3",
        shortcut_hint: Some("Ctrl+F"),
        keywords: &["search", "replace", "find", "text", "検索", "置換"],
    },
    PaletteCommandEntry {
        id: "action.toggle_scopes",
        hub: None,
        title_ja: "📊 プレビュー: リアルタイムビデオスコープ表示切替",
        title_en: "📊 Preview: Toggle Realtime Video Scopes",
        roadmap_tag: "#13",
        shortcut_hint: Some("Ctrl+Shift+S"),
        keywords: &["scope", "waveform", "parade", "vectorscope", "スコープ"],
    },
    PaletteCommandEntry {
        id: "action.toggle_ab_split",
        hub: None,
        title_ja: "🌓 プレビュー: A/B スプリット比較ワイプ ON/OFF トグル",
        title_en: "🌓 Preview: Toggle A/B Split Wipe Comparison",
        roadmap_tag: "#48",
        shortcut_hint: Some("Alt+W"),
        keywords: &["ab", "split", "wipe", "compare", "比較", "ワイプ", "#48"],
    },
    PaletteCommandEntry {
        id: "action.toggle_proxies",
        hub: None,
        title_ja: "⚡ プレビュー: 軽量プロキシ再生 ON/OFF 切替",
        title_en: "⚡ Preview: Toggle Lightweight Proxy Playback",
        roadmap_tag: "#18",
        shortcut_hint: None,
        keywords: &["proxy", "lightweight", "プロキシ", "軽量"],
    },
    PaletteCommandEntry {
        id: "action.clear_ram_cache",
        hub: None,
        title_ja: "🧹 キャッシュ: RAM 先読みプレビュー＆メディアキャッシュをクリア",
        title_en: "🧹 Cache: Clear RAM Preview & Media Frame Caches",
        roadmap_tag: "#2",
        shortcut_hint: None,
        keywords: &["ram", "cache", "clear", "purge", "キャッシュ", "クリア"],
    },
    PaletteCommandEntry {
        id: "action.scene_settings",
        hub: None,
        title_ja: "⚙ シーン設定: 解像度・FPS・縦動画 (9:16) プリセットを開く",
        title_en: "⚙ Scene Settings: Resolution, FPS & 9:16 Vertical Presets",
        roadmap_tag: "#3",
        shortcut_hint: None,
        keywords: &[
            "scene",
            "settings",
            "resolution",
            "fps",
            "1080p",
            "4k",
            "9:16",
            "シーン設定",
            "解像度",
        ],
    },
    PaletteCommandEntry {
        id: "action.user_settings",
        hub: None,
        title_ja: "🛠 環境設定: キーバインド・テーマ・多言語・HWデコード・公式拡張レジストリ",
        title_en: "🛠 Preferences: Keymap, Theme, Language, HW Decode & Extension Registry",
        roadmap_tag: "#20",
        shortcut_hint: Some("Ctrl+,"),
        keywords: &[
            "settings",
            "preferences",
            "keymap",
            "shortcut",
            "theme",
            "language",
            "registry",
            "wasm",
            "設定",
            "キーバインド",
            "テーマ",
            "#20",
        ],
    },
    PaletteCommandEntry {
        id: "action.undo",
        hub: None,
        title_ja: "↩ 元に戻す (Undo)",
        title_en: "↩ Undo Last Edit",
        roadmap_tag: "Core",
        shortcut_hint: Some("Ctrl+Z"),
        keywords: &["undo", "revert", "元に戻す"],
    },
    PaletteCommandEntry {
        id: "action.redo",
        hub: None,
        title_ja: "↪ やり直し (Redo)",
        title_en: "↪ Redo Edit",
        roadmap_tag: "Core",
        shortcut_hint: Some("Ctrl+Y"),
        keywords: &["redo", "やり直し"],
    },
    PaletteCommandEntry {
        id: "action.save_project",
        hub: None,
        title_ja: "💾 プロジェクトを保存 (project.veproj.json)",
        title_en: "💾 Save Project Snapshot",
        roadmap_tag: "Core",
        shortcut_hint: Some("Ctrl+S"),
        keywords: &["save", "project", "保存"],
    },
];

pub fn studio_palette_catalog() -> &'static [PaletteCommandEntry] {
    STUDIO_PALETTE_CATALOG
}

pub fn commands_for_hub(hub: StudioHubId) -> Vec<&'static PaletteCommandEntry> {
    STUDIO_PALETTE_CATALOG
        .iter()
        .filter(|e| e.hub == Some(hub))
        .collect()
}

/// ファジー検索結果の 1 ヒット項目
#[derive(Debug, Clone)]
pub struct PaletteSearchHit {
    pub entry: &'static PaletteCommandEntry,
    pub score: i32,
}

/// 決定論的ファジー文字列スコアラー（部分文字列一致・単語先頭一致・順序付き部分列一致）
fn fuzzy_token_score(haystack_lower: &str, needle_lower: &str) -> Option<i32> {
    if needle_lower.is_empty() {
        return Some(0);
    }
    if haystack_lower == needle_lower {
        return Some(240);
    }
    if haystack_lower.starts_with(needle_lower) {
        return Some(180);
    }
    if let Some(pos) = haystack_lower.find(needle_lower) {
        let boundary_bonus = if pos == 0 {
            40
        } else {
            let prev = haystack_lower
                .as_bytes()
                .get(pos.saturating_sub(1))
                .copied();
            if matches!(
                prev,
                Some(b' ' | b'_' | b'.' | b'/' | b'-' | b':' | b'(' | b'#')
            ) {
                32
            } else {
                0
            }
        };
        return Some(120 + boundary_bonus - (pos.min(40) as i32));
    }

    // 文字単位の順序部分列（Subsequence）マッチ + 連続一致ボーナス
    let needle_chars: Vec<char> = needle_lower.chars().collect();
    let mut n_idx = 0usize;
    let mut score = 20i32;
    let mut streak = 0i32;
    for (h_pos, ch) in haystack_lower.chars().enumerate() {
        if n_idx < needle_chars.len() && ch == needle_chars[n_idx] {
            n_idx += 1;
            streak += 1;
            score += 8 + streak * 4;
            if h_pos == 0 {
                score += 12;
            }
        } else {
            streak = 0;
        }
    }
    if n_idx == needle_chars.len() {
        Some(score)
    } else {
        None
    }
}

/// `Ctrl+K` コマンドパレット用の決定論ファジー検索（空白区切り AND トークン・日英・`#番号`・MRU 履歴ブースト対応）
pub fn fuzzy_search_commands(
    query: &str,
    recent_ids: &[String],
    limit: usize,
) -> Vec<PaletteSearchHit> {
    let max_out = limit.max(1);
    let tokens: Vec<String> = query
        .split_whitespace()
        .map(|t| t.to_lowercase())
        .filter(|t| !t.is_empty())
        .collect();

    let mut hits: Vec<PaletteSearchHit> = Vec::new();
    for (ordinal, entry) in STUDIO_PALETTE_CATALOG.iter().enumerate() {
        let mru_bonus = recent_ids
            .iter()
            .position(|id| id == entry.id)
            .map(|rank| (80_i32 - (rank as i32) * 12).max(12))
            .unwrap_or(0);

        if tokens.is_empty() {
            hits.push(PaletteSearchHit {
                entry,
                score: 1000 + mru_bonus * 10 - (ordinal as i32),
            });
            continue;
        }

        let hub_slug = entry.hub.map(StudioHubId::slug).unwrap_or("");
        let shortcut = entry.shortcut_hint.unwrap_or("").to_lowercase();
        let id_low = entry.id.to_lowercase();
        let ja_low = entry.title_ja.to_lowercase();
        let en_low = entry.title_en.to_lowercase();
        let tag_low = entry.roadmap_tag.to_lowercase();

        let mut total_score = mru_bonus;
        let mut all_matched = true;

        for tok in &tokens {
            let mut best_tok: Option<i32> = None;
            let mut consider = |cand: Option<i32>, weight: i32| {
                if let Some(s) = cand {
                    let weighted = s + weight;
                    best_tok = Some(best_tok.map_or(weighted, |cur| cur.max(weighted)));
                }
            };

            consider(fuzzy_token_score(&ja_low, tok), 30);
            consider(fuzzy_token_score(&en_low, tok), 28);
            consider(fuzzy_token_score(&tag_low, tok), 45);
            consider(fuzzy_token_score(&id_low, tok), 20);
            consider(fuzzy_token_score(hub_slug, tok), 18);
            if !shortcut.is_empty() {
                consider(fuzzy_token_score(&shortcut, tok), 25);
            }
            for kw in entry.keywords {
                consider(fuzzy_token_score(&kw.to_lowercase(), tok), 35);
            }

            match best_tok {
                Some(s) => total_score += s,
                None => {
                    all_matched = false;
                    break;
                }
            }
        }

        if all_matched {
            hits.push(PaletteSearchHit {
                entry,
                score: total_score,
            });
        }
    }

    hits.sort_by(|a, b| {
        b.score
            .cmp(&a.score)
            .then_with(|| a.entry.id.cmp(b.entry.id))
    });
    hits.truncate(max_out);
    hits
}

// ============================================================================
// v7.0 #48: A/B スプリット比較ビュー設定モデル
// ============================================================================

/// A/B 比較ワイプの表示モード
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AbCompareMode {
    #[default]
    Off,
    /// 左 = A / 右 = B の垂直分割ワイプ
    VerticalSplit,
    /// 上 = A / 下 = B の水平分割ワイプ
    HorizontalSplit,
    /// 左上 = A / 右下 = B の斜めシネマワイプ
    DiagonalSplit,
    /// `|A - B| * diff_gain` によるピクセル差分強調検査
    DifferenceAmplified,
}

impl AbCompareMode {
    pub const ALL: &'static [Self] = &[
        Self::Off,
        Self::VerticalSplit,
        Self::HorizontalSplit,
        Self::DiagonalSplit,
        Self::DifferenceAmplified,
    ];

    pub fn display_name(self) -> &'static str {
        match self {
            Self::Off => "OFF (通常単一プレビュー)",
            Self::VerticalSplit => "◧ 垂直スプリット (左 A | 右 B)",
            Self::HorizontalSplit => "⬒ 水平スプリット (上 A / 下 B)",
            Self::DiagonalSplit => "◸ 斜めワイプ (左上 A / 右下 B)",
            Self::DifferenceAmplified => "🔬 ピクセル差分強調 (|A - B|)",
        }
    }
}

/// A 側（比較基準リファレンス）に何を表示するか
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AbReferenceSource {
    /// カラーグレーディング・ACEScg 色管理・35mm シネマ仕上げ適用前のオリジナル合成画 (Before)
    #[default]
    UngradedBypass,
    /// メモリへキャプチャ保存した任意の静止画フレーム (Frozen Still A)
    FrozenStill,
    /// 同一シーンの指定基準タイムコード秒 (`reference_sec`) のフレーム（ショット間色合わせ確認向け）
    ReferenceTimecode,
    /// 別シーン (`reference_scene_id`) の同一時刻フレーム
    AlternateScene,
}

impl AbReferenceSource {
    pub const ALL: &'static [Self] = &[
        Self::UngradedBypass,
        Self::FrozenStill,
        Self::ReferenceTimecode,
        Self::AlternateScene,
    ];

    pub fn display_name(self) -> &'static str {
        match self {
            Self::UngradedBypass => "Before 色補正/仕上げバイパス (未グレーディング A)",
            Self::FrozenStill => "📸 キャプチャ静止画 A (Frozen Still)",
            Self::ReferenceTimecode => "⏱ 基準タイムコード秒フレーム",
            Self::AlternateScene => "🎞 別シーン比較",
        }
    }
}

fn default_ab_split_ratio() -> f32 {
    0.5
}

fn default_ab_diff_gain() -> f32 {
    4.0
}

fn default_true() -> bool {
    true
}

/// シーン単位で保持・Undo 可能な A/B スプリット比較ビュー設定
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AbCompareConfig {
    #[serde(default)]
    pub mode: AbCompareMode,
    #[serde(default)]
    pub reference: AbReferenceSource,
    /// 分割ライン位置 (`0.05..=0.95`, 既定 `0.5`)
    #[serde(default = "default_ab_split_ratio")]
    pub split_ratio: f32,
    /// `AbReferenceSource::ReferenceTimecode` 時の基準時刻（秒）
    #[serde(default)]
    pub reference_sec: f64,
    /// `AbReferenceSource::AlternateScene` 時の比較先シーン ID
    #[serde(default)]
    pub reference_scene_id: Option<SceneId>,
    /// `AbCompareMode::DifferenceAmplified` 時の差分増幅ゲイン (`1.0..=16.0`)
    #[serde(default = "default_ab_diff_gain")]
    pub diff_gain: f32,
    /// 分割境界ラインと A/B インジケータを描画するか
    #[serde(default = "default_true")]
    pub show_divider: bool,
    /// A と B の左右/上下を入れ替えるか
    #[serde(default)]
    pub swap_sides: bool,
}

impl Default for AbCompareConfig {
    fn default() -> Self {
        Self {
            mode: AbCompareMode::Off,
            reference: AbReferenceSource::UngradedBypass,
            split_ratio: default_ab_split_ratio(),
            reference_sec: 0.0,
            reference_scene_id: None,
            diff_gain: default_ab_diff_gain(),
            show_divider: true,
            swap_sides: false,
        }
    }
}

impl AbCompareConfig {
    pub fn is_active(&self) -> bool {
        self.mode != AbCompareMode::Off
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn six_studio_hubs_cover_all_hub_commands_and_fuzzy_search_works() {
        assert_eq!(StudioHubId::ALL.len(), 6);
        for &hub in StudioHubId::ALL {
            let cmds = commands_for_hub(hub);
            assert!(
                cmds.len() >= 5,
                "hub {:?} should contain at least 5 integrated tools, got {}",
                hub,
                cmds.len()
            );
            assert_eq!(StudioHubId::from_slug(hub.slug()), Some(hub));
        }

        // Japanese keyword search ("ワイヤー消し") -> VFX Paint (#42)
        let wire_hits = fuzzy_search_commands("ワイヤー消し", &[], 5);
        assert!(!wire_hits.is_empty());
        assert_eq!(wire_hits[0].entry.id, "hub.vfx.paint_inpaint");

        // Roadmap number search ("#48") -> Conform/Index & A/B compare
        let v70_hits = fuzzy_search_commands("#48", &[], 10);
        assert!(
            v70_hits
                .iter()
                .any(|h| h.entry.id == "hub.edit.conform_index")
        );
        assert!(
            v70_hits
                .iter()
                .any(|h| h.entry.id == "hub.color.ab_compare")
        );

        // Subsequence fuzzy search ("acso" -> ACEScg/OCIO)
        let aces_hits = fuzzy_search_commands("aces ocio", &[], 5);
        assert!(!aces_hits.is_empty());
        assert_eq!(aces_hits[0].entry.id, "hub.color.aces_ocio");

        // MRU boost surfaces recently executed command at top when query is empty
        let recent = vec!["hub.audio.podcast_director".to_string()];
        let empty_hits = fuzzy_search_commands("", &recent, 5);
        assert_eq!(empty_hits[0].entry.id, "hub.audio.podcast_director");
    }
}

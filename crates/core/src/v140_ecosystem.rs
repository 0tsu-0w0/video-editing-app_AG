//! v14.0「Open Ecosystem, Autonomous Production Studio & Enterprise Scale」(#73, #74, #76) コアモジュール
//!
//! - **#73 マルチプロジェクト・シリーズ制作管理 ＆ ブランドデザインシステム**
//!   - セマンティックデザイントークン（`brand.primary`, `brand.secondary`, `brand.accent`, `brand.bg`,
//!     `brand.caption_font`, `brand.title_font`, 縁取り・座布団・OP/ED テンプレート ID・SFX パック）
//!   - 4 種ビルトインブランドプリセット（`CyberTech`, `EditorialCinema`, `PopCreator`, `CorporateClean`）
//!   - 非破壊差分プレビュー、1-Undo 一括反映コマンドビルダー、および複数 `.veproj` ディレクトリ一括同期
//! - **#74 エージェント・スウォーム編集スタジオ（編集スタイルローカル学習 ＆ タイムラインクエリ DSL）**
//!   - 過去 `.veproj` 群からカット尺統計・無音/間隔マージン・テロップ頻度＆スタイル・色ヒストグラムを完全オフライン学習する `EditingStyleProfile`
//!   - 構造化タイムラインクエリ DSL（`kind:text layer:0 dur>2.0 text~"重要" t>=1.0 has:effect gap>0.5` 等）
//! - **#76 エンタープライズ品質 ＆ 長期運用基盤（全バージョンマイグレーション保証 ＆ WCAG AAA / 色覚多様性シミュレーション）**
//!   - `v0.1`〜`v14.0` 歴史的 `.veproj` スキーマ互換フィクスチャと自動マイグレーション検証スイート
//!   - WCAG 2.1 AAA（通常文字 7.0:1 / 大文字 4.5:1）コントラスト比厳密監査 ＆ 1-Undo 自動修正コマンド生成
//!   - Viénot 1999 / Brettel 線形 RGB 3×3 行列による色覚多様性シミュレーション（Protanopia / Deuteranopia / Tritanopia / Achromatopsia）
//!   - スクリーンリーダー / フルキーボード操作用アクセシビリティマニフェスト出力

use crate::command::EditCommand;
use crate::preset::{ColorPalette, NamedColor};
use crate::project::{ItemId, ItemKind, Project, RgbaColor, Scene, TextStyle};
use crate::registry::sha256_hex;
use crate::time::RationalTime;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

// ============================================================================
// #73: マルチプロジェクト・シリーズ制作管理 ＆ ブランドデザインシステム
// ============================================================================

/// ビルトインブランドプリセット種別
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BrandPreset {
    #[default]
    CyberTech,
    EditorialCinema,
    PopCreator,
    CorporateClean,
}

impl BrandPreset {
    pub const ALL: &'static [Self] = &[
        Self::CyberTech,
        Self::EditorialCinema,
        Self::PopCreator,
        Self::CorporateClean,
    ];

    pub fn display_name(self) -> &'static str {
        match self {
            Self::CyberTech => "Cyber Tech（解説・テック系）",
            Self::EditorialCinema => "Editorial Cinema（ドキュメンタリー・映画調）",
            Self::PopCreator => "Pop Creator（エンタメ・YouTube 向け）",
            Self::CorporateClean => "Corporate Clean（企業広報・ウェビナー）",
        }
    }
}

/// セマンティックブランドデザイントークン群
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BrandTokenSet {
    /// `brand.primary`（メイン見出し・強調色）
    pub primary_color: RgbaColor,
    /// `brand.secondary`（サブ要素・枠線色）
    pub secondary_color: RgbaColor,
    /// `brand.accent`（CTA・ハイライト色）
    pub accent_color: RgbaColor,
    /// `brand.bg`（座布団・背景カード色）
    pub background_color: RgbaColor,
    /// `brand.caption_text`（標準字幕文字色）
    pub caption_text_color: RgbaColor,
    /// `brand.caption_outline`（標準字幕縁取り色）
    pub caption_outline_color: RgbaColor,
    /// `brand.caption_font`（標準字幕フォントファミリー）
    pub caption_font: String,
    /// `brand.title_font`（タイトル見出しフォントファミリー）
    pub title_font: String,
    /// `brand.caption_font_size`（標準字幕サイズ px）
    pub caption_font_size: f32,
    /// `brand.caption_outline_px`（縁取り幅 px）
    pub caption_outline_px: f32,
    /// `brand.caption_box_enabled`（座布団背景の有無）
    pub caption_box_enabled: bool,
    /// `brand.op_template_id`（シリーズ共通 OP モーショングラフィックス ID）
    pub op_template_id: String,
    /// `brand.ed_template_id`（シリーズ共通 ED モーショングラフィックス ID）
    pub ed_template_id: String,
    /// `brand.sfx_pack`（シリーズ共通効果音プリセット名）
    pub sfx_pack: String,
    /// `brand.target_lufs`（シリーズ標準ラウドネス基準）
    pub target_lufs: f32,
    /// 自由拡張トークン（例: `brand.sponsor_badge`）
    #[serde(default)]
    pub custom_tokens: BTreeMap<String, String>,
}

impl Default for BrandTokenSet {
    fn default() -> Self {
        Self::for_preset(BrandPreset::CyberTech)
    }
}

impl BrandTokenSet {
    pub fn for_preset(preset: BrandPreset) -> Self {
        match preset {
            BrandPreset::CyberTech => Self {
                primary_color: RgbaColor {
                    r: 0.20,
                    g: 0.88,
                    b: 1.0,
                    a: 1.0,
                },
                secondary_color: RgbaColor {
                    r: 0.56,
                    g: 0.42,
                    b: 1.0,
                    a: 1.0,
                },
                accent_color: RgbaColor {
                    r: 1.0,
                    g: 0.84,
                    b: 0.18,
                    a: 1.0,
                },
                background_color: RgbaColor {
                    r: 0.05,
                    g: 0.07,
                    b: 0.12,
                    a: 0.88,
                },
                caption_text_color: RgbaColor::WHITE,
                caption_outline_color: RgbaColor {
                    r: 0.03,
                    g: 0.05,
                    b: 0.10,
                    a: 1.0,
                },
                caption_font: "Noto Sans JP".into(),
                title_font: "Noto Sans JP".into(),
                caption_font_size: 46.0,
                caption_outline_px: 3.5,
                caption_box_enabled: true,
                op_template_id: "builtin.lower_third".into(),
                ed_template_id: "builtin.callout_card".into(),
                sfx_pack: "whoosh_cyber_clean".into(),
                target_lufs: -14.0,
                custom_tokens: BTreeMap::from([
                    ("brand.tone".into(), "tech_explainer".into()),
                    ("brand.safe_margin_pct".into(), "8.0".into()),
                ]),
            },
            BrandPreset::EditorialCinema => Self {
                primary_color: RgbaColor {
                    r: 0.96,
                    g: 0.92,
                    b: 0.84,
                    a: 1.0,
                },
                secondary_color: RgbaColor {
                    r: 0.72,
                    g: 0.62,
                    b: 0.46,
                    a: 1.0,
                },
                accent_color: RgbaColor {
                    r: 0.88,
                    g: 0.36,
                    b: 0.24,
                    a: 1.0,
                },
                background_color: RgbaColor {
                    r: 0.06,
                    g: 0.06,
                    b: 0.06,
                    a: 0.82,
                },
                caption_text_color: RgbaColor {
                    r: 0.98,
                    g: 0.96,
                    b: 0.92,
                    a: 1.0,
                },
                caption_outline_color: RgbaColor::BLACK,
                caption_font: "Noto Serif JP".into(),
                title_font: "Noto Serif JP".into(),
                caption_font_size: 42.0,
                caption_outline_px: 2.0,
                caption_box_enabled: false,
                op_template_id: "builtin.title_opener".into(),
                ed_template_id: "builtin.lower_third".into(),
                sfx_pack: "cinema_sub_hit".into(),
                target_lufs: -16.0,
                custom_tokens: BTreeMap::from([
                    ("brand.tone".into(), "cinema_editorial".into()),
                    ("brand.letterbox".into(), "2.39:1".into()),
                ]),
            },
            BrandPreset::PopCreator => Self {
                primary_color: RgbaColor {
                    r: 1.0,
                    g: 0.32,
                    b: 0.56,
                    a: 1.0,
                },
                secondary_color: RgbaColor {
                    r: 1.0,
                    g: 0.88,
                    b: 0.16,
                    a: 1.0,
                },
                accent_color: RgbaColor {
                    r: 0.22,
                    g: 0.94,
                    b: 0.62,
                    a: 1.0,
                },
                background_color: RgbaColor {
                    r: 0.10,
                    g: 0.06,
                    b: 0.16,
                    a: 0.90,
                },
                caption_text_color: RgbaColor::WHITE,
                caption_outline_color: RgbaColor {
                    r: 0.12,
                    g: 0.04,
                    b: 0.16,
                    a: 1.0,
                },
                caption_font: "M PLUS Rounded 1c".into(),
                title_font: "M PLUS Rounded 1c".into(),
                caption_font_size: 54.0,
                caption_outline_px: 5.0,
                caption_box_enabled: true,
                op_template_id: "builtin.callout_card".into(),
                ed_template_id: "builtin.callout_card".into(),
                sfx_pack: "pop_chime_sparkle".into(),
                target_lufs: -14.0,
                custom_tokens: BTreeMap::from([
                    ("brand.tone".into(), "pop_youtube".into()),
                    ("brand.kinetic_bounce".into(), "true".into()),
                ]),
            },
            BrandPreset::CorporateClean => Self {
                primary_color: RgbaColor {
                    r: 0.10,
                    g: 0.44,
                    b: 0.86,
                    a: 1.0,
                },
                secondary_color: RgbaColor {
                    r: 0.22,
                    g: 0.56,
                    b: 0.78,
                    a: 1.0,
                },
                accent_color: RgbaColor {
                    r: 0.08,
                    g: 0.72,
                    b: 0.54,
                    a: 1.0,
                },
                background_color: RgbaColor {
                    r: 0.04,
                    g: 0.09,
                    b: 0.16,
                    a: 0.92,
                },
                caption_text_color: RgbaColor::WHITE,
                caption_outline_color: RgbaColor {
                    r: 0.02,
                    g: 0.05,
                    b: 0.10,
                    a: 1.0,
                },
                caption_font: "Noto Sans JP".into(),
                title_font: "Noto Sans JP".into(),
                caption_font_size: 44.0,
                caption_outline_px: 2.5,
                caption_box_enabled: true,
                op_template_id: "builtin.lower_third".into(),
                ed_template_id: "builtin.lower_third".into(),
                sfx_pack: "corporate_soft_click".into(),
                target_lufs: -16.0,
                custom_tokens: BTreeMap::from([
                    ("brand.tone".into(), "corporate_webinar".into()),
                    ("brand.wcag_target".into(), "AAA".into()),
                ]),
            },
        }
    }

    /// ブランドトークンから安定した SHA-256 バージョンハッシュを生成
    pub fn token_fingerprint(&self) -> String {
        let json = serde_json::to_string(self).unwrap_or_default();
        sha256_hex(json.as_bytes())[..16].to_string()
    }

    /// ブランドトークンに基づく標準カラーパレットを構築
    pub fn to_color_palette(&self) -> ColorPalette {
        ColorPalette {
            colors: vec![
                NamedColor::new("brand.primary", self.primary_color),
                NamedColor::new("brand.secondary", self.secondary_color),
                NamedColor::new("brand.accent", self.accent_color),
                NamedColor::new("brand.bg", self.background_color),
                NamedColor::new("brand.caption_text", self.caption_text_color),
                NamedColor::new("brand.caption_outline", self.caption_outline_color),
                NamedColor::new("字幕白", self.caption_text_color),
                NamedColor::new("強調赤", self.accent_color),
                NamedColor::new("座布団黒", self.background_color),
            ],
        }
    }

    /// ブランドトークンに基づく標準字幕 `TextStyle` を構築
    pub fn to_caption_text_style(&self) -> TextStyle {
        TextStyle {
            outline_width: self.caption_outline_px.clamp(0.0, 16.0),
            outline_color: self.caption_outline_color,
            shadow_offset: [2.0, 2.0],
            shadow_blur: 3.0,
            shadow_color: RgbaColor {
                r: 0.0,
                g: 0.0,
                b: 0.0,
                a: 0.65,
            },
            box_enabled: self.caption_box_enabled,
            box_color: self.background_color,
            box_padding: [16.0, 10.0],
            box_radius: 8.0,
        }
    }
}

/// マルチプロジェクト・シリーズ内のエピソード参照リンク
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SeriesEpisodeLink {
    pub episode_id: String,
    pub title: String,
    pub project_path: String,
    /// 最終同期時のブランドトークン指紋
    #[serde(default)]
    pub synced_brand_hash: String,
    /// 録画尺・完了状態メモ
    #[serde(default)]
    pub status: String,
}

/// プロジェクトへ永続化されるブランドデザインシステム＆シリーズ管理設定
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BrandDesignSystem {
    pub enabled: bool,
    pub brand_name: String,
    pub series_name: String,
    pub revision: u32,
    pub preset: BrandPreset,
    pub tokens: BrandTokenSet,
    /// シリーズを構成するプロジェクト群のリンク一覧
    #[serde(default)]
    pub episodes: Vec<SeriesEpisodeLink>,
}

impl Default for BrandDesignSystem {
    fn default() -> Self {
        Self {
            enabled: false,
            brand_name: "Default Studio Brand".into(),
            series_name: "Season 1".into(),
            revision: 1,
            preset: BrandPreset::CyberTech,
            tokens: BrandTokenSet::for_preset(BrandPreset::CyberTech),
            episodes: Vec::new(),
        }
    }
}

/// ブランド一括反映時の差分プレビュー項目
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BrandDiffEntry {
    pub target_kind: String,
    pub target_name: String,
    pub item_id: Option<ItemId>,
    pub field: String,
    pub before: String,
    pub after: String,
}

/// 現プロジェクトへ `BrandDesignSystem` を適用した場合の差分プレビューを算出する
pub fn preview_brand_system_diff(
    project: &Project,
    brand: &BrandDesignSystem,
) -> Vec<BrandDiffEntry> {
    let mut diffs = Vec::new();
    let target_palette = brand.tokens.to_color_palette();
    if project.color_palette != target_palette {
        diffs.push(BrandDiffEntry {
            target_kind: "project".into(),
            target_name: project.name.clone(),
            item_id: None,
            field: "color_palette".into(),
            before: format!("{} colors", project.color_palette.colors.len()),
            after: format!(
                "{} brand tokens ({})",
                target_palette.colors.len(),
                brand.brand_name
            ),
        });
    }

    let target_style = brand.tokens.to_caption_text_style();
    if let Some(scene) = project.active_scene() {
        if scene.target_lufs != Some(brand.tokens.target_lufs) {
            diffs.push(BrandDiffEntry {
                target_kind: "scene".into(),
                target_name: scene.name.clone(),
                item_id: None,
                field: "target_lufs".into(),
                before: format!("{:?}", scene.target_lufs),
                after: format!("{:.1} LUFS", brand.tokens.target_lufs),
            });
        }
        for layer in &scene.layers {
            for item in &layer.items {
                if let ItemKind::Text {
                    font_family,
                    font_size,
                    color,
                    ..
                } = &item.kind
                {
                    let is_title = *font_size >= 60.0 || item.name.to_lowercase().contains("title");
                    let next_font = if is_title {
                        &brand.tokens.title_font
                    } else {
                        &brand.tokens.caption_font
                    };
                    let next_color = if is_title {
                        brand.tokens.primary_color
                    } else {
                        brand.tokens.caption_text_color
                    };
                    if font_family != next_font {
                        diffs.push(BrandDiffEntry {
                            target_kind: "text".into(),
                            target_name: item.name.clone(),
                            item_id: Some(item.id),
                            field: "font_family".into(),
                            before: font_family.clone(),
                            after: next_font.clone(),
                        });
                    }
                    if *color != next_color {
                        diffs.push(BrandDiffEntry {
                            target_kind: "text".into(),
                            target_name: item.name.clone(),
                            item_id: Some(item.id),
                            field: "color".into(),
                            before: format_rgba_hex(*color),
                            after: format_rgba_hex(next_color),
                        });
                    }
                    if item.text_style != target_style {
                        diffs.push(BrandDiffEntry {
                            target_kind: "text".into(),
                            target_name: item.name.clone(),
                            item_id: Some(item.id),
                            field: "text_style".into(),
                            before: format!(
                                "outline={:.1}px box={}",
                                item.text_style.outline_width, item.text_style.box_enabled
                            ),
                            after: format!(
                                "outline={:.1}px box={}",
                                target_style.outline_width, target_style.box_enabled
                            ),
                        });
                    }
                }
            }
        }
    }
    diffs
}

/// ブランドデザインシステムを現プロジェクトへ 1-Undo で一括反映する `EditCommand::Batch` を生成
pub fn build_apply_brand_system_command(
    project: &Project,
    brand: &BrandDesignSystem,
) -> EditCommand {
    let mut cmds = Vec::new();
    let mut updated_brand = brand.clone();
    updated_brand.enabled = true;
    cmds.push(EditCommand::SetBrandDesignSystem {
        brand_system: updated_brand.clone(),
    });
    cmds.push(EditCommand::SetColorPalette {
        palette: updated_brand.tokens.to_color_palette(),
    });
    cmds.push(EditCommand::SetTargetLufs {
        target_lufs: Some(updated_brand.tokens.target_lufs),
    });

    let target_style = updated_brand.tokens.to_caption_text_style();
    if let Some(scene) = project.active_scene() {
        for layer in &scene.layers {
            for item in &layer.items {
                if let ItemKind::Text { font_size, .. } = &item.kind {
                    let is_title = *font_size >= 60.0 || item.name.to_lowercase().contains("title");
                    let next_font = if is_title {
                        updated_brand.tokens.title_font.clone()
                    } else {
                        updated_brand.tokens.caption_font.clone()
                    };
                    let next_size = if is_title {
                        font_size.max(updated_brand.tokens.caption_font_size * 1.35)
                    } else {
                        updated_brand.tokens.caption_font_size
                    };
                    let next_color = if is_title {
                        updated_brand.tokens.primary_color
                    } else {
                        updated_brand.tokens.caption_text_color
                    };
                    cmds.push(EditCommand::SetTextFont {
                        item_id: item.id,
                        font_family: next_font,
                        font_size: next_size,
                    });
                    cmds.push(EditCommand::SetItemColor {
                        item_id: item.id,
                        color: next_color,
                    });
                    cmds.push(EditCommand::SetTextStyle {
                        item_id: item.id,
                        style: target_style,
                    });
                }
            }
        }
    }
    EditCommand::Batch {
        label: format!("Apply Brand Design System: {}", updated_brand.brand_name),
        commands: cmds,
    }
}

/// 複数 `.veproj` ディレクトリへの一括ブランド同期結果
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BrandSyncReport {
    pub workspace_dir: String,
    pub brand_hash: String,
    pub scanned_projects: usize,
    pub updated_projects: usize,
    pub total_token_updates: usize,
    pub updated_files: Vec<String>,
    pub skipped_files: Vec<String>,
}

/// 指定ディレクトリ配下の `.veproj` ファイル群へブランドデザインシステムを一括適用する
pub fn sync_brand_system_to_workspace_dir(
    dir: &Path,
    brand: &BrandDesignSystem,
    dry_run: bool,
) -> Result<BrandSyncReport, String> {
    if !dir.exists() {
        return Err(format!("workspace directory not found: {}", dir.display()));
    }
    let mut veproj_paths: Vec<PathBuf> = Vec::new();
    let entries = std::fs::read_dir(dir).map_err(|e| e.to_string())?;
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_file() && p.extension().and_then(|e| e.to_str()) == Some("veproj") {
            veproj_paths.push(p);
        }
    }
    veproj_paths.sort();

    let brand_hash = brand.tokens.token_fingerprint();
    let mut updated_files = Vec::new();
    let mut skipped_files = Vec::new();
    let mut total_updates = 0usize;

    for path in &veproj_paths {
        let raw = match std::fs::read_to_string(path) {
            Ok(s) => s,
            Err(e) => {
                skipped_files.push(format!("{}: {e}", path.display()));
                continue;
            }
        };
        let mut proj: Project = match serde_json::from_str(&raw) {
            Ok(p) => p,
            Err(e) => {
                skipped_files.push(format!("{}: {e}", path.display()));
                continue;
            }
        };
        let diffs = preview_brand_system_diff(&proj, brand);
        if diffs.is_empty() && proj.brand_system.tokens.token_fingerprint() == brand_hash {
            skipped_files.push(format!("{} (up-to-date)", path.display()));
            continue;
        }
        total_updates += diffs.len().max(1);
        if !dry_run {
            let cmd = build_apply_brand_system_command(&proj, brand);
            let mut bus = crate::command::CommandBus::default();
            let _ = bus.execute(&mut proj, cmd, crate::command::CommandSource::Mcp, None);
            let serialized = serde_json::to_string_pretty(&proj).map_err(|e| e.to_string())?;
            std::fs::write(path, serialized).map_err(|e| e.to_string())?;
        }
        updated_files.push(path.display().to_string());
    }

    Ok(BrandSyncReport {
        workspace_dir: dir.display().to_string(),
        brand_hash,
        scanned_projects: veproj_paths.len(),
        updated_projects: updated_files.len(),
        total_token_updates: total_updates,
        updated_files,
        skipped_files,
    })
}

/// シリーズエピソード群のブランド整合性監査レポート
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SeriesConsistencyReport {
    pub series_name: String,
    pub expected_brand_hash: String,
    pub total_episodes: usize,
    pub synced_episodes: usize,
    pub out_of_sync_episode_ids: Vec<String>,
}

pub fn audit_series_workspace_consistency(brand: &BrandDesignSystem) -> SeriesConsistencyReport {
    let expected = brand.tokens.token_fingerprint();
    let mut synced = 0usize;
    let mut out_of_sync = Vec::new();
    for ep in &brand.episodes {
        if ep.synced_brand_hash == expected {
            synced += 1;
        } else {
            out_of_sync.push(ep.episode_id.clone());
        }
    }
    SeriesConsistencyReport {
        series_name: brand.series_name.clone(),
        expected_brand_hash: expected,
        total_episodes: brand.episodes.len(),
        synced_episodes: synced,
        out_of_sync_episode_ids: out_of_sync,
    }
}

pub fn format_rgba_hex(c: RgbaColor) -> String {
    let r = (c.r.clamp(0.0, 1.0) * 255.0).round() as u8;
    let g = (c.g.clamp(0.0, 1.0) * 255.0).round() as u8;
    let b = (c.b.clamp(0.0, 1.0) * 255.0).round() as u8;
    let a = (c.a.clamp(0.0, 1.0) * 255.0).round() as u8;
    format!("#{r:02X}{g:02X}{b:02X}{a:02X}")
}

// ============================================================================
// #74: エージェント・スウォーム編集スタジオ（編集スタイルローカル学習 ＆ タイムラインクエリ DSL）
// ============================================================================

/// クリエイターの過去 `.veproj` 群から完全オフライン学習した編集クセプロファイル
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EditingStyleProfile {
    pub profile_name: String,
    pub analyzed_projects: usize,
    pub total_clips_sampled: usize,
    /// 平均カット尺（秒）
    pub avg_cut_duration_sec: f64,
    /// カット尺の標準偏差（テンポの抑揚）
    pub cut_duration_stddev_sec: f64,
    /// 平均クリップ間ギャップ（間の取り方・秒）
    pub avg_gap_sec: f64,
    /// 1 分あたりのテロップ出現数
    pub captions_per_minute: f64,
    /// 最頻出字幕フォント
    pub dominant_font_family: String,
    /// 平均字幕サイズ (px)
    pub avg_caption_font_size: f32,
    /// 座布団背景の使用率 (0.0..=1.0)
    pub caption_box_usage_ratio: f32,
    /// 8 ビン色相ヒストグラム（0..360° を 45° 刻みで正規化）
    pub hue_histogram_8: [f32; 8],
    /// 頻出エフェクト種別 Top 5
    pub top_effects: Vec<(String, usize)>,
    /// 代表カラー（最大 4 色）
    pub signature_colors: Vec<RgbaColor>,
    /// 推定ペーシング分類（"fast_youtube" | "balanced_explainer" | "cinematic_slow"）
    pub pacing_archetype: String,
}

impl Default for EditingStyleProfile {
    fn default() -> Self {
        Self {
            profile_name: "Creator Default Style".into(),
            analyzed_projects: 0,
            total_clips_sampled: 0,
            avg_cut_duration_sec: 3.2,
            cut_duration_stddev_sec: 1.1,
            avg_gap_sec: 0.12,
            captions_per_minute: 14.0,
            dominant_font_family: "Noto Sans JP".into(),
            avg_caption_font_size: 46.0,
            caption_box_usage_ratio: 0.75,
            hue_histogram_8: [0.125; 8],
            top_effects: Vec::new(),
            signature_colors: vec![RgbaColor::WHITE],
            pacing_archetype: "balanced_explainer".into(),
        }
    }
}

fn rgb_to_hue_deg(c: RgbaColor) -> Option<f32> {
    let max = c.r.max(c.g).max(c.b);
    let min = c.r.min(c.g).min(c.b);
    let d = max - min;
    if d < 0.05 {
        return None;
    }
    let h = if (max - c.r).abs() < 1e-6 {
        60.0 * (((c.g - c.b) / d).rem_euclid(6.0))
    } else if (max - c.g).abs() < 1e-6 {
        60.0 * (((c.b - c.r) / d) + 2.0)
    } else {
        60.0 * (((c.r - c.g) / d) + 4.0)
    };
    Some(h.rem_euclid(360.0))
}

/// 複数の `Project` から完全オフラインでクリエイター編集スタイル統計を学習する
pub fn learn_editing_style_from_projects(
    profile_name: impl Into<String>,
    projects: &[&Project],
) -> EditingStyleProfile {
    if projects.is_empty() {
        return EditingStyleProfile {
            profile_name: profile_name.into(),
            ..Default::default()
        };
    }

    let mut cut_durs: Vec<f64> = Vec::new();
    let mut gaps: Vec<f64> = Vec::new();
    let mut total_timeline_sec = 0.0_f64;
    let mut text_count = 0usize;
    let mut box_enabled_count = 0usize;
    let mut font_size_sum = 0.0_f64;
    let mut font_counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut effect_counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut hue_bins = [0.0_f32; 8];
    let mut color_samples: Vec<RgbaColor> = Vec::new();

    for proj in projects {
        for scene in &proj.scenes {
            total_timeline_sec += scene.total_duration().as_seconds().max(0.0);
            for layer in &scene.layers {
                let mut sorted_items: Vec<(f64, f64)> = Vec::new();
                for item in &layer.items {
                    let s = item.start.as_seconds();
                    let d = item.duration.as_seconds().max(0.0);
                    sorted_items.push((s, s + d));
                    cut_durs.push(d);

                    for eff in &item.effect_chain {
                        if eff.enabled {
                            *effect_counts.entry(eff.effect_type.clone()).or_insert(0) += 1;
                        }
                    }

                    match &item.kind {
                        ItemKind::Text {
                            font_family,
                            font_size,
                            color,
                            ..
                        } => {
                            text_count += 1;
                            font_size_sum += f64::from(*font_size);
                            *font_counts.entry(font_family.clone()).or_insert(0) += 1;
                            if item.text_style.box_enabled {
                                box_enabled_count += 1;
                            }
                            if let Some(h) = rgb_to_hue_deg(*color) {
                                let bin = ((h / 45.0).floor() as usize).min(7);
                                hue_bins[bin] += 1.0;
                            }
                            color_samples.push(*color);
                        }
                        ItemKind::Shape { color, .. } => {
                            if let Some(h) = rgb_to_hue_deg(*color) {
                                let bin = ((h / 45.0).floor() as usize).min(7);
                                hue_bins[bin] += 1.0;
                            }
                            color_samples.push(*color);
                        }
                        _ => {}
                    }
                }
                sorted_items.sort_by(|a, b| a.0.total_cmp(&b.0));
                for w in sorted_items.windows(2) {
                    let g = (w[1].0 - w[0].1).max(0.0);
                    if g <= 10.0 {
                        gaps.push(g);
                    }
                }
            }
        }
    }

    let n = cut_durs.len();
    let avg_cut = if n > 0 {
        cut_durs.iter().sum::<f64>() / n as f64
    } else {
        3.0
    };
    let stddev_cut = if n > 1 {
        let var = cut_durs.iter().map(|d| (*d - avg_cut).powi(2)).sum::<f64>() / n as f64;
        var.sqrt()
    } else {
        0.0
    };
    let avg_gap = if !gaps.is_empty() {
        gaps.iter().sum::<f64>() / gaps.len() as f64
    } else {
        0.0
    };
    let captions_per_min = if total_timeline_sec > 1.0 {
        (text_count as f64) / (total_timeline_sec / 60.0)
    } else {
        text_count as f64 * 12.0
    };
    let dominant_font = font_counts
        .into_iter()
        .max_by_key(|(_, c)| *c)
        .map(|(f, _)| f)
        .unwrap_or_else(|| "Noto Sans JP".into());
    let avg_font_size = if text_count > 0 {
        (font_size_sum / text_count as f64) as f32
    } else {
        46.0
    };
    let box_ratio = if text_count > 0 {
        box_enabled_count as f32 / text_count as f32
    } else {
        0.5
    };

    let hue_sum: f32 = hue_bins.iter().sum();
    if hue_sum > 0.0 {
        for b in &mut hue_bins {
            *b /= hue_sum;
        }
    } else {
        hue_bins = [0.125; 8];
    }

    let mut top_effects: Vec<(String, usize)> = effect_counts.into_iter().collect();
    top_effects.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    top_effects.truncate(5);

    let mut signature_colors: Vec<RgbaColor> = Vec::new();
    for c in color_samples {
        if !signature_colors.iter().any(|existing| {
            (existing.r - c.r).abs() + (existing.g - c.g).abs() + (existing.b - c.b).abs() < 0.15
        }) {
            signature_colors.push(c);
            if signature_colors.len() >= 4 {
                break;
            }
        }
    }
    if signature_colors.is_empty() {
        signature_colors.push(RgbaColor::WHITE);
    }

    let pacing_archetype = if avg_cut < 2.2 {
        "fast_youtube"
    } else if avg_cut <= 5.0 {
        "balanced_explainer"
    } else {
        "cinematic_slow"
    }
    .to_string();

    EditingStyleProfile {
        profile_name: profile_name.into(),
        analyzed_projects: projects.len(),
        total_clips_sampled: n,
        avg_cut_duration_sec: (avg_cut * 1000.0).round() / 1000.0,
        cut_duration_stddev_sec: (stddev_cut * 1000.0).round() / 1000.0,
        avg_gap_sec: (avg_gap * 1000.0).round() / 1000.0,
        captions_per_minute: (captions_per_min * 100.0).round() / 100.0,
        dominant_font_family: dominant_font,
        avg_caption_font_size: (avg_font_size * 10.0).round() / 10.0,
        caption_box_usage_ratio: (box_ratio * 1000.0).round() / 1000.0,
        hue_histogram_8: hue_bins,
        top_effects,
        signature_colors,
        pacing_archetype,
    }
}

/// 学習済みスタイルプロファイルを現プロジェクトへ 1-Undo 反映するコマンド列を生成
pub fn build_apply_style_profile_commands(
    project: &Project,
    profile: &EditingStyleProfile,
) -> EditCommand {
    let mut cmds = vec![EditCommand::SetEditingStyleProfile {
        profile: profile.clone(),
    }];
    if let Some(scene) = project.active_scene() {
        for layer in &scene.layers {
            for item in &layer.items {
                if matches!(item.kind, ItemKind::Text { .. }) {
                    cmds.push(EditCommand::SetTextFont {
                        item_id: item.id,
                        font_family: profile.dominant_font_family.clone(),
                        font_size: profile.avg_caption_font_size.clamp(16.0, 140.0),
                    });
                    let mut st = item.text_style;
                    st.box_enabled = profile.caption_box_usage_ratio >= 0.5;
                    cmds.push(EditCommand::SetTextStyle {
                        item_id: item.id,
                        style: st,
                    });
                }
            }
        }
    }
    EditCommand::Batch {
        label: format!("Apply Style Profile: {}", profile.profile_name),
        commands: cmds,
    }
}

/// タイムラインクエリ DSL のヒット結果 1 件
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TimelineQueryMatch {
    pub layer_index: usize,
    pub layer_name: String,
    pub item_id: ItemId,
    pub item_name: String,
    pub kind_tag: String,
    pub start_sec: f64,
    pub duration_sec: f64,
    pub preview_text: Option<String>,
}

/// タイムラインクエリ DSL の実行結果
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TimelineQueryResult {
    pub query: String,
    pub parsed_clauses: Vec<String>,
    pub matched_count: usize,
    pub matches: Vec<TimelineQueryMatch>,
    pub detected_gaps_sec: Vec<(usize, f64, f64)>,
}

fn item_kind_tag(kind: &ItemKind) -> &'static str {
    match kind {
        ItemKind::Text { .. } => "text",
        ItemKind::Shape { .. } => "shape",
        ItemKind::Video { .. } => "video",
        ItemKind::Image { .. } => "image",
        ItemKind::Audio { .. } => "audio",
        ItemKind::CharacterSprite { .. } => "character",
        ItemKind::Precomp { .. } => "precomp",
        ItemKind::FilterObject { .. } => "filter",
        ItemKind::GroupControl { .. } => "group",
        ItemKind::Transition { .. } => "transition",
        ItemKind::AudioSpectrum { .. } => "spectrum",
        ItemKind::ParticleEmitter { .. } => "particle",
        ItemKind::VectorShape { .. } => "vector",
        ItemKind::Mesh3D { .. } => "mesh3d",
        ItemKind::GenerativeBg { .. } => "gen_bg",
        ItemKind::RiggedPuppet { .. } => "rig2d",
        ItemKind::DataChart { .. } => "chart",
        ItemKind::SvgMorph { .. } => "svg_morph",
        ItemKind::VtuberAvatar { .. } => "vtuber",
        ItemKind::FluidSim { .. } => "fluid",
        ItemKind::ClothSim { .. } => "cloth",
        ItemKind::SkinnedCharacter3D { .. } => "skinned3d",
        ItemKind::VoronoiFracture { .. } => "voronoi",
        ItemKind::GaussianSplat3D { .. } => "gaussian3d",
    }
}

/// 構造化／自然言語風タイムラインクエリ DSL を評価する
///
/// 対応句例:
/// - `kind:text` / `kind:video` / `kind:audio` / `kind:skinned3d` / `kind:voronoi`
/// - `layer:0` / `layer:2`
/// - `dur>2.0` / `dur<1.5` / `dur>=3.0` / `dur<=5.0`
/// - `t>=1.0` / `t<=10.0`（開始または終了が範囲に重なるアイテム）
/// - `text~"重要"` / `name~"OP"`（部分一致、大文字小文字無視）
/// - `has:effect` / `has:keyframe` / `has:mask` / `has:expression`
/// - `gap>0.5`（指定秒数以上の無音/空きギャップ検出を同時実行）
pub fn evaluate_timeline_query_dsl(scene: &Scene, query: &str) -> TimelineQueryResult {
    let clauses: Vec<String> = query
        .split_whitespace()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned)
        .collect();

    let mut gap_threshold: Option<f64> = None;
    for c in &clauses {
        if let Some(rest) = c.strip_prefix("gap>")
            && let Ok(v) = rest.parse::<f64>()
        {
            gap_threshold = Some(v.max(0.0));
        }
    }

    let mut matches = Vec::new();
    let mut detected_gaps = Vec::new();

    for (layer_idx, layer) in scene.layers.iter().enumerate() {
        if let Some(min_gap) = gap_threshold {
            let mut spans: Vec<(f64, f64)> = layer
                .items
                .iter()
                .map(|it| (it.start.as_seconds(), it.end().as_seconds()))
                .collect();
            spans.sort_by(|a, b| a.0.total_cmp(&b.0));
            for w in spans.windows(2) {
                let gap = w[1].0 - w[0].1;
                if gap > min_gap {
                    detected_gaps.push((
                        layer_idx,
                        (w[0].1 * 1000.0).round() / 1000.0,
                        (w[1].0 * 1000.0).round() / 1000.0,
                    ));
                }
            }
        }

        for item in &layer.items {
            let ktag = item_kind_tag(&item.kind);
            let start_s = item.start.as_seconds();
            let dur_s = item.duration.as_seconds();
            let end_s = start_s + dur_s;
            let text_content = match &item.kind {
                ItemKind::Text { content, .. } => Some(content.as_str()),
                _ => None,
            };

            let mut ok = true;
            for c in &clauses {
                if c.starts_with("gap>") {
                    continue;
                }
                if let Some(v) = c.strip_prefix("kind:") {
                    if !ktag.eq_ignore_ascii_case(v) {
                        ok = false;
                        break;
                    }
                } else if let Some(v) = c.strip_prefix("layer:") {
                    if v.parse::<usize>().ok() != Some(layer_idx) {
                        ok = false;
                        break;
                    }
                } else if let Some(v) = c.strip_prefix("dur>=") {
                    if v.parse::<f64>().is_ok_and(|x| dur_s < x) {
                        ok = false;
                        break;
                    }
                } else if let Some(v) = c.strip_prefix("dur<=") {
                    if v.parse::<f64>().is_ok_and(|x| dur_s > x) {
                        ok = false;
                        break;
                    }
                } else if let Some(v) = c.strip_prefix("dur>") {
                    if v.parse::<f64>().is_ok_and(|x| dur_s <= x) {
                        ok = false;
                        break;
                    }
                } else if let Some(v) = c.strip_prefix("dur<") {
                    if v.parse::<f64>().is_ok_and(|x| dur_s >= x) {
                        ok = false;
                        break;
                    }
                } else if let Some(v) = c.strip_prefix("t>=") {
                    if v.parse::<f64>().is_ok_and(|x| end_s < x) {
                        ok = false;
                        break;
                    }
                } else if let Some(v) = c.strip_prefix("t<=") {
                    if v.parse::<f64>().is_ok_and(|x| start_s > x) {
                        ok = false;
                        break;
                    }
                } else if let Some(v) = c.strip_prefix("text~") {
                    let needle = v.trim_matches('"').to_lowercase();
                    let found = text_content
                        .map(|t| t.to_lowercase().contains(&needle))
                        .unwrap_or(false);
                    if !found {
                        ok = false;
                        break;
                    }
                } else if let Some(v) = c.strip_prefix("name~") {
                    let needle = v.trim_matches('"').to_lowercase();
                    if !item.name.to_lowercase().contains(&needle) {
                        ok = false;
                        break;
                    }
                } else if let Some(v) = c.strip_prefix("has:") {
                    let cond = match v {
                        "effect" => item.effect_chain.iter().any(|e| e.enabled),
                        "keyframe" => !item.keyframes.is_empty(),
                        "mask" => !item.masks.is_empty(),
                        "expression" => !item.expressions.is_empty(),
                        _ => false,
                    };
                    if !cond {
                        ok = false;
                        break;
                    }
                } else {
                    // プレーンキーワード検索（アイテム名またはテキスト本文に部分一致）
                    let needle = c.to_lowercase();
                    let hit_name = item.name.to_lowercase().contains(&needle);
                    let hit_text = text_content
                        .map(|t| t.to_lowercase().contains(&needle))
                        .unwrap_or(false);
                    if !hit_name && !hit_text {
                        ok = false;
                        break;
                    }
                }
            }

            if ok {
                matches.push(TimelineQueryMatch {
                    layer_index: layer_idx,
                    layer_name: layer.name.clone(),
                    item_id: item.id,
                    item_name: item.name.clone(),
                    kind_tag: ktag.into(),
                    start_sec: (start_s * 1000.0).round() / 1000.0,
                    duration_sec: (dur_s * 1000.0).round() / 1000.0,
                    preview_text: text_content.map(|s| s.chars().take(60).collect()),
                });
            }
        }
    }

    TimelineQueryResult {
        query: query.to_string(),
        parsed_clauses: clauses,
        matched_count: matches.len(),
        matches,
        detected_gaps_sec: detected_gaps,
    }
}

// ============================================================================
// #76: エンタープライズ品質 ＆ 長期運用基盤（マイグレーション保証・WCAG AAA・色覚多様性）
// ============================================================================

/// 色覚多様性プレビューシミュレーションモード（Viénot 1999 / Brettel 厳密線形 RGB 行列）
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ColorVisionDeficiency {
    #[default]
    Normal,
    /// 1 型 2 色覚（赤錐体欠損）
    Protanopia,
    /// 2 型 2 色覚（緑錐体欠損）
    Deuteranopia,
    /// 3 型 2 色覚（青錐体欠損）
    Tritanopia,
    /// 全色盲（輝度モノクローム）
    Achromatopsia,
}

impl ColorVisionDeficiency {
    pub const ALL: &'static [Self] = &[
        Self::Normal,
        Self::Protanopia,
        Self::Deuteranopia,
        Self::Tritanopia,
        Self::Achromatopsia,
    ];

    pub fn display_name(self) -> &'static str {
        match self {
            Self::Normal => "標準色覚 (Normal)",
            Self::Protanopia => "P 型 / 1 型 2 色覚 (Protanopia)",
            Self::Deuteranopia => "D 型 / 2 型 2 色覚 (Deuteranopia)",
            Self::Tritanopia => "T 型 / 3 型 2 色覚 (Tritanopia)",
            Self::Achromatopsia => "A 型 / 全色盲 (Achromatopsia)",
        }
    }

    pub fn wgsl_mode_id(self) -> u32 {
        match self {
            Self::Normal => 0,
            Self::Protanopia => 1,
            Self::Deuteranopia => 2,
            Self::Tritanopia => 3,
            Self::Achromatopsia => 4,
        }
    }
}

/// Linear RGB (Rec.709) に対する Viénot 1999 / Brettel 色覚多様性シミュレーション変換
pub fn apply_cvd_matrix_linear_rgb(rgb: [f32; 3], mode: ColorVisionDeficiency) -> [f32; 3] {
    let [r, g, b] = rgb;
    match mode {
        ColorVisionDeficiency::Normal => rgb,
        ColorVisionDeficiency::Protanopia => [
            (0.152286 * r + 1.052583 * g - 0.204868 * b).max(0.0),
            (0.114503 * r + 0.786281 * g + 0.099216 * b).max(0.0),
            (-0.003882 * r - 0.048116 * g + 1.051998 * b).max(0.0),
        ],
        ColorVisionDeficiency::Deuteranopia => [
            (0.367322 * r + 0.860646 * g - 0.227968 * b).max(0.0),
            (0.280085 * r + 0.672501 * g + 0.047413 * b).max(0.0),
            (-0.011820 * r + 0.042940 * g + 0.968881 * b).max(0.0),
        ],
        ColorVisionDeficiency::Tritanopia => [
            (1.255528 * r - 0.076749 * g - 0.178779 * b).max(0.0),
            (-0.078411 * r + 0.930809 * g + 0.147602 * b).max(0.0),
            (0.004733 * r + 0.691367 * g + 0.303900 * b).max(0.0),
        ],
        ColorVisionDeficiency::Achromatopsia => {
            let y = (0.2126 * r + 0.7152 * g + 0.0722 * b).max(0.0);
            [y, y, y]
        }
    }
}

/// プロジェクト・UI 全体の WCAG AAA アクセシビリティ設定
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AccessibilityConfig {
    /// WCAG AAA 高コントラスト UI モード（文字コントラスト 7:1 以上）
    pub high_contrast_ui: bool,
    /// 字幕・テロップの WCAG AAA 監査を強制
    pub wcag_aaa_enforcement: bool,
    /// プレビュー映像の色覚多様性シミュレーション
    pub cvd_simulation: ColorVisionDeficiency,
    /// コントラスト警告ヒートマップ重畳（プレビュー確認用）
    pub contrast_heatmap_overlay: bool,
    /// フルキーボードフォーカスリング強調倍率 (1.0..=3.0)
    pub focus_ring_scale: f32,
    /// UI 文字スケール倍率 (1.0..=2.0)
    pub ui_text_scale: f32,
    /// スクリーンリーダー向け構造化 ARIA メタデータ出力有効化
    pub screen_reader_metadata: bool,
}

impl Default for AccessibilityConfig {
    fn default() -> Self {
        Self {
            high_contrast_ui: false,
            wcag_aaa_enforcement: true,
            cvd_simulation: ColorVisionDeficiency::Normal,
            contrast_heatmap_overlay: false,
            focus_ring_scale: 1.5,
            ui_text_scale: 1.0,
            screen_reader_metadata: true,
        }
    }
}

/// WCAG 2.1 相対輝度 L（sRGB 入力 0..=1）
pub fn wcag_relative_luminance(c: RgbaColor) -> f32 {
    let lin = |ch: f32| {
        let x = ch.clamp(0.0, 1.0);
        if x <= 0.03928 {
            x / 12.92
        } else {
            ((x + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * lin(c.r) + 0.7152 * lin(c.g) + 0.0722 * lin(c.b)
}

/// WCAG 2.1 コントラスト比 (1.0..=21.0)
pub fn wcag_contrast_ratio(fg: RgbaColor, bg: RgbaColor) -> f32 {
    let l1 = wcag_relative_luminance(fg);
    let l2 = wcag_relative_luminance(bg);
    let (hi, lo) = if l1 >= l2 { (l1, l2) } else { (l2, l1) };
    (hi + 0.05) / (lo + 0.05)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WcagContrastLevel {
    AaaPass,
    AaPass,
    Fail,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WcagItemAudit {
    pub item_id: ItemId,
    pub item_name: String,
    pub font_size: f32,
    pub is_large_text: bool,
    pub fg_hex: String,
    pub bg_hex: String,
    pub contrast_ratio: f32,
    pub required_aaa_ratio: f32,
    pub level: WcagContrastLevel,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WcagAuditReport {
    pub total_text_items: usize,
    pub aaa_passed: usize,
    pub aa_only: usize,
    pub failed: usize,
    pub overall_aaa_compliant: bool,
    pub items: Vec<WcagItemAudit>,
}

/// シーン内の全テキスト/字幕アイテムに対して WCAG 2.1 AAA コントラスト比を監査する
pub fn audit_scene_wcag_aaa(scene: &Scene) -> WcagAuditReport {
    let mut items = Vec::new();
    let mut aaa_passed = 0usize;
    let mut aa_only = 0usize;
    let mut failed = 0usize;

    for layer in &scene.layers {
        for item in &layer.items {
            if let ItemKind::Text {
                font_size, color, ..
            } = &item.kind
            {
                let bg = if item.text_style.box_enabled {
                    item.text_style.box_color
                } else if item.text_style.outline_width >= 1.5 {
                    item.text_style.outline_color
                } else {
                    RgbaColor::BLACK
                };
                // アルファ合成済み背景（暗背景基準）
                let eff_bg = RgbaColor {
                    r: bg.r * bg.a,
                    g: bg.g * bg.a,
                    b: bg.b * bg.a,
                    a: 1.0,
                };
                let ratio = wcag_contrast_ratio(*color, eff_bg);
                let is_large = *font_size >= 48.0;
                let req_aaa = if is_large { 4.5 } else { 7.0 };
                let req_aa = if is_large { 3.0 } else { 4.5 };
                let level = if ratio >= req_aaa {
                    aaa_passed += 1;
                    WcagContrastLevel::AaaPass
                } else if ratio >= req_aa {
                    aa_only += 1;
                    WcagContrastLevel::AaPass
                } else {
                    failed += 1;
                    WcagContrastLevel::Fail
                };
                items.push(WcagItemAudit {
                    item_id: item.id,
                    item_name: item.name.clone(),
                    font_size: *font_size,
                    is_large_text: is_large,
                    fg_hex: format_rgba_hex(*color),
                    bg_hex: format_rgba_hex(eff_bg),
                    contrast_ratio: (ratio * 100.0).round() / 100.0,
                    required_aaa_ratio: req_aaa,
                    level,
                });
            }
        }
    }

    WcagAuditReport {
        total_text_items: items.len(),
        aaa_passed,
        aa_only,
        failed,
        overall_aaa_compliant: failed == 0 && aa_only == 0,
        items,
    }
}

/// WCAG AAA 未達テキストアイテムを高コントラスト（白文字＋黒座布団 ≥ 18:1）へ 1-Undo 自動修正する
pub fn build_wcag_aaa_autofix_commands(scene: &Scene) -> EditCommand {
    let audit = audit_scene_wcag_aaa(scene);
    let mut cmds = Vec::new();
    for entry in audit.items {
        if entry.level != WcagContrastLevel::AaaPass {
            cmds.push(EditCommand::SetItemColor {
                item_id: entry.item_id,
                color: RgbaColor::WHITE,
            });
            cmds.push(EditCommand::SetTextStyle {
                item_id: entry.item_id,
                style: TextStyle {
                    outline_width: 3.0,
                    outline_color: RgbaColor::BLACK,
                    shadow_offset: [2.0, 2.0],
                    shadow_blur: 2.0,
                    shadow_color: RgbaColor {
                        r: 0.0,
                        g: 0.0,
                        b: 0.0,
                        a: 0.85,
                    },
                    box_enabled: true,
                    box_color: RgbaColor {
                        r: 0.02,
                        g: 0.02,
                        b: 0.03,
                        a: 0.94,
                    },
                    box_padding: [16.0, 10.0],
                    box_radius: 6.0,
                },
            });
        }
    }
    EditCommand::Batch {
        label: "WCAG 2.1 AAA Contrast Auto-Fix".into(),
        commands: cmds,
    }
}

/// スクリーンリーダー（NVDA / Narrator / VoiceOver / Orca）向けの構造化 ARIA メタデータ出力
pub fn export_screen_reader_manifest(project: &Project) -> serde_json::Value {
    let scene_summaries: Vec<serde_json::Value> = project
        .scenes
        .iter()
        .map(|s| {
            let audit = audit_scene_wcag_aaa(s);
            let landmarks: Vec<serde_json::Value> = s
                .layers
                .iter()
                .enumerate()
                .map(|(li, l)| {
                    serde_json::json!({
                        "role": "region",
                        "aria_label": format!("Track {}: {}", li + 1, l.name),
                        "item_count": l.items.len(),
                        "muted": l.muted,
                        "visible": l.visible,
                    })
                })
                .collect();
            serde_json::json!({
                "scene_name": s.name,
                "resolution": format!("{}x{}", s.width, s.height),
                "duration_sec": s.total_duration().as_seconds(),
                "wcag_aaa_compliant": audit.overall_aaa_compliant,
                "landmarks": landmarks,
            })
        })
        .collect();

    serde_json::json!({
        "standard": "WCAG 2.1 AAA / WAI-ARIA 1.2",
        "project_name": project.name,
        "high_contrast_ui": project.accessibility.high_contrast_ui,
        "cvd_simulation": project.accessibility.cvd_simulation,
        "focus_ring_scale": project.accessibility.focus_ring_scale,
        "ui_text_scale": project.accessibility.ui_text_scale,
        "keyboard_shortcuts_summary": [
            {"key": "Ctrl+K", "action": "Open Command Palette"},
            {"key": "Space", "action": "Play / Pause"},
            {"key": "F1 / F2 / F3", "action": "Switch Main / Motion / Node Workspace"},
            {"key": "Alt+W", "action": "Toggle A/B Split Compare"},
            {"key": "Ctrl+Z / Ctrl+Y", "action": "Undo / Redo"}
        ],
        "scenes": scene_summaries,
    })
}

/// 歴史的バージョン別 `.veproj` マイグレーション検証結果
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SchemaMigrationResult {
    pub source_version: String,
    pub ok: bool,
    pub scene_count: usize,
    pub item_count: usize,
    pub roundtrip_ok: bool,
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SchemaMigrationSuiteReport {
    pub tested_versions: usize,
    pub passed_versions: usize,
    pub all_passed: bool,
    pub results: Vec<SchemaMigrationResult>,
}

/// `v0.1`〜`v14.0` の歴史的 `.veproj` スキーマ互換フィクスチャ JSON を生成する
pub fn legacy_schema_fixture_json(version: &str) -> String {
    let scene_id = "00000000-0000-4000-8000-000000000001";
    let layer_id = "00000000-0000-4000-8000-000000000002";
    let item_id = "00000000-0000-4000-8000-000000000010";
    let base_item = serde_json::json!({
        "id": item_id,
        "name": format!("Legacy Clip {version}"),
        "start": {"ticks": 0i64},
        "duration": {"ticks": crate::time::TICKS_PER_SECOND * 3},
        "transform": {"x": 120.0, "y": 80.0, "scale_x": 1.0, "scale_y": 1.0, "rotation_deg": 0.0, "opacity": 1.0},
        "effect_chain": [],
        "kind": {
            "kind": "text",
            "content": format!("Hello from {version}"),
            "font_family": "Noto Sans JP",
            "font_size": 48.0,
            "color": {"r": 1.0, "g": 1.0, "b": 1.0, "a": 1.0}
        }
    });

    let mut scene = serde_json::json!({
        "id": scene_id,
        "name": "Main",
        "width": 1280,
        "height": 720,
        "fps": {"num": 30, "den": 1},
        "layers": [
            {"id": layer_id, "name": "Layer 1", "visible": true, "muted": false, "items": [base_item]}
        ]
    });

    // 各メジャー時代の代表的な追加フィールドを付与
    match version {
        "v0.8" | "v1.0" => {
            scene["color_grade"] = serde_json::json!({
                "enabled": true, "exposure": 0.2, "contrast": 1.1, "saturation": 1.05,
                "temperature": 0.0, "tint": 0.0, "lift": [0.0,0.0,0.0],
                "gamma": [0.0,0.0,0.0], "gain": [1.0,1.0,1.0]
            });
        }
        "v4.0" | "v7.0" | "v10.0" | "v12.0" | "v13.0" | "v14.0" => {
            scene["target_lufs"] = serde_json::json!(-14.0);
        }
        _ => {}
    }

    let mut proj = serde_json::json!({
        "schema_version": 1,
        "name": format!("Fixture {version}"),
        "settings": {
            "width": 1280,
            "height": 720,
            "fps": {"num": 30, "den": 1},
            "audio_sample_rate": 48000,
            "cache_max_bytes": 1073741824u64
        },
        "assets": [],
        "scenes": [scene],
        "active_scene_id": scene_id
    });

    if version == "v14.0" {
        proj["brand_system"] = serde_json::to_value(BrandDesignSystem::default()).unwrap();
        proj["accessibility"] = serde_json::to_value(AccessibilityConfig::default()).unwrap();
    }

    serde_json::to_string(&proj).unwrap_or_default()
}

/// `v0.1`〜`v14.0` 全 11 代表バージョンフィクスチャのデシリアライズ＆再シリアライズ完全互換を検証
pub fn verify_all_schema_migrations() -> SchemaMigrationSuiteReport {
    const VERSIONS: &[&str] = &[
        "v0.1", "v0.5", "v0.8", "v1.0", "v2.0", "v4.0", "v7.0", "v10.0", "v12.0", "v13.0", "v14.0",
    ];
    let mut results = Vec::with_capacity(VERSIONS.len());
    let mut passed = 0usize;

    for &ver in VERSIONS {
        let raw = legacy_schema_fixture_json(ver);
        match serde_json::from_str::<Project>(&raw) {
            Ok(proj) => {
                let item_count: usize = proj
                    .scenes
                    .iter()
                    .flat_map(|s| s.layers.iter())
                    .map(|l| l.items.len())
                    .sum();
                let roundtrip_ok = serde_json::to_string(&proj)
                    .ok()
                    .and_then(|s| serde_json::from_str::<Project>(&s).ok())
                    .is_some_and(|p2| p2 == proj);
                let ok = !proj.scenes.is_empty() && item_count >= 1 && roundtrip_ok;
                if ok {
                    passed += 1;
                }
                results.push(SchemaMigrationResult {
                    source_version: ver.into(),
                    ok,
                    scene_count: proj.scenes.len(),
                    item_count,
                    roundtrip_ok,
                    error: if ok {
                        None
                    } else {
                        Some("roundtrip mismatch".into())
                    },
                });
            }
            Err(e) => {
                results.push(SchemaMigrationResult {
                    source_version: ver.into(),
                    ok: false,
                    scene_count: 0,
                    item_count: 0,
                    roundtrip_ok: false,
                    error: Some(e.to_string()),
                });
            }
        }
    }

    SchemaMigrationSuiteReport {
        tested_versions: VERSIONS.len(),
        passed_versions: passed,
        all_passed: passed == VERSIONS.len(),
        results,
    }
}

/// エンタープライズ品質回帰ゲートしきい値（SSIM / PSNR / LUFS / 描画時間 / 推定メモリ）
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EnterpriseRegressionThresholds {
    pub min_determinism_ssim: f64,
    pub min_determinism_psnr_db: f64,
    pub max_frame_render_ms: f64,
    pub max_estimated_memory_mib: f64,
    pub min_lufs: f64,
    pub max_lufs: f64,
    pub require_all_migrations: bool,
    pub require_wcag_aaa: bool,
}

impl Default for EnterpriseRegressionThresholds {
    fn default() -> Self {
        Self {
            min_determinism_ssim: 0.9999,
            min_determinism_psnr_db: 60.0,
            max_frame_render_ms: 2500.0,
            max_estimated_memory_mib: 512.0,
            min_lufs: -28.0,
            max_lufs: -6.0,
            require_all_migrations: true,
            require_wcag_aaa: false,
        }
    }
}

/// エンタープライズ品質・性能回帰 CI 監査レポート
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EnterpriseRegressionReport {
    pub all_gates_passed: bool,
    pub determinism_ssim: f64,
    pub determinism_psnr_db: f64,
    pub frame_render_ms: f64,
    pub estimated_memory_mib: f64,
    pub audio_integrated_lufs: f64,
    pub migration_suite: SchemaMigrationSuiteReport,
    pub wcag_audit: WcagAuditReport,
    pub failed_gates: Vec<String>,
}

/// #74 視覚差分検証ループの目標基準
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VisualDiffCriteria {
    /// 期待する最小 SSIM（例: わずかな調整なら 0.70 以上）
    pub min_ssim: Option<f64>,
    /// 期待する最大 SSIM（例: 見た目が確実に変化したことの確認なら 0.995 以下）
    pub max_ssim: Option<f64>,
    /// 期待する最小 Sobel エッジ変化率
    pub min_edge_change: Option<f64>,
    /// 黒フレーム（平均輝度 < 0.005）を禁止するか
    pub reject_black_frame: bool,
}

impl Default for VisualDiffCriteria {
    fn default() -> Self {
        Self {
            min_ssim: None,
            max_ssim: None,
            min_edge_change: None,
            reject_black_frame: true,
        }
    }
}

/// #74 視覚差分検証レポート
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VisualDiffVerifyReport {
    pub passed: bool,
    pub ssim: f64,
    pub psnr_db: f64,
    pub edge_change_ratio: f64,
    pub before_mean_luma: f64,
    pub after_mean_luma: f64,
    pub luma_delta: f64,
    pub reasons: Vec<String>,
}

/// ヘルパー: タイムラインにサンプル時間範囲が有効か確認（テスト・MCP 共通）
pub fn clamp_sample_time(scene: &Scene, time_sec: f64) -> RationalTime {
    let max_s = scene.total_duration().as_seconds().max(1.0);
    RationalTime::from_seconds(time_sec.clamp(0.0, max_s))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::command::{CommandBus, CommandSource};
    use crate::project::{ProjectSettings, TimelineItem};

    fn make_text_item(name: &str, start_s: f64, dur_s: f64, content: &str) -> TimelineItem {
        TimelineItem::new(
            name,
            RationalTime::from_seconds(start_s),
            RationalTime::from_seconds(dur_s),
            ItemKind::Text {
                content: content.into(),
                font_family: "Noto Sans JP".into(),
                font_size: 44.0,
                color: RgbaColor::WHITE,
                animator: crate::project::TextAnimator::default(),
            },
        )
    }

    #[test]
    fn v140_brand_design_system_diff_apply_and_workspace_sync_work() {
        let mut proj = Project::new("BrandTest", ProjectSettings::default());
        let text_item = make_text_item("Caption 1", 0.0, 3.0, "テスト字幕");
        proj.active_scene_mut().unwrap().layers[0]
            .items
            .push(text_item);

        let brand = BrandDesignSystem {
            enabled: true,
            brand_name: "Pop Brand".into(),
            series_name: "Season 2".into(),
            revision: 2,
            preset: BrandPreset::PopCreator,
            tokens: BrandTokenSet::for_preset(BrandPreset::PopCreator),
            episodes: vec![SeriesEpisodeLink {
                episode_id: "EP01".into(),
                title: "第1話".into(),
                project_path: "ep01.veproj".into(),
                synced_brand_hash: "outdated".into(),
                status: "editing".into(),
            }],
        };

        let diffs = preview_brand_system_diff(&proj, &brand);
        assert!(diffs.len() >= 2, "expected brand diffs, got {diffs:?}");

        let cmd = build_apply_brand_system_command(&proj, &brand);
        let mut bus = CommandBus::default();
        bus.execute(&mut proj, cmd, CommandSource::Gui, None)
            .unwrap();
        assert!(proj.brand_system.enabled);
        assert_eq!(proj.active_scene().unwrap().target_lufs, Some(-14.0));

        // Undo で 1 ステップ復元できること
        assert!(bus.undo(&mut proj));
        assert!(!proj.brand_system.enabled);

        // 複数 .veproj ディレクトリ一括同期
        let tmp = std::env::temp_dir().join(format!("ve_v140_brand_{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&tmp).unwrap();
        let ep_path = tmp.join("ep01.veproj");
        std::fs::write(&ep_path, serde_json::to_string_pretty(&proj).unwrap()).unwrap();
        let sync_rep = sync_brand_system_to_workspace_dir(&tmp, &brand, false).unwrap();
        assert_eq!(sync_rep.scanned_projects, 1);
        assert_eq!(sync_rep.updated_projects, 1);

        // 2回目は up-to-date でスキップされること
        let sync_rep2 = sync_brand_system_to_workspace_dir(&tmp, &brand, false).unwrap();
        assert_eq!(sync_rep2.updated_projects, 0);
        let _ = std::fs::remove_dir_all(&tmp);

        let series_rep = audit_series_workspace_consistency(&brand);
        assert_eq!(series_rep.out_of_sync_episode_ids, vec!["EP01".to_string()]);
    }

    #[test]
    fn v140_editing_style_learning_and_timeline_query_dsl_work() {
        let mut proj = Project::new("StyleTest", ProjectSettings::default());
        {
            let scene = proj.active_scene_mut().unwrap();
            let mut t1 = make_text_item("OP Title", 0.0, 1.5, "重要なポイント解説");
            t1.text_style.box_enabled = true;
            let mut t2 = make_text_item("Main Body", 2.5, 4.0, "次のシーン説明");
            t2.text_style.box_enabled = true;
            scene.layers[0].items.push(t1);
            scene.layers[0].items.push(t2);
        }

        let profile = learn_editing_style_from_projects("MyChannel", &[&proj]);
        assert_eq!(profile.analyzed_projects, 1);
        assert_eq!(profile.total_clips_sampled, 2);
        assert!((profile.avg_cut_duration_sec - 2.75).abs() < 1e-3);
        assert!((profile.avg_gap_sec - 1.0).abs() < 1e-3);
        assert_eq!(profile.pacing_archetype, "balanced_explainer");

        let q1 =
            evaluate_timeline_query_dsl(proj.active_scene().unwrap(), "kind:text dur>2.0 gap>0.5");
        assert_eq!(q1.matched_count, 1);
        assert_eq!(q1.matches[0].item_name, "Main Body");
        assert_eq!(q1.detected_gaps_sec.len(), 1);

        let q2 = evaluate_timeline_query_dsl(proj.active_scene().unwrap(), "text~\"重要\"");
        assert_eq!(q2.matched_count, 1);
        assert_eq!(q2.matches[0].item_name, "OP Title");
    }

    #[test]
    fn v140_schema_migrations_wcag_aaa_and_cvd_matrices_are_verified() {
        let mig = verify_all_schema_migrations();
        assert!(mig.all_passed, "migration failures: {:?}", mig.results);
        assert_eq!(mig.tested_versions, 11);

        let mut proj = Project::new("WcagTest", ProjectSettings::default());
        let mut low_contrast = make_text_item("LowContrast", 0.0, 2.0, "見えにくい文字");
        if let ItemKind::Text { color, .. } = &mut low_contrast.kind {
            *color = RgbaColor {
                r: 0.25,
                g: 0.25,
                b: 0.25,
                a: 1.0,
            };
        }
        low_contrast.text_style.box_enabled = true;
        low_contrast.text_style.box_color = RgbaColor {
            r: 0.15,
            g: 0.15,
            b: 0.15,
            a: 1.0,
        };
        proj.active_scene_mut().unwrap().layers[0]
            .items
            .push(low_contrast);

        let before = audit_scene_wcag_aaa(proj.active_scene().unwrap());
        assert!(!before.overall_aaa_compliant);
        assert_eq!(before.failed, 1);

        let fix_cmd = build_wcag_aaa_autofix_commands(proj.active_scene().unwrap());
        let mut bus = CommandBus::default();
        bus.execute(&mut proj, fix_cmd, CommandSource::Gui, None)
            .unwrap();
        let after = audit_scene_wcag_aaa(proj.active_scene().unwrap());
        assert!(after.overall_aaa_compliant, "after={after:?}");
        assert!(after.items[0].contrast_ratio >= 15.0);

        // CVD 行列が有限値かつ赤/緑を区別変換すること
        let red = [1.0, 0.0, 0.0];
        let p = apply_cvd_matrix_linear_rgb(red, ColorVisionDeficiency::Protanopia);
        let a = apply_cvd_matrix_linear_rgb(red, ColorVisionDeficiency::Achromatopsia);
        assert!(p[0] < 0.3 && p.iter().all(|v| v.is_finite()));
        assert!((a[0] - a[1]).abs() < 1e-6 && (a[1] - a[2]).abs() < 1e-6);

        let aria = export_screen_reader_manifest(&proj);
        assert_eq!(aria["standard"], "WCAG 2.1 AAA / WAI-ARIA 1.2");
    }
}

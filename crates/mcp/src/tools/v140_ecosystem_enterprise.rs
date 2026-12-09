//! v14.0「Open Ecosystem, Autonomous Production Studio & Enterprise Scale」(#73〜#76) 内蔵 MCP ツール群
//! （8 ツール / 第 14 ドメイン・全 **120 MCP ツール / 14 ドメイン** 達成！）:
//! 1. `manage_brand_design_system` (#73): ブランドデザイントークン管理・差分プレビュー・1-Undo 適用・ディレクトリ一括同期
//! 2. `manage_series_workspace` (#73): マルチプロジェクト・シリーズエピソード管理＆整合性監査
//! 3. `learn_editing_style_profile` (#74): 過去 `.veproj` 群からのオフライン編集クセ統計学習＆1-Undo 反映
//! 4. `query_timeline_dsl` (#74): 構造化・自然言語風タイムラインクエリ DSL 検索＆ギャップ検出
//! 5. `run_visual_diff_verify_loop` (#74): SSIM / PSNR / Sobel エッジ変化率による自律視覚差分検証ループ
//! 6. `manage_wasm_ecosystem_v2` (#75): WASM 音声 DSP / トランジション / ジェネレータ / 宣言的 UI / SHA-256 ＆ SemVer パッケージ管理
//! 7. `run_enterprise_migration_and_regression_gate` (#76): v0.1〜v14.0 マイグレーション保証 ＆ SSIM/LUFS/性能回帰 CI ゲート
//! 8. `configure_accessibility_wcag_aaa` (#76): WCAG 2.1 AAA 監査＆自動修正・色覚多様性シミュレーション・WAI-ARIA メタデータ出力

use super::{Value, json};
use crate::session::EditorSession;
use std::path::Path;
use ve_core::{
    AccessibilityConfig, BrandDesignSystem, BrandPreset, BrandTokenSet, ColorVisionDeficiency,
    CommandSource, EditCommand, EnterpriseRegressionThresholds, FrameRate, Project, RationalTime,
    RgbaColor, SeriesEpisodeLink, audit_scene_wcag_aaa, audit_series_workspace_consistency,
    build_apply_brand_system_command, build_apply_style_profile_commands,
    build_wcag_aaa_autofix_commands, evaluate_timeline_query_dsl, export_screen_reader_manifest,
    learn_editing_style_from_projects, preview_brand_system_diff,
    sync_brand_system_to_workspace_dir, verify_all_schema_migrations,
};
use ve_plugin_api::{
    DeclarativeUiSchema, OfflinePackageManagerV2, PluginPackageManifestV2, WasmAudioDspPlugin,
    WasmTransitionPlugin, build_sample_wasm_audio_gain_clip,
    build_sample_wasm_transition_crossfade, generate_v2_plugin_lower_third_items,
    resolve_package_dependencies,
};
use ve_render::{
    RenderGraph, VisualDiffCriteria, evaluate_visual_diff, run_enterprise_regression_suite,
    validate_all_builtin_wgsl_shaders,
};

pub const DOMAIN_ID: &str = "v140_ecosystem_enterprise";
pub const DOMAIN_LABEL: &str =
    "v14.0 オープン制作エコシステム・スウォーム学習 AI・WASM v2・エンタープライズ品質 (#73〜#76)";

fn ok_json(v: Value) -> Result<Value, String> {
    let text = serde_json::to_string_pretty(&v).unwrap_or_else(|_| v.to_string());
    Ok(json!({ "content": [{ "type": "text", "text": text }] }))
}

fn parse_brand_preset(s: Option<&str>) -> BrandPreset {
    match s.unwrap_or("cyber_tech").to_lowercase().as_str() {
        "editorial_cinema" | "cinema" => BrandPreset::EditorialCinema,
        "pop_creator" | "pop" => BrandPreset::PopCreator,
        "corporate_clean" | "corporate" => BrandPreset::CorporateClean,
        _ => BrandPreset::CyberTech,
    }
}

fn parse_cvd(s: Option<&str>) -> ColorVisionDeficiency {
    match s.unwrap_or("normal").to_lowercase().as_str() {
        "protanopia" | "p" => ColorVisionDeficiency::Protanopia,
        "deuteranopia" | "d" => ColorVisionDeficiency::Deuteranopia,
        "tritanopia" | "t" => ColorVisionDeficiency::Tritanopia,
        "achromatopsia" | "a" | "mono" => ColorVisionDeficiency::Achromatopsia,
        _ => ColorVisionDeficiency::Normal,
    }
}

pub fn definitions() -> Vec<Value> {
    vec![
        // 1. #73 manage_brand_design_system
        json!({
            "name": "manage_brand_design_system",
            "description": "v14.0 #73: ブランドデザインシステム（共有カラー/フォント/テロップ枠/OP・ED/LUFS トークン）の状態確認・プリセット切替・差分プレビュー・1-Undo 一括反映・複数 .veproj ディレクトリ一括同期を実行する。",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "action": {
                        "type": "string",
                        "enum": ["inspect", "preview_diff", "apply", "sync_workspace_dir"],
                        "description": "操作種別"
                    },
                    "brand_name": { "type": "string" },
                    "series_name": { "type": "string" },
                    "preset": {
                        "type": "string",
                        "enum": ["cyber_tech", "editorial_cinema", "pop_creator", "corporate_clean"]
                    },
                    "caption_font": { "type": "string" },
                    "caption_font_size": { "type": "number" },
                    "target_lufs": { "type": "number" },
                    "workspace_dir": { "type": "string", "description": "sync_workspace_dir 時の対象ディレクトリ" },
                    "dry_run": { "type": "boolean" }
                },
                "required": ["action"]
            }
        }),
        // 2. #73 manage_series_workspace
        json!({
            "name": "manage_series_workspace",
            "description": "v14.0 #73: マルチプロジェクト・シリーズ制作管理（エピソード登録・削除・ブランド整合性監査・全話同期マーク）。",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "action": {
                        "type": "string",
                        "enum": ["list", "register_episode", "remove_episode", "audit_consistency", "mark_all_synced"]
                    },
                    "series_name": { "type": "string" },
                    "episode_id": { "type": "string" },
                    "title": { "type": "string" },
                    "project_path": { "type": "string" },
                    "status": { "type": "string" }
                },
                "required": ["action"]
            }
        }),
        // 3. #74 learn_editing_style_profile
        json!({
            "name": "learn_editing_style_profile",
            "description": "v14.0 #74: 現プロジェクトおよび任意の過去 .veproj ディレクトリからクリエイター固有の編集クセ（平均カット尺・ギャップ・テロップ頻度・好み色相ヒストグラム）を完全オフライン学習し、1-Undo 適用する。",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "action": {
                        "type": "string",
                        "enum": ["learn", "inspect", "apply"]
                    },
                    "profile_name": { "type": "string" },
                    "corpus_dir": { "type": "string", "description": "追加学習する過去 .veproj 群のディレクトリパス（任意）" }
                },
                "required": ["action"]
            }
        }),
        // 4. #74 query_timeline_dsl
        json!({
            "name": "query_timeline_dsl",
            "description": "v14.0 #74: 構造化・自然言語風タイムラインクエリ DSL（例: 'kind:text dur>2.0 text~\"重要\" gap>0.5'）でアクティブシーンのクリップと空きギャップを高速検索する。",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "query": { "type": "string", "description": "クエリ DSL 文字列" }
                },
                "required": ["query"]
            }
        }),
        // 5. #74 run_visual_diff_verify_loop
        json!({
            "name": "run_visual_diff_verify_loop",
            "description": "v14.0 #74: 指定2時刻（または色覚シミュレーション前後）のフレームを描画し、8×8 ブロック SSIM・PSNR (dB)・Sobel エッジ変化率・黒フレーム検知による自律視覚差分検証を実行する。",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "time_a_sec": { "type": "number", "description": "基準フレーム時刻（秒）" },
                    "time_b_sec": { "type": "number", "description": "比較フレーム時刻（秒）" },
                    "compare_cvd_mode": {
                        "type": "string",
                        "enum": ["normal", "protanopia", "deuteranopia", "tritanopia", "achromatopsia"]
                    },
                    "min_ssim": { "type": "number" },
                    "max_ssim": { "type": "number" },
                    "min_edge_change": { "type": "number" },
                    "reject_black_frame": { "type": "boolean" }
                }
            }
        }),
        // 6. #75 manage_wasm_ecosystem_v2
        json!({
            "name": "manage_wasm_ecosystem_v2",
            "description": "v14.0 #75: プラグインエコシステム v2（宣言的 UI スキーマ・WASM 音声 DSP / トランジション / ジェネレータ実行検証・SemVer 依存解決・SHA-256 署名パッケージ管理）。",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "action": {
                        "type": "string",
                        "enum": [
                            "list_catalog",
                            "resolve_deps",
                            "install_package",
                            "test_audio_dsp_wasm",
                            "test_transition_wasm",
                            "generate_lower_third"
                        ]
                    },
                    "package_id": { "type": "string" },
                    "dest_dir": { "type": "string" },
                    "gain": { "type": "number" },
                    "limit": { "type": "number" },
                    "progress": { "type": "number" },
                    "headline": { "type": "string" }
                },
                "required": ["action"]
            }
        }),
        // 7. #76 run_enterprise_migration_and_regression_gate
        json!({
            "name": "run_enterprise_migration_and_regression_gate",
            "description": "v14.0 #76: v0.1〜v14.0 全スキーママイグレーション互換検証、全 12 本 WGSL Naga 検証、および決定論 SSIM/PSNR・LUFS・描画時間・推定メモリ・WCAG AAA のエンタープライズ回帰 CI ゲートを一括実行する。",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "sample_time_sec": { "type": "number" },
                    "min_determinism_ssim": { "type": "number" },
                    "max_frame_render_ms": { "type": "number" },
                    "require_wcag_aaa": { "type": "boolean" }
                }
            }
        }),
        // 8. #76 configure_accessibility_wcag_aaa
        json!({
            "name": "configure_accessibility_wcag_aaa",
            "description": "v14.0 #76: WCAG 2.1 AAA コントラスト比監査・1-Undo 自動修正・高コントラスト UI / 色覚多様性シミュレーション切替・WAI-ARIA スクリーンリーダーマニフェスト出力を実行する。",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "action": {
                        "type": "string",
                        "enum": ["audit", "autofix", "configure", "export_aria_manifest"]
                    },
                    "high_contrast_ui": { "type": "boolean" },
                    "wcag_aaa_enforcement": { "type": "boolean" },
                    "cvd_simulation": {
                        "type": "string",
                        "enum": ["normal", "protanopia", "deuteranopia", "tritanopia", "achromatopsia"]
                    },
                    "contrast_heatmap_overlay": { "type": "boolean" },
                    "focus_ring_scale": { "type": "number" },
                    "ui_text_scale": { "type": "number" }
                },
                "required": ["action"]
            }
        }),
    ]
}

pub fn try_call(
    session: &mut EditorSession,
    _fps: FrameRate,
    name: &str,
    args: &Value,
) -> Option<Result<Value, String>> {
    match name {
        "manage_brand_design_system" => Some(handle_brand_design_system(session, args)),
        "manage_series_workspace" => Some(handle_series_workspace(session, args)),
        "learn_editing_style_profile" => Some(handle_learn_style(session, args)),
        "query_timeline_dsl" => Some(handle_query_timeline_dsl(session, args)),
        "run_visual_diff_verify_loop" => Some(handle_visual_diff_loop(session, args)),
        "manage_wasm_ecosystem_v2" => Some(handle_wasm_ecosystem_v2(session, args)),
        "run_enterprise_migration_and_regression_gate" => {
            Some(handle_enterprise_gate(session, args))
        }
        "configure_accessibility_wcag_aaa" => Some(handle_accessibility_wcag(session, args)),
        _ => None,
    }
}

fn build_brand_from_args(current: &BrandDesignSystem, args: &Value) -> BrandDesignSystem {
    let mut brand = current.clone();
    if let Some(p_str) = args.get("preset").and_then(Value::as_str) {
        let preset = parse_brand_preset(Some(p_str));
        brand.preset = preset;
        brand.tokens = BrandTokenSet::for_preset(preset);
    }
    if let Some(bn) = args.get("brand_name").and_then(Value::as_str) {
        brand.brand_name = bn.to_string();
    }
    if let Some(sn) = args.get("series_name").and_then(Value::as_str) {
        brand.series_name = sn.to_string();
    }
    if let Some(font) = args.get("caption_font").and_then(Value::as_str) {
        brand.tokens.caption_font = font.to_string();
    }
    if let Some(sz) = args.get("caption_font_size").and_then(Value::as_f64) {
        brand.tokens.caption_font_size = (sz as f32).clamp(12.0, 200.0);
    }
    if let Some(lufs) = args.get("target_lufs").and_then(Value::as_f64) {
        brand.tokens.target_lufs = (lufs as f32).clamp(-36.0, -6.0);
    }
    brand.revision = brand.revision.saturating_add(1);
    brand
}

fn handle_brand_design_system(session: &mut EditorSession, args: &Value) -> Result<Value, String> {
    let action = args
        .get("action")
        .and_then(Value::as_str)
        .unwrap_or("inspect");
    match action {
        "inspect" => ok_json(json!({
            "brand_system": session.project.brand_system,
            "token_fingerprint": session.project.brand_system.tokens.token_fingerprint(),
            "available_presets": BrandPreset::ALL,
        })),
        "preview_diff" => {
            let candidate = build_brand_from_args(&session.project.brand_system, args);
            let diffs = preview_brand_system_diff(&session.project, &candidate);
            ok_json(json!({
                "brand_name": candidate.brand_name,
                "token_fingerprint": candidate.tokens.token_fingerprint(),
                "diff_count": diffs.len(),
                "diffs": diffs,
            }))
        }
        "apply" => {
            let candidate = build_brand_from_args(&session.project.brand_system, args);
            let diffs = preview_brand_system_diff(&session.project, &candidate);
            let cmd = build_apply_brand_system_command(&session.project, &candidate);
            session
                .bus
                .execute(&mut session.project, cmd, CommandSource::Mcp, None)
                .map_err(|e| e.to_string())?;
            ok_json(json!({
                "applied": true,
                "brand_name": session.project.brand_system.brand_name,
                "token_fingerprint": session.project.brand_system.tokens.token_fingerprint(),
                "applied_diffs": diffs.len(),
                "undoable": true,
            }))
        }
        "sync_workspace_dir" => {
            let dir_str = args
                .get("workspace_dir")
                .and_then(Value::as_str)
                .ok_or("missing 'workspace_dir'")?;
            let dry_run = args
                .get("dry_run")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            let candidate = build_brand_from_args(&session.project.brand_system, args);
            let report =
                sync_brand_system_to_workspace_dir(Path::new(dir_str), &candidate, dry_run)?;
            ok_json(json!({
                "dry_run": dry_run,
                "report": report,
            }))
        }
        other => Err(format!("unsupported action '{other}'")),
    }
}

fn handle_series_workspace(session: &mut EditorSession, args: &Value) -> Result<Value, String> {
    let action = args.get("action").and_then(Value::as_str).unwrap_or("list");
    let mut brand = session.project.brand_system.clone();
    if let Some(sn) = args.get("series_name").and_then(Value::as_str) {
        brand.series_name = sn.to_string();
    }

    match action {
        "list" => ok_json(json!({
            "series_name": brand.series_name,
            "episode_count": brand.episodes.len(),
            "episodes": brand.episodes,
        })),
        "register_episode" => {
            let ep_id = args
                .get("episode_id")
                .and_then(Value::as_str)
                .unwrap_or("EP01")
                .to_string();
            let title = args
                .get("title")
                .and_then(Value::as_str)
                .unwrap_or("Untitled Episode")
                .to_string();
            let path = args
                .get("project_path")
                .and_then(Value::as_str)
                .unwrap_or("episode.veproj")
                .to_string();
            let status = args
                .get("status")
                .and_then(Value::as_str)
                .unwrap_or("in_progress")
                .to_string();
            brand.episodes.retain(|e| e.episode_id != ep_id);
            brand.episodes.push(SeriesEpisodeLink {
                episode_id: ep_id,
                title,
                project_path: path,
                synced_brand_hash: brand.tokens.token_fingerprint(),
                status,
            });
            session
                .bus
                .execute(
                    &mut session.project,
                    EditCommand::SetBrandDesignSystem {
                        brand_system: brand.clone(),
                    },
                    CommandSource::Mcp,
                    None,
                )
                .map_err(|e| e.to_string())?;
            ok_json(json!({
                "registered": true,
                "episode_count": brand.episodes.len(),
                "episodes": brand.episodes,
            }))
        }
        "remove_episode" => {
            let ep_id = args
                .get("episode_id")
                .and_then(Value::as_str)
                .ok_or("missing 'episode_id'")?;
            let before = brand.episodes.len();
            brand.episodes.retain(|e| e.episode_id != ep_id);
            session
                .bus
                .execute(
                    &mut session.project,
                    EditCommand::SetBrandDesignSystem {
                        brand_system: brand.clone(),
                    },
                    CommandSource::Mcp,
                    None,
                )
                .map_err(|e| e.to_string())?;
            ok_json(json!({
                "removed": before != brand.episodes.len(),
                "episode_count": brand.episodes.len(),
            }))
        }
        "audit_consistency" => {
            let report = audit_series_workspace_consistency(&brand);
            ok_json(json!({ "report": report }))
        }
        "mark_all_synced" => {
            let hash = brand.tokens.token_fingerprint();
            for ep in &mut brand.episodes {
                ep.synced_brand_hash = hash.clone();
            }
            session
                .bus
                .execute(
                    &mut session.project,
                    EditCommand::SetBrandDesignSystem {
                        brand_system: brand.clone(),
                    },
                    CommandSource::Mcp,
                    None,
                )
                .map_err(|e| e.to_string())?;
            ok_json(json!({
                "synced_hash": hash,
                "episode_count": brand.episodes.len(),
            }))
        }
        other => Err(format!("unsupported action '{other}'")),
    }
}

fn handle_learn_style(session: &mut EditorSession, args: &Value) -> Result<Value, String> {
    let action = args
        .get("action")
        .and_then(Value::as_str)
        .unwrap_or("learn");
    match action {
        "inspect" => ok_json(json!({ "style_profile": session.project.style_profile })),
        "learn" => {
            let profile_name = args
                .get("profile_name")
                .and_then(Value::as_str)
                .unwrap_or("Learned Creator Style");
            let mut extra_projects: Vec<Project> = Vec::new();
            if let Some(dir_str) = args.get("corpus_dir").and_then(Value::as_str)
                && let Ok(entries) = std::fs::read_dir(dir_str)
            {
                for entry in entries.flatten() {
                    let p = entry.path();
                    if p.is_file()
                        && p.extension().and_then(|e| e.to_str()) == Some("veproj")
                        && let Ok(raw) = std::fs::read_to_string(&p)
                        && let Ok(parsed) = serde_json::from_str::<Project>(&raw)
                    {
                        extra_projects.push(parsed);
                    }
                }
            }
            let mut refs: Vec<&Project> = vec![&session.project];
            for ep in &extra_projects {
                refs.push(ep);
            }
            let profile = learn_editing_style_from_projects(profile_name, &refs);
            session
                .bus
                .execute(
                    &mut session.project,
                    EditCommand::SetEditingStyleProfile {
                        profile: profile.clone(),
                    },
                    CommandSource::Mcp,
                    None,
                )
                .map_err(|e| e.to_string())?;
            ok_json(json!({
                "learned": true,
                "extra_corpus_projects": extra_projects.len(),
                "style_profile": profile,
            }))
        }
        "apply" => {
            let profile = session.project.style_profile.clone();
            let cmd = build_apply_style_profile_commands(&session.project, &profile);
            session
                .bus
                .execute(&mut session.project, cmd, CommandSource::Mcp, None)
                .map_err(|e| e.to_string())?;
            ok_json(json!({
                "applied": true,
                "profile_name": profile.profile_name,
                "pacing_archetype": profile.pacing_archetype,
            }))
        }
        other => Err(format!("unsupported action '{other}'")),
    }
}

fn handle_query_timeline_dsl(session: &mut EditorSession, args: &Value) -> Result<Value, String> {
    let query = args.get("query").and_then(Value::as_str).unwrap_or("");
    let scene = session
        .project
        .active_scene()
        .ok_or("no active scene in project")?;
    let result = evaluate_timeline_query_dsl(scene, query);
    ok_json(json!({ "result": result }))
}

fn handle_visual_diff_loop(session: &mut EditorSession, args: &Value) -> Result<Value, String> {
    let ta = args
        .get("time_a_sec")
        .and_then(Value::as_f64)
        .unwrap_or(0.0);
    let tb = args.get("time_b_sec").and_then(Value::as_f64).unwrap_or(ta);
    let cvd_opt = args
        .get("compare_cvd_mode")
        .and_then(Value::as_str)
        .map(|s| parse_cvd(Some(s)));

    let mut graph = RenderGraph::new();
    let img_a = graph
        .render_project_scene(
            &session.project,
            session.project.active_scene_id,
            RationalTime::from_seconds(ta),
            false,
        )
        .ok_or("failed to render frame A")?;

    let img_b = if let Some(cvd) = cvd_opt {
        let mut copy = img_a.clone();
        ve_render::apply_cvd_simulation_pass(&mut copy, cvd, false);
        copy
    } else {
        graph
            .render_project_scene(
                &session.project,
                session.project.active_scene_id,
                RationalTime::from_seconds(tb),
                false,
            )
            .ok_or("failed to render frame B")?
    };

    let criteria = VisualDiffCriteria {
        min_ssim: args.get("min_ssim").and_then(Value::as_f64),
        max_ssim: args.get("max_ssim").and_then(Value::as_f64),
        min_edge_change: args.get("min_edge_change").and_then(Value::as_f64),
        reject_black_frame: args
            .get("reject_black_frame")
            .and_then(Value::as_bool)
            .unwrap_or(true),
    };
    let report = evaluate_visual_diff(&img_a, &img_b, &criteria);
    ok_json(json!({
        "time_a_sec": ta,
        "time_b_sec": tb,
        "report": report,
    }))
}

fn handle_wasm_ecosystem_v2(session: &mut EditorSession, args: &Value) -> Result<Value, String> {
    let action = args
        .get("action")
        .and_then(Value::as_str)
        .unwrap_or("list_catalog");
    let bundles = OfflinePackageManagerV2::builtin_v2_catalog();
    let catalog: Vec<PluginPackageManifestV2> = bundles.iter().map(|(m, _)| m.clone()).collect();

    match action {
        "list_catalog" => ok_json(json!({
            "package_count": catalog.len(),
            "packages": catalog,
        })),
        "resolve_deps" => {
            let pkg_id = args
                .get("package_id")
                .and_then(Value::as_str)
                .unwrap_or("org.ve.wasm.transition-dissolve");
            let plan = resolve_package_dependencies(pkg_id, &catalog)?;
            ok_json(json!({
                "target_package": pkg_id,
                "plan": plan,
            }))
        }
        "install_package" => {
            let pkg_id = args
                .get("package_id")
                .and_then(Value::as_str)
                .unwrap_or("org.ve.wasm.audio-saturator");
            let (manifest, bytes) = bundles
                .iter()
                .find(|(m, _)| m.package_id == pkg_id)
                .ok_or_else(|| format!("unknown v2 package_id '{pkg_id}'"))?;
            let dest = args.get("dest_dir").and_then(Value::as_str).map(Path::new);
            let mut mgr = OfflinePackageManagerV2::default();
            let plan = mgr.verify_and_install(manifest.clone(), bytes, &catalog, dest)?;
            ok_json(json!({
                "installed": true,
                "package_id": manifest.package_id,
                "sha256_verified": true,
                "plan": plan,
                "lockfile_preview": mgr.export_lockfile_json(),
            }))
        }
        "test_audio_dsp_wasm" => {
            let gain = args.get("gain").and_then(Value::as_f64).unwrap_or(1.8) as f32;
            let limit = args.get("limit").and_then(Value::as_f64).unwrap_or(0.6) as f32;
            let wasm = build_sample_wasm_audio_gain_clip();
            let dsp = WasmAudioDspPlugin::from_bytes(
                "org.ve.wasm.audio-saturator",
                "WASM Audio Soft-Clip Saturator",
                &wasm,
                DeclarativeUiSchema::default(),
            )
            .map_err(|e| e.to_string())?;
            let mut samples = vec![0.1_f32, 0.45, -0.45, 0.8, -0.8, 0.0];
            dsp.process_pcm_f32(&mut samples, gain, limit)
                .map_err(|e| e.to_string())?;
            ok_json(json!({
                "sandbox_executed": true,
                "gain": gain,
                "limit": limit,
                "processed_samples": samples,
            }))
        }
        "test_transition_wasm" => {
            let progress = args.get("progress").and_then(Value::as_f64).unwrap_or(0.5) as f32;
            let wasm = build_sample_wasm_transition_crossfade();
            let tr = WasmTransitionPlugin::from_bytes(
                "org.ve.wasm.transition-dissolve",
                "WASM Linear Cross-Dissolve Transition",
                &wasm,
                DeclarativeUiSchema::default(),
            )
            .map_err(|e| e.to_string())?;
            let mut frame_a = vec![[1.0_f32, 0.0, 0.0, 1.0]; 16];
            let frame_b = vec![[0.0_f32, 0.0, 1.0, 1.0]; 16];
            tr.process_transition_rgba(&mut frame_a, &frame_b, progress)
                .map_err(|e| e.to_string())?;
            ok_json(json!({
                "sandbox_executed": true,
                "progress": progress,
                "sample_output_pixel": frame_a[0],
            }))
        }
        "generate_lower_third" => {
            let headline = args
                .get("headline")
                .and_then(Value::as_str)
                .unwrap_or("WASM Ecosystem v2 Banner");
            let items = generate_v2_plugin_lower_third_items(
                headline,
                RgbaColor {
                    r: 0.14,
                    g: 0.48,
                    b: 0.92,
                    a: 0.92,
                },
                RationalTime::ZERO,
                RationalTime::from_seconds(3.5),
            );
            let cmds: Vec<EditCommand> = items
                .into_iter()
                .enumerate()
                .map(|(i, item)| EditCommand::AddObject {
                    layer_index: i.min(1),
                    item,
                })
                .collect();
            let added = cmds.len();
            session
                .bus
                .execute(
                    &mut session.project,
                    EditCommand::Batch {
                        label: "WASM v2 Generator Lower-Third".into(),
                        commands: cmds,
                    },
                    CommandSource::Mcp,
                    None,
                )
                .map_err(|e| e.to_string())?;
            ok_json(json!({
                "generated": true,
                "added_items": added,
                "headline": headline,
            }))
        }
        other => Err(format!("unsupported action '{other}'")),
    }
}

fn handle_enterprise_gate(session: &mut EditorSession, args: &Value) -> Result<Value, String> {
    let t_sec = args
        .get("sample_time_sec")
        .and_then(Value::as_f64)
        .unwrap_or(0.5);
    let mut thresholds = EnterpriseRegressionThresholds::default();
    if let Some(s) = args.get("min_determinism_ssim").and_then(Value::as_f64) {
        thresholds.min_determinism_ssim = s;
    }
    if let Some(ms) = args.get("max_frame_render_ms").and_then(Value::as_f64) {
        thresholds.max_frame_render_ms = ms;
    }
    if let Some(w) = args.get("require_wcag_aaa").and_then(Value::as_bool) {
        thresholds.require_wcag_aaa = w;
    }

    let report = run_enterprise_regression_suite(
        &session.project,
        RationalTime::from_seconds(t_sec),
        &thresholds,
    );
    let wgsl = validate_all_builtin_wgsl_shaders();
    let migration_direct = verify_all_schema_migrations();
    ok_json(json!({
        "version": "24.0.0",
        "roadmap_completed": "116/124",
        "builtin_wgsl_shader_count": wgsl.len(),
        "all_wgsl_valid": wgsl.iter().all(|w| w.valid),
        "schema_migrations_passed": migration_direct.passed_versions,
        "schema_migrations_total": migration_direct.tested_versions,
        "regression_report": report,
    }))
}

fn handle_accessibility_wcag(session: &mut EditorSession, args: &Value) -> Result<Value, String> {
    let action = args
        .get("action")
        .and_then(Value::as_str)
        .unwrap_or("audit");
    match action {
        "audit" => {
            let scene = session.project.active_scene().ok_or("no active scene")?;
            let report = audit_scene_wcag_aaa(scene);
            ok_json(json!({
                "accessibility": session.project.accessibility,
                "wcag_audit": report,
            }))
        }
        "autofix" => {
            let scene = session.project.active_scene().ok_or("no active scene")?;
            let before = audit_scene_wcag_aaa(scene);
            let cmd = build_wcag_aaa_autofix_commands(scene);
            session
                .bus
                .execute(&mut session.project, cmd, CommandSource::Mcp, None)
                .map_err(|e| e.to_string())?;
            let after = audit_scene_wcag_aaa(session.project.active_scene().unwrap());
            ok_json(json!({
                "fixed": true,
                "before_failed": before.failed + before.aa_only,
                "after_compliant": after.overall_aaa_compliant,
                "after_audit": after,
            }))
        }
        "configure" => {
            let mut cfg: AccessibilityConfig = session.project.accessibility.clone();
            if let Some(v) = args.get("high_contrast_ui").and_then(Value::as_bool) {
                cfg.high_contrast_ui = v;
            }
            if let Some(v) = args.get("wcag_aaa_enforcement").and_then(Value::as_bool) {
                cfg.wcag_aaa_enforcement = v;
            }
            if let Some(s) = args.get("cvd_simulation").and_then(Value::as_str) {
                cfg.cvd_simulation = parse_cvd(Some(s));
            }
            if let Some(v) = args
                .get("contrast_heatmap_overlay")
                .and_then(Value::as_bool)
            {
                cfg.contrast_heatmap_overlay = v;
            }
            if let Some(v) = args.get("focus_ring_scale").and_then(Value::as_f64) {
                cfg.focus_ring_scale = v as f32;
            }
            if let Some(v) = args.get("ui_text_scale").and_then(Value::as_f64) {
                cfg.ui_text_scale = v as f32;
            }
            session
                .bus
                .execute(
                    &mut session.project,
                    EditCommand::SetAccessibilityConfig {
                        accessibility: cfg.clone(),
                    },
                    CommandSource::Mcp,
                    None,
                )
                .map_err(|e| e.to_string())?;
            ok_json(json!({
                "configured": true,
                "accessibility": session.project.accessibility,
            }))
        }
        "export_aria_manifest" => {
            let manifest = export_screen_reader_manifest(&session.project);
            ok_json(manifest)
        }
        other => Err(format!("unsupported action '{other}'")),
    }
}

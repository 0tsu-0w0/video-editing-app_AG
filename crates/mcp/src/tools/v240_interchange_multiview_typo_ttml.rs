//! v24.0「Pro Interchange 2.0, Motion Design Physics & Live Multi-View Wall」（#113〜#116）MCP 第 24 ドメイン
//!
//! 4 ツール（累計 160 MCP ツール / 24 ドメイン・ロードマップ 116/124 完了）:
//! 1. `roundtrip_alembic_fbx_ascii_scene` (#113)
//! 2. `configure_multiview_monitoring_wall` (#114)
//! 3. `simulate_typography_physics_motion` (#115)
//! 4. `roundtrip_broadcast_ebuttd_imsc_subtitles` (#116)

use crate::EditorSession;
use serde_json::{Value, json};
use ve_core::{
    BroadcastSubtitleStandard, CommandSource, EditCommand, FrameRate, Interchange3DFormat,
    MultiviewGridLayout, TypographyPhysicsMode, evaluate_multiview_wall_layout,
    simulate_typography_physics_glyphs, verify_broadcast_subtitle_roundtrip,
    verify_interchange_3d_roundtrip,
};
use ve_render::{MULTIVIEW_WALL_V240_WGSL, validate_all_builtin_wgsl_shaders, validate_wgsl};

pub const DOMAIN_ID: &str = "v240_interchange_multiview_typo_ttml";
pub const DOMAIN_LABEL: &str =
    "v24.0 Alembic/FBX ASCII・マルチビュー監視ウォール・タイポ物理・EBU-TT-D/IMSC1.1 (#113〜#116)";

fn ok_json(v: Value) -> Result<Value, String> {
    let text = serde_json::to_string_pretty(&v).unwrap_or_else(|_| v.to_string());
    Ok(json!({ "content": [{ "type": "text", "text": text }] }))
}

fn exec_mcp(guard: &mut EditorSession, cmd: EditCommand) -> Result<(), String> {
    guard
        .bus
        .execute(&mut guard.project, cmd, CommandSource::Mcp, None)
        .map_err(|e| e.to_string())
}

pub fn definitions() -> Vec<Value> {
    vec![
        json!({
            "name": "roundtrip_alembic_fbx_ascii_scene",
            "description": "v24.0 #113: Pure-Rust Alembic / FBX 7.4 ASCII カメラ軌道＆3D メッシュノードをエクスポート＆再パース往復検証しシーンへ反映する。",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "enabled": { "type": "boolean" },
                    "format": { "type": "string", "enum": ["fbx_ascii_74", "alembic_ascii"] },
                    "scene_name": { "type": "string" },
                    "fps": { "type": "number", "minimum": 1.0, "maximum": 240.0 }
                }
            }
        }),
        json!({
            "name": "configure_multiview_monitoring_wall",
            "description": "v24.0 #114: リアルタイムマルチビュー監視ウォール（2x2 / 3x3 / 4x4・赤 PGM / 緑 PVW タリー・音声 VU・UMD）を設定し、第 22 本目 WGSL シェーダーを検証する。",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "enabled": { "type": "boolean" },
                    "layout": { "type": "string", "enum": ["quad_2x2", "nine_3x3", "sixteen_4x4"] },
                    "program_tile_idx": { "type": "integer", "minimum": 0, "maximum": 15 },
                    "preview_tile_idx": { "type": "integer", "minimum": 0, "maximum": 15 },
                    "show_tally_borders": { "type": "boolean" },
                    "show_vu_meters": { "type": "boolean" },
                    "show_umd_labels": { "type": "boolean" }
                }
            }
        }),
        json!({
            "name": "simulate_typography_physics_motion",
            "description": "v24.0 #115: 文字単位の重力バウンス・ばね鎖ウェーブ・流体溶解・3D 螺旋モーフィングをシーンへ適用し、指定時刻の全グリフ物理ステートを返す。",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "enabled": { "type": "boolean" },
                    "mode": {
                        "type": "string",
                        "enum": ["gravity_bounce", "spring_chain_wave", "fluid_dissolve", "helix_morph_3d"]
                    },
                    "text": { "type": "string" },
                    "gravity_m_s2": { "type": "number", "minimum": 0.0, "maximum": 40.0 },
                    "spring_stiffness": { "type": "number", "minimum": 1.0, "maximum": 120.0 },
                    "morph_progress": { "type": "number", "minimum": 0.0, "maximum": 1.0 },
                    "time_sec": { "type": "number", "minimum": 0.0 }
                }
            }
        }),
        json!({
            "name": "roundtrip_broadcast_ebuttd_imsc_subtitles",
            "description": "v24.0 #116: 放送規格サブタイトル EBU-TT-D / W3C IMSC 1.1 Text / TTML2（ルビ＆縦書き対応）XML を往復検証しシーンへ反映する。",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "enabled": { "type": "boolean" },
                    "standard": { "type": "string", "enum": ["ebu_tt_d", "imsc11_text", "ttml2"] },
                    "language_tag": { "type": "string" },
                    "default_vertical_rl": { "type": "boolean" }
                }
            }
        }),
    ]
}

pub fn try_call(
    guard: &mut EditorSession,
    _fps: FrameRate,
    name: &str,
    args: &Value,
) -> Option<Result<Value, String>> {
    match name {
        "roundtrip_alembic_fbx_ascii_scene" => Some(handle_alembic_fbx(args, guard)),
        "configure_multiview_monitoring_wall" => Some(handle_multiview_wall(args, guard)),
        "simulate_typography_physics_motion" => Some(handle_typography_physics(args, guard)),
        "roundtrip_broadcast_ebuttd_imsc_subtitles" => {
            Some(handle_broadcast_subtitles(args, guard))
        }
        _ => None,
    }
}

fn handle_alembic_fbx(args: &Value, guard: &mut EditorSession) -> Result<Value, String> {
    let mut cfg = guard
        .project
        .active_scene()
        .map(|s| s.alembic_fbx_interchange.clone())
        .unwrap_or_default();

    cfg.enabled = args.get("enabled").and_then(Value::as_bool).unwrap_or(true);
    if let Some(f) = args.get("format").and_then(Value::as_str) {
        cfg.format = match f {
            "alembic_ascii" => Interchange3DFormat::AlembicAsciiArchive,
            _ => Interchange3DFormat::FbxAscii74,
        };
    }
    if let Some(sn) = args.get("scene_name").and_then(Value::as_str) {
        cfg.scene_name = sn.to_string();
    }
    if let Some(fps) = args.get("fps").and_then(Value::as_f64) {
        cfg.fps = fps as f32;
    }
    cfg.sanitize();

    exec_mcp(
        guard,
        EditCommand::SetAlembicFbxInterchange {
            alembic_fbx_interchange: cfg.clone(),
        },
    )?;

    let (ascii, report) = verify_interchange_3d_roundtrip(&cfg);
    ok_json(json!({
        "ok": true,
        "roadmap_item": "#113",
        "version": "26.0.0",
        "roadmap_completed": "124/124",
        "roundtrip_report": report,
        "ascii_preview": ascii.lines().take(12).collect::<Vec<_>>().join("\n"),
        "config": cfg
    }))
}

fn handle_multiview_wall(args: &Value, guard: &mut EditorSession) -> Result<Value, String> {
    let mut cfg = guard
        .project
        .active_scene()
        .map(|s| s.multiview_wall.clone())
        .unwrap_or_default();
    let (w, h) = guard
        .project
        .active_scene()
        .map(|s| (s.width, s.height))
        .unwrap_or((1920, 1080));

    cfg.enabled = args.get("enabled").and_then(Value::as_bool).unwrap_or(true);
    if let Some(l) = args.get("layout").and_then(Value::as_str) {
        cfg.layout = match l {
            "nine_3x3" => MultiviewGridLayout::Nine3x3,
            "sixteen_4x4" => MultiviewGridLayout::Sixteen4x4,
            _ => MultiviewGridLayout::Quad2x2,
        };
    }
    if let Some(v) = args.get("program_tile_idx").and_then(Value::as_u64) {
        cfg.program_tile_idx = v as usize;
    }
    if let Some(v) = args.get("preview_tile_idx").and_then(Value::as_u64) {
        cfg.preview_tile_idx = v as usize;
    }
    if let Some(v) = args.get("show_tally_borders").and_then(Value::as_bool) {
        cfg.show_tally_borders = v;
    }
    if let Some(v) = args.get("show_vu_meters").and_then(Value::as_bool) {
        cfg.show_vu_meters = v;
    }
    if let Some(v) = args.get("show_umd_labels").and_then(Value::as_bool) {
        cfg.show_umd_labels = v;
    }
    cfg.sanitize();

    exec_mcp(
        guard,
        EditCommand::SetMultiviewWall {
            multiview_wall: cfg.clone(),
        },
    )?;

    let report = evaluate_multiview_wall_layout(&cfg, w, h);
    let wgsl_22nd_valid = validate_wgsl(MULTIVIEW_WALL_V240_WGSL).is_ok();
    let all_wgsl = validate_all_builtin_wgsl_shaders();

    ok_json(json!({
        "ok": true,
        "roadmap_item": "#114",
        "version": "26.0.0",
        "roadmap_completed": "124/124",
        "wgsl_22nd_valid": wgsl_22nd_valid,
        "validated_wgsl_count": all_wgsl.iter().filter(|c| c.valid).count(),
        "wall_report": report,
        "config": cfg
    }))
}

fn handle_typography_physics(args: &Value, guard: &mut EditorSession) -> Result<Value, String> {
    let mut cfg = guard
        .project
        .active_scene()
        .map(|s| s.typography_physics.clone())
        .unwrap_or_default();

    cfg.enabled = args.get("enabled").and_then(Value::as_bool).unwrap_or(true);
    if let Some(m) = args.get("mode").and_then(Value::as_str) {
        cfg.mode = match m {
            "spring_chain_wave" => TypographyPhysicsMode::SpringChainWave,
            "fluid_dissolve" => TypographyPhysicsMode::FluidDissolve,
            "helix_morph_3d" => TypographyPhysicsMode::HelixMorph3D,
            _ => TypographyPhysicsMode::GravityBounce,
        };
    }
    if let Some(t) = args.get("text").and_then(Value::as_str) {
        cfg.text = t.to_string();
    }
    if let Some(v) = args.get("gravity_m_s2").and_then(Value::as_f64) {
        cfg.gravity_m_s2 = v as f32;
    }
    if let Some(v) = args.get("spring_stiffness").and_then(Value::as_f64) {
        cfg.spring_stiffness = v as f32;
    }
    if let Some(v) = args.get("morph_progress").and_then(Value::as_f64) {
        cfg.morph_progress = v as f32;
    }
    cfg.sanitize();
    let time_sec = args.get("time_sec").and_then(Value::as_f64).unwrap_or(1.0);

    exec_mcp(
        guard,
        EditCommand::SetTypographyPhysics {
            typography_physics: cfg.clone(),
        },
    )?;

    let report = simulate_typography_physics_glyphs(&cfg, time_sec);
    ok_json(json!({
        "ok": true,
        "roadmap_item": "#115",
        "version": "26.0.0",
        "roadmap_completed": "124/124",
        "physics_report": report,
        "config": cfg
    }))
}

fn handle_broadcast_subtitles(args: &Value, guard: &mut EditorSession) -> Result<Value, String> {
    let mut cfg = guard
        .project
        .active_scene()
        .map(|s| s.broadcast_subtitles.clone())
        .unwrap_or_default();

    cfg.enabled = args.get("enabled").and_then(Value::as_bool).unwrap_or(true);
    if let Some(s) = args.get("standard").and_then(Value::as_str) {
        cfg.standard = match s {
            "ebu_tt_d" => BroadcastSubtitleStandard::EbuTtD,
            "ttml2" => BroadcastSubtitleStandard::Ttml2,
            _ => BroadcastSubtitleStandard::Imsc11Text,
        };
    }
    if let Some(l) = args.get("language_tag").and_then(Value::as_str) {
        cfg.language_tag = l.to_string();
    }
    if let Some(v) = args.get("default_vertical_rl").and_then(Value::as_bool) {
        cfg.default_vertical_rl = v;
    }
    cfg.sanitize();

    exec_mcp(
        guard,
        EditCommand::SetBroadcastSubtitles {
            broadcast_subtitles: cfg.clone(),
        },
    )?;

    let (xml, report) = verify_broadcast_subtitle_roundtrip(&cfg);
    ok_json(json!({
        "ok": true,
        "roadmap_item": "#116",
        "version": "26.0.0",
        "roadmap_completed": "124/124",
        "subtitle_report": report,
        "xml_preview": xml.lines().take(14).collect::<Vec<_>>().join("\n"),
        "config": cfg
    }))
}

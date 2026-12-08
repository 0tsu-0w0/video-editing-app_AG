//! v19.0「Neural Optical Flow, Virtual Production & Generative Cinema Foundry」(#93〜#96) 内蔵 MCP ツール群
//! （4 ツール / 第 19 ドメイン・全 **140 MCP ツール / 19 ドメイン**・ロードマップ **96/108 項目実装済み**）:
//!
//! - #93 `analyze_optical_flow_v2_and_retime`: マルチスケール双方向オプティカルフロー解析・フレーム補間検証・第 17 WGSL 検証・1-Undo シーン反映
//! - #94 `configure_virtual_production_icvfx`: ICVFX LED ウォール視差錐台投影・ナイキストモアレ危険度＆Genlock 位相診断・1-Undo シーン反映
//! - #95 `synthesize_procedural_foley_score`: 決定論プロシージャル Foley キュー配置・48kHz ステレオ物理モデリング合成・タイムラインマーカー一括配置
//! - #96 `build_and_verify_zk_provenance`: ゼロ知識 C2PA 風来歴証明（SHA-256 マークル木構築・選択的開示検証・C2PA 互換 JSON マニフェスト出力）

use super::*;
use crate::session::EditorSession;
use ve_core::{
    LedWallGeometry, OpticalFlowV2Config, ProceduralFoleyConfig, ProvenanceEditStep,
    analyze_optical_flow_retime, build_foley_markers_command, build_zk_provenance_merkle_proof,
    commit_provenance_step, compute_icvfx_frustum_projection, estimate_bidirectional_optical_flow,
    export_c2pa_compatible_manifest_json, plan_foley_cues_for_duration,
    synthesize_interpolated_frame_rgba, synthesize_procedural_foley_stereo_pcm,
    verify_zk_provenance_proof,
};
use ve_render::{OPTICAL_FLOW_WARP_V190_WGSL, validate_all_builtin_wgsl_shaders, validate_wgsl};

pub const DOMAIN_ID: &str = "v190_neural_icvfx";
pub const DOMAIN_LABEL: &str =
    "v19.0 Optical Flow 2.0・ICVFX LEDウォール・プロシージャルFoley・ZK C2PA来歴証明 (#93〜#96)";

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

fn parse_led_geometry(s: &str) -> LedWallGeometry {
    match s.trim().to_ascii_lowercase().as_str() {
        "flat" | "flat_studio" => LedWallGeometry::FlatStudio,
        "wrap270" | "wrap_270_dome" | "horseshoe" => LedWallGeometry::Wrap270Dome,
        "ceiling" | "ceiling_and_wall" => LedWallGeometry::CeilingAndWall,
        _ => LedWallGeometry::CurvedArc,
    }
}

pub fn definitions() -> Vec<Value> {
    vec![
        json!({
            "name": "analyze_optical_flow_v2_and_retime",
            "description": "v19.0 #93: マルチスケール双方向 Optical Flow 2.0 解析・中間フレーム補間検証・第 17 WGSL 検証・1-Undo シーン反映を行います。",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "enabled": { "type": "boolean" },
                    "target_fps": { "type": "number" },
                    "pyramid_levels": { "type": "integer" },
                    "smoothness_alpha": { "type": "number" },
                    "occlusion_threshold": { "type": "number" },
                    "shutter_angle_deg": { "type": "number" },
                    "retime_factor": { "type": "number" },
                    "show_flow_vectors_hud": { "type": "boolean" },
                    "apply_to_scene": { "type": "boolean" }
                }
            }
        }),
        json!({
            "name": "configure_virtual_production_icvfx",
            "description": "v19.0 #94: バーチャルプロダクション ICVFX（LED ウォール視差錐台・モアレ危険度・Genlock 位相診断）を計算・1-Undo 反映します。",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "enabled": { "type": "boolean" },
                    "geometry": { "type": "string", "description": "curved_arc | flat_studio | wrap_270_dome | ceiling_and_wall" },
                    "wall_radius_m": { "type": "number" },
                    "wall_width_m": { "type": "number" },
                    "wall_height_m": { "type": "number" },
                    "pixel_pitch_mm": { "type": "number" },
                    "camera_x_m": { "type": "number" },
                    "camera_y_m": { "type": "number" },
                    "camera_z_m": { "type": "number" },
                    "camera_yaw_deg": { "type": "number" },
                    "camera_pitch_deg": { "type": "number" },
                    "camera_fov_deg": { "type": "number" },
                    "moire_lowpass_strength": { "type": "number" },
                    "genlock_fps": { "type": "number" },
                    "shutter_phase_deg": { "type": "number" },
                    "show_frustum_hud": { "type": "boolean" },
                    "apply_to_scene": { "type": "boolean" }
                }
            }
        }),
        json!({
            "name": "synthesize_procedural_foley_score",
            "description": "v19.0 #95: 決定論プロシージャル Foley キュー生成・48kHz ステレオ物理モデリング合成・タイムラインマーカー一括配置を実行します。",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "enabled": { "type": "boolean" },
                    "duration_sec": { "type": "number" },
                    "sample_rate": { "type": "integer" },
                    "master_gain_db": { "type": "number" },
                    "room_reverb_mix": { "type": "number" },
                    "seed": { "type": "integer" },
                    "place_markers": { "type": "boolean" },
                    "apply_to_scene": { "type": "boolean" }
                }
            }
        }),
        json!({
            "name": "build_and_verify_zk_provenance",
            "description": "v19.0 #96: ゼロ知識 C2PA 風来歴証明（SHA-256 マークル木コミットメント・選択的開示検証・C2PA JSON マニフェスト生成）を実行します。",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "enabled": { "type": "boolean" },
                    "creator_name": { "type": "string" },
                    "organization": { "type": "string" },
                    "append_operation": { "type": "string" },
                    "append_actor_role": { "type": "string" },
                    "append_private_params": { "type": "string" },
                    "disclose_step_index": { "type": "integer" },
                    "apply_to_scene": { "type": "boolean" }
                }
            }
        }),
    ]
}

pub fn try_call(
    guard: &mut EditorSession,
    fps: FrameRate,
    name: &str,
    args: &Value,
) -> Option<Result<Value, String>> {
    match name {
        "analyze_optical_flow_v2_and_retime" => {
            Some(tool_analyze_optical_flow_v2(guard, fps, args))
        }
        "configure_virtual_production_icvfx" => Some(tool_configure_icvfx(guard, args)),
        "synthesize_procedural_foley_score" => Some(tool_synthesize_foley(guard, fps, args)),
        "build_and_verify_zk_provenance" => Some(tool_build_zk_provenance(guard, args)),
        _ => None,
    }
}

fn tool_analyze_optical_flow_v2(
    guard: &mut EditorSession,
    fps: FrameRate,
    args: &Value,
) -> Result<Value, String> {
    let (mut cfg, source_fps) = guard
        .project
        .active_scene()
        .map(|s| (s.optical_flow_v2.clone(), s.fps.as_f64() as f32))
        .unwrap_or_else(|| (OpticalFlowV2Config::default(), fps.as_f64() as f32));

    cfg.enabled = args.get("enabled").and_then(Value::as_bool).unwrap_or(true);
    if let Some(v) = args.get("target_fps").and_then(Value::as_f64) {
        cfg.target_fps = (v as f32).clamp(24.0, 240.0);
    }
    if let Some(v) = args.get("pyramid_levels").and_then(Value::as_u64) {
        cfg.pyramid_levels = (v as u32).clamp(1, 4);
    }
    if let Some(v) = args.get("smoothness_alpha").and_then(Value::as_f64) {
        cfg.smoothness_alpha = (v as f32).clamp(0.05, 10.0);
    }
    if let Some(v) = args.get("occlusion_threshold").and_then(Value::as_f64) {
        cfg.occlusion_threshold = (v as f32).clamp(0.1, 16.0);
    }
    if let Some(v) = args.get("shutter_angle_deg").and_then(Value::as_f64) {
        cfg.shutter_angle_deg = (v as f32).clamp(0.0, 360.0);
    }
    if let Some(v) = args.get("retime_factor").and_then(Value::as_f64) {
        cfg.retime_factor = (v as f32).clamp(0.1, 4.0);
    }
    if let Some(v) = args.get("show_flow_vectors_hud").and_then(Value::as_bool) {
        cfg.show_flow_vectors_hud = v;
    }

    // 決定論合成テストフレーム対で双方向オプティカルフローと t=0.5 補間を検証
    let (w, h) = (32usize, 20usize);
    let mut l0 = vec![0.0f32; w * h];
    let mut l1 = vec![0.0f32; w * h];
    let mut r0 = vec![0u8; w * h * 4];
    let mut r1 = vec![0u8; w * h * 4];
    for y in 0..h {
        for x in 0..w {
            let g0 = (-(((x as f32 - 12.0).powi(2) + (y as f32 - 10.0).powi(2)) / 14.0)).exp();
            let g1 = (-(((x as f32 - 15.0).powi(2) + (y as f32 - 10.0).powi(2)) / 14.0)).exp();
            l0[y * w + x] = g0;
            l1[y * w + x] = g1;
            let p0 = (g0 * 255.0) as u8;
            let p1 = (g1 * 255.0) as u8;
            let idx = (y * w + x) * 4;
            r0[idx..idx + 4].copy_from_slice(&[p0, p0, p0, 255]);
            r1[idx..idx + 4].copy_from_slice(&[p1, p1, p1, 255]);
        }
    }

    let flow = estimate_bidirectional_optical_flow(
        &l0,
        &l1,
        w,
        h,
        cfg.pyramid_levels,
        cfg.smoothness_alpha,
        cfg.occlusion_threshold,
    );
    let mid_rgba = synthesize_interpolated_frame_rgba(&r0, &r1, w, h, &flow, 0.5);
    let retime_report = analyze_optical_flow_retime(&cfg, source_fps, &flow);
    let wgsl_valid = validate_wgsl(OPTICAL_FLOW_WARP_V190_WGSL).is_ok();
    let all_wgsl = validate_all_builtin_wgsl_shaders();

    let apply = args
        .get("apply_to_scene")
        .and_then(Value::as_bool)
        .unwrap_or(true);
    if apply {
        exec_mcp(
            guard,
            EditCommand::SetOpticalFlowV2 {
                optical_flow_v2: cfg.clone(),
            },
        )?;
    }

    ok_json(json!({
        "ok": true,
        "version": "21.0.0",
        "roadmap_completed": "104/108",
        "applied_to_scene": apply,
        "wgsl_v190_valid": wgsl_valid,
        "total_builtin_wgsl_shaders": all_wgsl.len(),
        "all_wgsl_valid": all_wgsl.iter().all(|s| s.valid),
        "interpolated_rgba_bytes": mid_rgba.len(),
        "retime_report": retime_report,
        "config": cfg,
    }))
}

fn tool_configure_icvfx(guard: &mut EditorSession, args: &Value) -> Result<Value, String> {
    let mut cfg = guard
        .project
        .active_scene()
        .map(|s| s.virtual_prod_icvfx.clone())
        .unwrap_or_default();

    cfg.enabled = args.get("enabled").and_then(Value::as_bool).unwrap_or(true);
    if let Some(g) = args.get("geometry").and_then(Value::as_str) {
        cfg.geometry = parse_led_geometry(g);
    }
    if let Some(v) = args.get("wall_radius_m").and_then(Value::as_f64) {
        cfg.wall_radius_m = v as f32;
    }
    if let Some(v) = args.get("wall_width_m").and_then(Value::as_f64) {
        cfg.wall_width_m = v as f32;
    }
    if let Some(v) = args.get("wall_height_m").and_then(Value::as_f64) {
        cfg.wall_height_m = v as f32;
    }
    if let Some(v) = args.get("pixel_pitch_mm").and_then(Value::as_f64) {
        cfg.pixel_pitch_mm = v as f32;
    }
    if let Some(v) = args.get("camera_x_m").and_then(Value::as_f64) {
        cfg.camera_pos_m[0] = v as f32;
    }
    if let Some(v) = args.get("camera_y_m").and_then(Value::as_f64) {
        cfg.camera_pos_m[1] = v as f32;
    }
    if let Some(v) = args.get("camera_z_m").and_then(Value::as_f64) {
        cfg.camera_pos_m[2] = v as f32;
    }
    if let Some(v) = args.get("camera_yaw_deg").and_then(Value::as_f64) {
        cfg.camera_yaw_deg = v as f32;
    }
    if let Some(v) = args.get("camera_pitch_deg").and_then(Value::as_f64) {
        cfg.camera_pitch_deg = v as f32;
    }
    if let Some(v) = args.get("camera_fov_deg").and_then(Value::as_f64) {
        cfg.camera_fov_deg = v as f32;
    }
    if let Some(v) = args.get("moire_lowpass_strength").and_then(Value::as_f64) {
        cfg.moire_lowpass_strength = v as f32;
    }
    if let Some(v) = args.get("genlock_fps").and_then(Value::as_f64) {
        cfg.genlock_fps = v as f32;
    }
    if let Some(v) = args.get("shutter_phase_deg").and_then(Value::as_f64) {
        cfg.shutter_phase_deg = v as f32;
    }
    if let Some(v) = args.get("show_frustum_hud").and_then(Value::as_bool) {
        cfg.show_frustum_hud = v;
    }

    let report = compute_icvfx_frustum_projection(&cfg);
    let apply = args
        .get("apply_to_scene")
        .and_then(Value::as_bool)
        .unwrap_or(true);
    if apply {
        exec_mcp(
            guard,
            EditCommand::SetVirtualProdIcvfx {
                virtual_prod_icvfx: cfg.clone(),
            },
        )?;
    }

    ok_json(json!({
        "ok": true,
        "version": "21.0.0",
        "roadmap_completed": "104/108",
        "applied_to_scene": apply,
        "frustum_report": report,
        "config": cfg,
    }))
}

fn tool_synthesize_foley(
    guard: &mut EditorSession,
    fps: FrameRate,
    args: &Value,
) -> Result<Value, String> {
    let (mut cfg, scene_fps) = guard
        .project
        .active_scene()
        .map(|s| (s.procedural_foley.clone(), s.fps))
        .unwrap_or_else(|| (ProceduralFoleyConfig::default(), fps));

    cfg.enabled = args.get("enabled").and_then(Value::as_bool).unwrap_or(true);
    if let Some(v) = args.get("sample_rate").and_then(Value::as_u64) {
        cfg.sample_rate = (v as u32).clamp(8_000, 96_000);
    }
    if let Some(v) = args.get("master_gain_db").and_then(Value::as_f64) {
        cfg.master_gain_db = v as f32;
    }
    if let Some(v) = args.get("room_reverb_mix").and_then(Value::as_f64) {
        cfg.room_reverb_mix = v as f32;
    }
    if let Some(v) = args.get("seed").and_then(Value::as_u64) {
        cfg.seed = v;
    }

    let duration_sec = args
        .get("duration_sec")
        .and_then(Value::as_f64)
        .unwrap_or(4.0)
        .clamp(1.0, 30.0);
    let cue_count = plan_foley_cues_for_duration(&mut cfg, duration_sec);
    let (_l, _r, summary) = synthesize_procedural_foley_stereo_pcm(&cfg, duration_sec.min(4.0));

    let apply = args
        .get("apply_to_scene")
        .and_then(Value::as_bool)
        .unwrap_or(true);
    let place_markers = args
        .get("place_markers")
        .and_then(Value::as_bool)
        .unwrap_or(true);

    if apply {
        if place_markers {
            let batch = EditCommand::Batch {
                label: "Configure Procedural Foley & Markers".into(),
                commands: vec![
                    EditCommand::SetProceduralFoley {
                        procedural_foley: cfg.clone(),
                    },
                    build_foley_markers_command(&cfg, scene_fps),
                ],
            };
            exec_mcp(guard, batch)?;
        } else {
            exec_mcp(
                guard,
                EditCommand::SetProceduralFoley {
                    procedural_foley: cfg.clone(),
                },
            )?;
        }
    }

    ok_json(json!({
        "ok": true,
        "version": "21.0.0",
        "roadmap_completed": "104/108",
        "applied_to_scene": apply,
        "markers_placed": apply && place_markers,
        "planned_cue_count": cue_count,
        "synth_summary": summary,
        "config": cfg,
    }))
}

fn tool_build_zk_provenance(guard: &mut EditorSession, args: &Value) -> Result<Value, String> {
    let mut cfg = guard
        .project
        .active_scene()
        .map(|s| s.zk_provenance.clone())
        .unwrap_or_default();

    cfg.enabled = args.get("enabled").and_then(Value::as_bool).unwrap_or(true);
    if let Some(v) = args.get("creator_name").and_then(Value::as_str)
        && !v.trim().is_empty()
    {
        cfg.creator_name = v.trim().to_string();
    }
    if let Some(v) = args.get("organization").and_then(Value::as_str)
        && !v.trim().is_empty()
    {
        cfg.organization = v.trim().to_string();
    }

    if let Some(op) = args.get("append_operation").and_then(Value::as_str)
        && !op.trim().is_empty()
    {
        let role = args
            .get("append_actor_role")
            .and_then(Value::as_str)
            .unwrap_or("Editor");
        let secret = args
            .get("append_private_params")
            .and_then(Value::as_str)
            .unwrap_or("redacted_params");
        let ts = "2026-12-07T01:00:00Z";
        let commitment = commit_provenance_step(op.trim(), role, ts, secret, &cfg.salt_hex);
        cfg.steps.push(ProvenanceEditStep {
            step_index: cfg.steps.len() as u32,
            operation: op.trim().to_string(),
            actor_role: role.to_string(),
            timestamp_utc: ts.to_string(),
            param_commitment_hex: commitment,
        });
    }

    let disclose_idx = args
        .get("disclose_step_index")
        .and_then(Value::as_u64)
        .unwrap_or(0) as usize;
    let proof = build_zk_provenance_merkle_proof(&cfg, disclose_idx);
    let verified = verify_zk_provenance_proof(&proof, &proof.merkle_root_hex);
    cfg.last_merkle_root_hex = proof.merkle_root_hex.clone();
    cfg.last_verified_ok = verified;

    let c2pa_manifest_json = export_c2pa_compatible_manifest_json(&cfg, &proof);
    let apply = args
        .get("apply_to_scene")
        .and_then(Value::as_bool)
        .unwrap_or(true);
    if apply {
        exec_mcp(
            guard,
            EditCommand::SetZkProvenance {
                zk_provenance: cfg.clone(),
            },
        )?;
    }

    ok_json(json!({
        "ok": true,
        "version": "21.0.0",
        "roadmap_completed": "104/108",
        "applied_to_scene": apply,
        "verified": verified,
        "total_steps": cfg.steps.len(),
        "merkle_proof": proof,
        "c2pa_manifest_json": c2pa_manifest_json,
    }))
}

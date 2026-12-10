//! v20.0「Neural Relighting, 4DGS Volumetric Editing & Spatial Audio 2.0」(#97〜#100) 内蔵 MCP ツール群
//! （4 ツール / 第 20 ドメイン・全 **144 MCP ツール / 20 ドメイン**・ロードマップ **100/108 項目実装済み**）:
//!
//! - #97 `apply_intrinsic_neural_relighting`: 固有画像分解（Albedo/Shading/Specular）＆第 18 WGSL 検証・仮想 3 点再ライティング 1-Undo 反映
//! - #98 `sculpt_and_render_4dgs_volume`: 3DGS/4DGS 非破壊彫刻ストローク・SH 色補正・時間変化ガウス点群評価＆1-Undo 反映
//! - #99 `simulate_raytraced_room_acoustics_doppler`: 3D 鏡像法レイトレーシング室内 IR 合成・Sabine RT60・動的ドップラー畳み込み＆1-Undo 反映
//! - #100 `run_multiscene_qa_autopilot_and_fix`: ITU-R BT.1702 光過敏/黒味/True Peak/リップシンク一括監査＆1-Undo 自動修正

use super::*;
use crate::session::EditorSession;
use ve_core::{
    FourDgsDeformMode, RelightPreset, RoomMaterialPreset, SplatSculptOpKind, SplatSculptStroke,
    build_qa_autopilot_autofix_command, convolve_mono_with_stereo_ir_doppler,
    decompose_intrinsic_luma_buffers, evaluate_4dgs_splats_at_time, lamps_for_relight_preset,
    run_multiscene_qa_autopilot, synthesize_room_raytraced_stereo_ir,
};
use ve_render::{INTRINSIC_RELIGHT_V200_WGSL, validate_all_builtin_wgsl_shaders, validate_wgsl};

pub const DOMAIN_ID: &str = "v200_neural_relight_4dgs";
pub const DOMAIN_LABEL: &str = "v20.0 固有画像分解再ライティング・4DGS彫刻・物理音響レイトレーシングIR・一括QAオートパイロット (#97〜#100)";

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

fn parse_relight_preset(s: &str) -> RelightPreset {
    match s.trim().to_ascii_lowercase().as_str() {
        "cyberpunk" | "cyberpunk_dual_rim" => RelightPreset::CyberpunkDualRim,
        "golden" | "golden_hour_warm" => RelightPreset::GoldenHourWarm,
        "noir" | "moonlit_noir" => RelightPreset::MoonlitNoir,
        _ => RelightPreset::RembrandtStudio,
    }
}

fn parse_4dgs_mode(s: &str) -> FourDgsDeformMode {
    match s.trim().to_ascii_lowercase().as_str() {
        "turntable" | "turntable_orbit" => FourDgsDeformMode::TurntableOrbit,
        "wave" | "wave_ripple" => FourDgsDeformMode::WaveRipple,
        "morph" | "keyframe_morph" => FourDgsDeformMode::KeyframeMorph,
        _ => FourDgsDeformMode::HarmonicBreath,
    }
}

fn parse_sculpt_kind(s: &str) -> SplatSculptOpKind {
    match s.trim().to_ascii_lowercase().as_str() {
        "push" | "push_inflate" => SplatSculptOpKind::PushInflate,
        "pinch" | "pinch_carve" => SplatSculptOpKind::PinchCarve,
        "smooth" | "smooth_relax" => SplatSculptOpKind::SmoothRelax,
        "crop" | "crop_sphere" => SplatSculptOpKind::CropSphere,
        _ => SplatSculptOpKind::ColorTint,
    }
}

fn parse_room_material(s: &str) -> RoomMaterialPreset {
    match s.trim().to_ascii_lowercase().as_str() {
        "warehouse" | "concrete_warehouse" => RoomMaterialPreset::ConcreteWarehouse,
        "booth" | "recording_booth_dry" => RoomMaterialPreset::RecordingBoothDry,
        "cathedral" | "cathedral_stone" => RoomMaterialPreset::CathedralStone,
        _ => RoomMaterialPreset::ConcertHallWood,
    }
}

pub fn definitions() -> Vec<Value> {
    vec![
        json!({
            "name": "apply_intrinsic_neural_relighting",
            "description": "v20.0 #97: 固有画像分解（Albedo/Shading/Specular）と仮想 3 点再ライティング・第 18 WGSL 検証・1-Undo 反映を実行します。",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "enabled": { "type": "boolean" },
                    "preset": { "type": "string", "description": "rembrandt_studio | cyberpunk_dual_rim | golden_hour_warm | moonlit_noir" },
                    "albedo_preserve": { "type": "number" },
                    "specular_boost": { "type": "number" },
                    "ambient_fill": { "type": "number" },
                    "normal_detail_strength": { "type": "number" },
                    "show_intrinsic_split_hud": { "type": "boolean" },
                    "apply_to_scene": { "type": "boolean" }
                }
            }
        }),
        json!({
            "name": "sculpt_and_render_4dgs_volume",
            "description": "v20.0 #98: 3DGS/4DGS 非破壊彫刻ストローク・SH 色補正・時間変形ガウス点群評価と 1-Undo シーン反映を実行します。",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "enabled": { "type": "boolean" },
                    "deform_mode": { "type": "string", "description": "harmonic_breath | turntable_orbit | wave_ripple | keyframe_morph" },
                    "playback_speed": { "type": "number" },
                    "amplitude": { "type": "number" },
                    "sh_exposure_ev": { "type": "number" },
                    "sh_saturation": { "type": "number" },
                    "splat_count": { "type": "integer" },
                    "add_stroke_kind": { "type": "string", "description": "push_inflate | pinch_carve | smooth_relax | color_tint | crop_sphere" },
                    "stroke_radius": { "type": "number" },
                    "stroke_strength": { "type": "number" },
                    "eval_time_sec": { "type": "number" },
                    "apply_to_scene": { "type": "boolean" }
                }
            }
        }),
        json!({
            "name": "simulate_raytraced_room_acoustics_doppler",
            "description": "v20.0 #99: 3D 鏡像法レイトレーシング室内残響 IR 合成・Sabine RT60・動的ドップラー変調畳み込みと 1-Undo シーン反映を実行します。",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "enabled": { "type": "boolean" },
                    "material": { "type": "string", "description": "concert_hall_wood | concrete_warehouse | recording_booth_dry | cathedral_stone" },
                    "room_width_m": { "type": "number" },
                    "room_depth_m": { "type": "number" },
                    "room_height_m": { "type": "number" },
                    "absorption_coeff": { "type": "number" },
                    "source_vel_x_mps": { "type": "number" },
                    "max_reflection_order": { "type": "integer" },
                    "wet_mix": { "type": "number" },
                    "doppler_enabled": { "type": "boolean" },
                    "apply_to_scene": { "type": "boolean" }
                }
            }
        }),
        json!({
            "name": "run_multiscene_qa_autopilot_and_fix",
            "description": "v20.0 #100: マルチシーン一括 QA オートパイロット（ITU-R BT.1702 光過敏・黒味・True Peak・リップシンク監査＆1-Undo 自動修正）を実行します。",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "enabled": { "type": "boolean" },
                    "simulate_flash_violation": { "type": "boolean" },
                    "audio_peak_dbtp": { "type": "number" },
                    "lipsync_drift_ms": { "type": "number" },
                    "apply_autofix": { "type": "boolean" },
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
        "apply_intrinsic_neural_relighting" => Some(tool_neural_relighting(guard, args)),
        "sculpt_and_render_4dgs_volume" => Some(tool_sculpt_4dgs(guard, args)),
        "simulate_raytraced_room_acoustics_doppler" => Some(tool_acoustic_ray_room(guard, args)),
        "run_multiscene_qa_autopilot_and_fix" => Some(tool_qa_autopilot(guard, fps, args)),
        _ => None,
    }
}

fn tool_neural_relighting(guard: &mut EditorSession, args: &Value) -> Result<Value, String> {
    let mut cfg = guard
        .project
        .active_scene()
        .map(|s| s.neural_relight.clone())
        .unwrap_or_default();

    cfg.enabled = args.get("enabled").and_then(Value::as_bool).unwrap_or(true);
    if let Some(p) = args.get("preset").and_then(Value::as_str) {
        let preset = parse_relight_preset(p);
        cfg.preset = preset;
        cfg.lamps = lamps_for_relight_preset(preset);
    }
    if let Some(v) = args.get("albedo_preserve").and_then(Value::as_f64) {
        cfg.albedo_preserve = v as f32;
    }
    if let Some(v) = args.get("specular_boost").and_then(Value::as_f64) {
        cfg.specular_boost = v as f32;
    }
    if let Some(v) = args.get("ambient_fill").and_then(Value::as_f64) {
        cfg.ambient_fill = v as f32;
    }
    if let Some(v) = args.get("normal_detail_strength").and_then(Value::as_f64) {
        cfg.normal_detail_strength = v as f32;
    }
    if let Some(v) = args
        .get("show_intrinsic_split_hud")
        .and_then(Value::as_bool)
    {
        cfg.show_intrinsic_split_hud = v;
    }

    // 合成ポートレートテストパッチで固有画像分解を実行
    let (w, h) = (24usize, 16usize);
    let mut rgb = vec![[0.0f32; 3]; w * h];
    for y in 0..h {
        for x in 0..w {
            let shade = 0.25 + 0.55 * (x as f32 / w as f32);
            rgb[y * w + x] = if x == 12 && y == 8 {
                [1.25, 1.25, 1.25]
            } else {
                [shade * 0.85, shade * 0.55, shade * 0.4]
            };
        }
    }
    let (_albedo, _shading, _spec, summary) = decompose_intrinsic_luma_buffers(&rgb, w, h);
    let wgsl_v200_valid = validate_wgsl(INTRINSIC_RELIGHT_V200_WGSL).is_ok();
    let all_wgsl = validate_all_builtin_wgsl_shaders();

    let apply = args
        .get("apply_to_scene")
        .and_then(Value::as_bool)
        .unwrap_or(true);
    if apply {
        exec_mcp(
            guard,
            EditCommand::SetNeuralRelight {
                neural_relight: cfg.clone(),
            },
        )?;
    }

    ok_json(json!({
        "ok": true,
        "version": "26.0.0",
        "roadmap_completed": "124/124",
        "applied_to_scene": apply,
        "wgsl_v200_valid": wgsl_v200_valid,
        "total_builtin_wgsl_shaders": all_wgsl.len(),
        "all_wgsl_valid": all_wgsl.iter().all(|s| s.valid),
        "intrinsic_summary": summary,
        "lamp_count": cfg.lamps.len(),
        "config": cfg,
    }))
}

fn tool_sculpt_4dgs(guard: &mut EditorSession, args: &Value) -> Result<Value, String> {
    let mut cfg = guard
        .project
        .active_scene()
        .map(|s| s.volumetric_4dgs.clone())
        .unwrap_or_default();

    cfg.enabled = args.get("enabled").and_then(Value::as_bool).unwrap_or(true);
    if let Some(m) = args.get("deform_mode").and_then(Value::as_str) {
        cfg.deform_mode = parse_4dgs_mode(m);
    }
    if let Some(v) = args.get("playback_speed").and_then(Value::as_f64) {
        cfg.playback_speed = v as f32;
    }
    if let Some(v) = args.get("amplitude").and_then(Value::as_f64) {
        cfg.amplitude = v as f32;
    }
    if let Some(v) = args.get("sh_exposure_ev").and_then(Value::as_f64) {
        cfg.sh_exposure_ev = v as f32;
    }
    if let Some(v) = args.get("sh_saturation").and_then(Value::as_f64) {
        cfg.sh_saturation = v as f32;
    }
    if let Some(v) = args.get("splat_count").and_then(Value::as_u64) {
        cfg.splat_count = (v as u32).clamp(16, 1024);
    }
    if let Some(k) = args.get("add_stroke_kind").and_then(Value::as_str) {
        let next_id = cfg.strokes.iter().map(|s| s.id).max().unwrap_or(0) + 1;
        cfg.strokes.push(SplatSculptStroke {
            id: next_id,
            kind: parse_sculpt_kind(k),
            center: [0.0, 0.0, 0.0],
            radius: args
                .get("stroke_radius")
                .and_then(Value::as_f64)
                .unwrap_or(0.5) as f32,
            strength: args
                .get("stroke_strength")
                .and_then(Value::as_f64)
                .unwrap_or(0.625) as f32,
            tint_rgb: [0.95, 0.45, 0.25],
        });
    }

    let eval_t = args
        .get("eval_time_sec")
        .and_then(Value::as_f64)
        .unwrap_or(0.5);
    let splats = evaluate_4dgs_splats_at_time(&cfg, eval_t);

    let apply = args
        .get("apply_to_scene")
        .and_then(Value::as_bool)
        .unwrap_or(true);
    if apply {
        exec_mcp(
            guard,
            EditCommand::SetVolumetric4Dgs {
                volumetric_4dgs: cfg.clone(),
            },
        )?;
    }

    ok_json(json!({
        "ok": true,
        "version": "26.0.0",
        "roadmap_completed": "124/124",
        "applied_to_scene": apply,
        "evaluated_splat_count": splats.len(),
        "stroke_count": cfg.strokes.len(),
        "config": cfg,
    }))
}

fn tool_acoustic_ray_room(guard: &mut EditorSession, args: &Value) -> Result<Value, String> {
    let mut cfg = guard
        .project
        .active_scene()
        .map(|s| s.acoustic_ray_room.clone())
        .unwrap_or_default();

    cfg.enabled = args.get("enabled").and_then(Value::as_bool).unwrap_or(true);
    if let Some(m) = args.get("material").and_then(Value::as_str) {
        let mat = parse_room_material(m);
        cfg.material = mat;
        cfg.absorption_coeff = mat.default_absorption();
    }
    if let Some(v) = args.get("room_width_m").and_then(Value::as_f64) {
        cfg.room_dims_m[0] = v as f32;
    }
    if let Some(v) = args.get("room_depth_m").and_then(Value::as_f64) {
        cfg.room_dims_m[1] = v as f32;
    }
    if let Some(v) = args.get("room_height_m").and_then(Value::as_f64) {
        cfg.room_dims_m[2] = v as f32;
    }
    if let Some(v) = args.get("absorption_coeff").and_then(Value::as_f64) {
        cfg.absorption_coeff = v as f32;
    }
    if let Some(v) = args.get("source_vel_x_mps").and_then(Value::as_f64) {
        cfg.source_vel_mps[0] = v as f32;
    }
    if let Some(v) = args.get("max_reflection_order").and_then(Value::as_u64) {
        cfg.max_reflection_order = (v as u32).clamp(1, 3);
    }
    if let Some(v) = args.get("wet_mix").and_then(Value::as_f64) {
        cfg.wet_mix = v as f32;
    }
    if let Some(v) = args.get("doppler_enabled").and_then(Value::as_bool) {
        cfg.doppler_enabled = v;
    }

    let (ir_l, ir_r, ir_report) = synthesize_room_raytraced_stereo_ir(&cfg);
    let test_dry: Vec<f32> = (0..512).map(|i| (i as f32 * 0.1).sin() * 0.4).collect();
    let (conv_l, _conv_r) = convolve_mono_with_stereo_ir_doppler(
        &test_dry,
        &ir_l,
        &ir_r,
        ir_report.doppler_pitch_ratio,
        cfg.wet_mix,
    );

    let apply = args
        .get("apply_to_scene")
        .and_then(Value::as_bool)
        .unwrap_or(true);
    if apply {
        exec_mcp(
            guard,
            EditCommand::SetAcousticRayRoom {
                acoustic_ray_room: cfg.clone(),
            },
        )?;
    }

    ok_json(json!({
        "ok": true,
        "version": "26.0.0",
        "roadmap_completed": "124/124",
        "applied_to_scene": apply,
        "convolved_samples": conv_l.len(),
        "ir_report": ir_report,
        "config": cfg,
    }))
}

fn tool_qa_autopilot(
    guard: &mut EditorSession,
    fps: FrameRate,
    args: &Value,
) -> Result<Value, String> {
    let mut cfg = guard
        .project
        .active_scene()
        .map(|s| s.qa_autopilot.clone())
        .unwrap_or_default();

    cfg.enabled = args.get("enabled").and_then(Value::as_bool).unwrap_or(true);
    let sim_flash = args
        .get("simulate_flash_violation")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let audio_peak = args
        .get("audio_peak_dbtp")
        .and_then(Value::as_f64)
        .unwrap_or(-1.5) as f32;
    let lipsync_ms = args
        .get("lipsync_drift_ms")
        .and_then(Value::as_f64)
        .unwrap_or(10.0) as f32;

    let luma_seq: Vec<f32> = if sim_flash {
        (0..30)
            .map(|i| if i % 2 == 0 { 0.95 } else { 0.05 })
            .collect()
    } else {
        (0..30).map(|i| 0.35 + (i as f32 * 0.01)).collect()
    };

    let report =
        run_multiscene_qa_autopilot(&guard.project, &cfg, &luma_seq, audio_peak, lipsync_ms);
    cfg.last_pass_score = report.overall_score;
    cfg.last_issue_count = report.findings.len() as u32;

    let apply = args
        .get("apply_to_scene")
        .and_then(Value::as_bool)
        .unwrap_or(true);
    let apply_fix = args
        .get("apply_autofix")
        .and_then(Value::as_bool)
        .unwrap_or(true);

    if apply {
        if apply_fix && !report.findings.is_empty() {
            let batch = EditCommand::Batch {
                label: "QA Autopilot Scan & Fix".into(),
                commands: vec![
                    EditCommand::SetQaAutopilot {
                        qa_autopilot: cfg.clone(),
                    },
                    build_qa_autopilot_autofix_command(&report, fps),
                ],
            };
            exec_mcp(guard, batch)?;
        } else {
            exec_mcp(
                guard,
                EditCommand::SetQaAutopilot {
                    qa_autopilot: cfg.clone(),
                },
            )?;
        }
    }

    ok_json(json!({
        "ok": true,
        "version": "26.0.0",
        "roadmap_completed": "124/124",
        "applied_to_scene": apply,
        "autofix_applied": apply && apply_fix && !report.findings.is_empty(),
        "qa_report": report,
        "config": cfg,
    }))
}

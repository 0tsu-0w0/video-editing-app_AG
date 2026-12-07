//! v13.0 #69〜#72 Next-Gen 3D Cinema, Volumetric VFX & Procedural Simulation MCP ツール群
//! （4 ツール / 13 ドメイン・全 112 MCP ツール体系化）:
//! - #69 `animate_skinned_3d_character`
//! - #70 `build_visual_wgsl_shader_graph`
//! - #71 `simulate_voronoi_fracture_and_coupled_physics`
//! - #72 `composite_exr_multichannel_and_relight`

use super::*;
use crate::session::EditorSession;
use ve_core::{
    CompositeNode, CompositeNodeKind, ExrChannelKind, ExrCompressionMode, ExrMultiChannelFrame,
    FluidSimConfig, RelightLight3D, ShaderGraphLink, ShaderGraphNode, ShaderGraphPreset,
    ShaderNodeKind, SkinnedCharPosePreset, SkinnedCharPreset, SkinnedCharacter3DConfig,
    VisualShaderGraphConfig, VolumetricPreset, VolumetricVfxConfig, VoronoiFractureConfig,
    VoronoiFracturePreset, build_fracture_bake_keyframes_command, build_humanoid_skinned_mesh,
    decode_openexr_half_multichannel, encode_openexr_half_multichannel, encode_skinned_mesh_to_glb,
    evaluate_skinned_mesh_lbs, generate_voronoi_cells_2d, parse_bvh, resolve_skinned_mesh_data,
    retarget_bvh_and_vmc_to_skinned_3d, simulate_voronoi_fracture_at_time,
};
use ve_render::{compile_and_validate_visual_shader_graph, validate_all_builtin_wgsl_shaders};

pub(crate) const DOMAIN_ID: &str = "v130_cinema3d_vfx";
pub(crate) const DOMAIN_LABEL: &str = "v13.0 3Dスキニング/VRM・ビジュアルWGSL/ボリューメトリック・Voronoi破壊/連成・EXRリライト (#69〜#72)";

fn mcp_text(payload: &Value) -> Value {
    json!({
        "content": [{
            "type": "text",
            "text": serde_json::to_string_pretty(payload).unwrap_or_else(|_| "{}".into())
        }]
    })
}

pub(crate) fn definitions() -> Vec<Value> {
    vec![
        json!({
            "name": "animate_skinned_3d_character",
            "description": "v13.0 #69: スケルタル 3D キャラクター（glTF 2.0 / VRM スキニング LBS ＋ モーフターゲット表情制御）の配置・ボーン回転・表情スライダ更新・BVH/VMC リターゲット・GLB 書出を行う",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "action": { "type": "string", "enum": ["status", "add", "update", "retarget_bvh_vmc", "export_glb"] },
                    "item_id": { "type": "string" },
                    "layer_index": { "type": "integer" },
                    "name": { "type": "string" },
                    "start_sec": { "type": "number" },
                    "duration_sec": { "type": "number" },
                    "preset": { "type": "string", "enum": ["humanoid_hero", "stylized_vtuber_vrm", "mecha_droid", "gltf_vrm_file"] },
                    "gltf_or_vrm_path": { "type": "string" },
                    "pose_preset": { "type": "string", "enum": ["idle_breathe", "wave_greeting", "walk_cycle", "hero_action", "custom_pose"] },
                    "bone_name": { "type": "string" },
                    "bone_rot_deg": { "type": "array", "items": { "type": "number" } },
                    "morph_name": { "type": "string" },
                    "morph_weight": { "type": "number" },
                    "bvh_text": { "type": "string" },
                    "sample_frame": { "type": "integer" },
                    "output_glb_path": { "type": "string" },
                    "motion_speed": { "type": "number" },
                    "width": { "type": "number" },
                    "height": { "type": "number" }
                }
            }
        }),
        json!({
            "name": "build_visual_wgsl_shader_graph",
            "description": "v13.0 #70: 3D ボリューメトリック VFX（レイマーチング霧・積雲・レーザー光）およびノードベース・ビジュアル WGSL シェーダーグラフの構築・WGSL 自動コード生成・Naga 静的検証・ホットリロード保存を行う",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "action": { "type": "string", "enum": ["status", "set_volumetric", "apply_shader_preset", "add_shader_node", "compile_validate_wgsl", "save_hot_shader"] },
                    "enabled": { "type": "boolean" },
                    "volumetric_preset": { "type": "string", "enum": ["off", "cinema_god_fog", "cumulus_clouds", "neon_laser_beams", "mystic_aura"] },
                    "density": { "type": "number" },
                    "scattering_g": { "type": "number" },
                    "ray_steps": { "type": "integer" },
                    "laser_count": { "type": "integer" },
                    "intensity": { "type": "number" },
                    "shader_preset": { "type": "string", "enum": ["watercolor_paint", "retro_crt_scanline", "energy_shield_hex", "volumetric_fog_overlay", "chromatic_glitch"] },
                    "blend_opacity": { "type": "number" },
                    "node_id": { "type": "string" },
                    "node_op": { "type": "string", "enum": ["posterize", "crt_scanline", "hex_shield", "noise2d", "fresnel_rim", "sin_wave"] },
                    "param_a": { "type": "number" },
                    "param_b": { "type": "number" },
                    "shader_filename": { "type": "string" }
                }
            }
        }),
        json!({
            "name": "simulate_voronoi_fracture_and_coupled_physics",
            "description": "v13.0 #71: Voronoi 凸多角形破砕シミュレーション（ガラス粉砕/コンクリート/タイトル爆散/ラジアルブラスト）の配置・決定論シミュレーション評価・#58 流体-剛体/クロス連成物理設定・1-Undo 衝撃キーフレームベイクを行う",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "action": { "type": "string", "enum": ["status", "add_fracture", "update_fracture", "configure_fluid_coupling", "evaluate_shards", "bake_keyframes"] },
                    "item_id": { "type": "string" },
                    "layer_index": { "type": "integer" },
                    "name": { "type": "string" },
                    "start_sec": { "type": "number" },
                    "duration_sec": { "type": "number" },
                    "preset": { "type": "string", "enum": ["glass_shatter", "concrete_impact", "title_explosion", "radial_blast"] },
                    "seed": { "type": "integer" },
                    "cell_count": { "type": "integer" },
                    "impact_x": { "type": "number" },
                    "impact_y": { "type": "number" },
                    "impact_time_sec": { "type": "number" },
                    "blast_force": { "type": "number" },
                    "gravity_px_s2": { "type": "number" },
                    "extrude_3d_depth": { "type": "number" },
                    "fluid_coupling_enabled": { "type": "boolean" },
                    "wind_drag_gain": { "type": "number" },
                    "turbulence_lift": { "type": "number" },
                    "affect_cloth": { "type": "boolean" },
                    "affect_fracture": { "type": "boolean" },
                    "eval_time_sec": { "type": "number" }
                }
            }
        }),
        json!({
            "name": "composite_exr_multichannel_and_relight",
            "description": "v13.0 #72: OpenEXR 2.0 互換 16-bit Half-Float Multi-Channel（Beauty RGBA + Z-Depth + Normal XYZ / 無圧縮・RLE）書出・読込、深度/法線マップ駆動 3D リライティング設定、およびノード合成空間への EXR/Relight3D ノード追加を行う",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "action": { "type": "string", "enum": ["status", "configure_relight", "export_sample_exr", "inspect_exr", "add_relight_nodes_to_graph"] },
                    "enabled": { "type": "boolean" },
                    "exr_path": { "type": "string" },
                    "compression": { "type": "string", "enum": ["none", "rle"] },
                    "width": { "type": "integer" },
                    "height": { "type": "integer" },
                    "light_x": { "type": "number" },
                    "light_y": { "type": "number" },
                    "light_z": { "type": "number" },
                    "light_intensity": { "type": "number" },
                    "ambient_strength": { "type": "number" },
                    "normal_strength": { "type": "number" },
                    "depth_focus_z": { "type": "number" },
                    "depth_bokeh_strength": { "type": "number" },
                    "depth_fog_strength": { "type": "number" },
                    "channel": { "type": "string", "enum": ["beauty_rgba", "depth_z", "normal_rgb", "alpha"] }
                }
            }
        }),
    ]
}

fn parse_skinned_preset(s: &str) -> SkinnedCharPreset {
    match s {
        "stylized_vtuber_vrm" => SkinnedCharPreset::StylizedVtuberVrm,
        "mecha_droid" => SkinnedCharPreset::MechaDroid,
        "gltf_vrm_file" => SkinnedCharPreset::GltfVrmFile,
        _ => SkinnedCharPreset::HumanoidHero,
    }
}

fn parse_pose_preset(s: &str) -> SkinnedCharPosePreset {
    match s {
        "wave_greeting" => SkinnedCharPosePreset::WaveGreeting,
        "walk_cycle" => SkinnedCharPosePreset::WalkCycle,
        "hero_action" => SkinnedCharPosePreset::HeroAction,
        "custom_pose" => SkinnedCharPosePreset::CustomPose,
        _ => SkinnedCharPosePreset::IdleBreathe,
    }
}

fn parse_volumetric_preset(s: &str) -> VolumetricPreset {
    match s {
        "off" => VolumetricPreset::Off,
        "cumulus_clouds" => VolumetricPreset::CumulusClouds,
        "neon_laser_beams" => VolumetricPreset::NeonLaserBeams,
        "mystic_aura" => VolumetricPreset::MysticAura,
        _ => VolumetricPreset::CinemaGodFog,
    }
}

fn parse_shader_preset(s: &str) -> ShaderGraphPreset {
    match s {
        "retro_crt_scanline" => ShaderGraphPreset::RetroCrtScanline,
        "energy_shield_hex" => ShaderGraphPreset::EnergyShieldHex,
        "volumetric_fog_overlay" => ShaderGraphPreset::VolumetricFogOverlay,
        "chromatic_glitch" => ShaderGraphPreset::ChromaticGlitch,
        _ => ShaderGraphPreset::WatercolorPaint,
    }
}

fn parse_fracture_preset(s: &str) -> VoronoiFracturePreset {
    match s {
        "concrete_impact" => VoronoiFracturePreset::ConcreteImpact,
        "title_explosion" => VoronoiFracturePreset::TitleExplosion,
        "radial_blast" => VoronoiFracturePreset::RadialBlast,
        _ => VoronoiFracturePreset::GlassShatter,
    }
}

fn parse_exr_channel(s: &str) -> ExrChannelKind {
    match s {
        "depth_z" => ExrChannelKind::DepthZ,
        "normal_rgb" => ExrChannelKind::NormalRgb,
        "alpha" => ExrChannelKind::Alpha,
        _ => ExrChannelKind::BeautyRgba,
    }
}

pub(crate) fn try_call(
    guard: &mut EditorSession,
    fps: FrameRate,
    name: &str,
    args: &Value,
) -> Option<Result<Value, String>> {
    match name {
        "animate_skinned_3d_character" => Some(call_animate_skinned_3d(guard, fps, args)),
        "build_visual_wgsl_shader_graph" => Some(call_visual_wgsl_shader_graph(guard, args)),
        "simulate_voronoi_fracture_and_coupled_physics" => {
            Some(call_voronoi_fracture_and_coupling(guard, fps, args))
        }
        "composite_exr_multichannel_and_relight" => {
            Some(call_exr_multichannel_relight(guard, args))
        }
        _ => None,
    }
}

fn call_animate_skinned_3d(
    guard: &mut EditorSession,
    fps: FrameRate,
    args: &Value,
) -> Result<Value, String> {
    let action = args
        .get("action")
        .and_then(Value::as_str)
        .unwrap_or("status");

    match action {
        "status" => {
            let scene = guard.project.active_scene().ok_or("no active scene")?;
            let items: Vec<Value> = scene
                .layers
                .iter()
                .enumerate()
                .flat_map(|(li, layer)| {
                    layer.items.iter().filter_map(move |it| match &it.kind {
                        ItemKind::SkinnedCharacter3D { config } => Some(json!({
                            "item_id": it.id.to_string(),
                            "name": it.name,
                            "layer_index": li,
                            "preset": config.preset,
                            "pose_preset": config.pose_preset,
                            "bone_overrides": config.bone_rotations_deg.len(),
                            "morph_weights": config.morph_weights,
                        })),
                        _ => None,
                    })
                })
                .collect();
            Ok(mcp_text(&json!({
                "ok": true,
                "skinned_character_count": items.len(),
                "items": items
            })))
        }
        "add" => {
            let layer_index = args.get("layer_index").and_then(Value::as_u64).unwrap_or(0) as usize;
            let start_t = parse_time_arg(args, "start_frame", "start_sec", fps, RationalTime::ZERO);
            let dur_t = parse_time_arg(
                args,
                "duration_frames",
                "duration_sec",
                fps,
                RationalTime::from_seconds(5.0),
            );
            let mut cfg = SkinnedCharacter3DConfig::default();
            if let Some(p) = args.get("preset").and_then(Value::as_str) {
                cfg.preset = parse_skinned_preset(p);
            }
            if let Some(pp) = args.get("pose_preset").and_then(Value::as_str) {
                cfg.pose_preset = parse_pose_preset(pp);
            }
            if let Some(path) = args.get("gltf_or_vrm_path").and_then(Value::as_str) {
                cfg.gltf_or_vrm_path = Some(path.into());
            }
            if let Some(w) = args.get("width").and_then(Value::as_f64) {
                cfg.width = (w as f32).clamp(32.0, 2048.0);
            }
            if let Some(h) = args.get("height").and_then(Value::as_f64) {
                cfg.height = (h as f32).clamp(32.0, 2048.0);
            }
            if let Some(ms) = args.get("motion_speed").and_then(Value::as_f64) {
                cfg.motion_speed = (ms as f32).clamp(0.1, 4.0);
            }
            let item_name = args
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or("Skinned 3D Character");
            let (sw, sh) = {
                let s = guard.project.active_scene().ok_or("no active scene")?;
                (s.width as f32, s.height as f32)
            };
            let mut item = TimelineItem::new(
                item_name,
                start_t,
                dur_t,
                ItemKind::SkinnedCharacter3D {
                    config: Box::new(cfg.clone()),
                },
            );
            item.transform.x = sw * 0.5;
            item.transform.y = sh * 0.5;
            let item_id = item.id;
            guard
                .bus
                .execute(
                    &mut guard.project,
                    EditCommand::AddObject { layer_index, item },
                    CommandSource::Mcp,
                    None,
                )
                .map_err(|e| e.to_string())?;
            let mesh = build_humanoid_skinned_mesh(cfg.preset);
            Ok(mcp_text(&json!({
                "ok": true,
                "item_id": item_id.to_string(),
                "bone_count": mesh.bones.len(),
                "morph_target_count": mesh.morph_targets.len(),
                "vertex_count": mesh.vertices.len()
            })))
        }
        "update" => {
            let item_id = parse_uuid(args, "item_id")?;
            let mut cfg = {
                let scene = guard.project.active_scene().ok_or("no active scene")?;
                scene
                    .layers
                    .iter()
                    .flat_map(|l| l.items.iter())
                    .find(|it| it.id == item_id)
                    .and_then(|it| match &it.kind {
                        ItemKind::SkinnedCharacter3D { config } => Some((**config).clone()),
                        _ => None,
                    })
                    .unwrap_or_default()
            };
            if let Some(p) = args.get("preset").and_then(Value::as_str) {
                cfg.preset = parse_skinned_preset(p);
            }
            if let Some(pp) = args.get("pose_preset").and_then(Value::as_str) {
                cfg.pose_preset = parse_pose_preset(pp);
            }
            if let Some(bname) = args.get("bone_name").and_then(Value::as_str)
                && let Some(arr) = args.get("bone_rot_deg").and_then(Value::as_array)
                && arr.len() >= 3
            {
                cfg.bone_rotations_deg.insert(
                    bname.into(),
                    [
                        arr[0].as_f64().unwrap_or(0.0) as f32,
                        arr[1].as_f64().unwrap_or(0.0) as f32,
                        arr[2].as_f64().unwrap_or(0.0) as f32,
                    ],
                );
            }
            if let Some(mname) = args.get("morph_name").and_then(Value::as_str)
                && let Some(mw) = args.get("morph_weight").and_then(Value::as_f64)
            {
                cfg.morph_weights
                    .insert(mname.into(), (mw as f32).clamp(0.0, 1.0));
            }
            if let Some(ms) = args.get("motion_speed").and_then(Value::as_f64) {
                cfg.motion_speed = ms as f32;
            }
            guard
                .bus
                .execute(
                    &mut guard.project,
                    EditCommand::SetSkinnedCharacter3D {
                        item_id,
                        config: Box::new(cfg.clone()),
                    },
                    CommandSource::Mcp,
                    None,
                )
                .map_err(|e| e.to_string())?;
            let skinned = resolve_skinned_mesh_data(&cfg, guard.folder.as_ref().map(|f| f.root()));
            let evaluated = evaluate_skinned_mesh_lbs(&skinned, &cfg, 0.5);
            Ok(mcp_text(&json!({
                "ok": true,
                "item_id": item_id.to_string(),
                "pose_preset": cfg.pose_preset,
                "evaluated_triangles": evaluated.triangle_count(),
                "morph_weights": cfg.morph_weights
            })))
        }
        "retarget_bvh_vmc" => {
            let item_id = parse_uuid(args, "item_id")?;
            let mut cfg = {
                let scene = guard.project.active_scene().ok_or("no active scene")?;
                scene
                    .layers
                    .iter()
                    .flat_map(|l| l.items.iter())
                    .find(|it| it.id == item_id)
                    .and_then(|it| match &it.kind {
                        ItemKind::SkinnedCharacter3D { config } => Some((**config).clone()),
                        _ => None,
                    })
                    .unwrap_or_default()
            };
            let bvh_clip = if let Some(bvh_txt) = args.get("bvh_text").and_then(Value::as_str) {
                Some(parse_bvh(bvh_txt)?)
            } else {
                Some(parse_bvh(&ve_core::builtin_sample_bvh(
                    ve_core::MocapPreset::WalkCycle,
                ))?)
            };
            let sample_frame = args
                .get("sample_frame")
                .and_then(Value::as_u64)
                .unwrap_or(0) as usize;
            let vmc_demo = ve_core::VmcTrackFrame {
                time: RationalTime::ZERO,
                shapes: ve_core::VtuberBlendShapes {
                    head_yaw_deg: 10.0,
                    head_pitch_deg: -4.0,
                    head_roll_deg: 2.0,
                    blink_l: 0.15,
                    blink_r: 0.15,
                    mouth_open: 0.6,
                    mouth_smile: 0.75,
                    ..ve_core::VtuberBlendShapes::default()
                },
            };
            let updated_channels = retarget_bvh_and_vmc_to_skinned_3d(
                bvh_clip.as_ref(),
                Some(&vmc_demo),
                &mut cfg,
                sample_frame,
            );
            cfg.pose_preset = SkinnedCharPosePreset::CustomPose;
            guard
                .bus
                .execute(
                    &mut guard.project,
                    EditCommand::SetSkinnedCharacter3D {
                        item_id,
                        config: Box::new(cfg.clone()),
                    },
                    CommandSource::Mcp,
                    None,
                )
                .map_err(|e| e.to_string())?;
            Ok(mcp_text(&json!({
                "ok": true,
                "item_id": item_id.to_string(),
                "updated_channels": updated_channels,
                "bone_rotations": cfg.bone_rotations_deg.len(),
                "morph_weights": cfg.morph_weights
            })))
        }
        "export_glb" => {
            let preset = args
                .get("preset")
                .and_then(Value::as_str)
                .map(parse_skinned_preset)
                .unwrap_or(SkinnedCharPreset::StylizedVtuberVrm);
            let mesh = build_humanoid_skinned_mesh(preset);
            let glb = encode_skinned_mesh_to_glb(&mesh);
            let saved_path = if let Some(p) = args.get("output_glb_path").and_then(Value::as_str) {
                std::fs::write(p, &glb).map_err(|e| format!("failed to write GLB: {e}"))?;
                Some(p.to_string())
            } else if let Some(ref folder) = guard.folder {
                let p = folder
                    .root()
                    .join("exports")
                    .join("skinned_character_v13.glb");
                if let Some(parent) = p.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                std::fs::write(&p, &glb).map_err(|e| format!("failed to write GLB: {e}"))?;
                Some(p.display().to_string())
            } else {
                None
            };
            Ok(mcp_text(&json!({
                "ok": true,
                "glb_bytes": glb.len(),
                "bone_count": mesh.bones.len(),
                "morph_target_count": mesh.morph_targets.len(),
                "saved_path": saved_path
            })))
        }
        other => Err(format!(
            "unknown animate_skinned_3d_character action: {other}"
        )),
    }
}

fn call_visual_wgsl_shader_graph(guard: &mut EditorSession, args: &Value) -> Result<Value, String> {
    let action = args
        .get("action")
        .and_then(Value::as_str)
        .unwrap_or("status");

    match action {
        "status" => {
            let scene = guard.project.active_scene().ok_or("no active scene")?;
            let checks = validate_all_builtin_wgsl_shaders();
            Ok(mcp_text(&json!({
                "ok": true,
                "volumetric_vfx": scene.volumetric_vfx,
                "visual_shader_graph_enabled": scene.visual_shader_graph.enabled,
                "visual_shader_preset": scene.visual_shader_graph.preset,
                "shader_node_count": scene.visual_shader_graph.nodes.len(),
                "builtin_wgsl_count": checks.len(),
                "all_builtin_wgsl_valid": checks.iter().all(|c| c.valid)
            })))
        }
        "set_volumetric" => {
            let mut cfg = guard
                .project
                .active_scene()
                .ok_or("no active scene")?
                .volumetric_vfx
                .clone();
            if let Some(p) = args.get("volumetric_preset").and_then(Value::as_str) {
                cfg = VolumetricVfxConfig::from_preset(parse_volumetric_preset(p));
            }
            if let Some(en) = args.get("enabled").and_then(Value::as_bool) {
                cfg.enabled = en;
            }
            if let Some(d) = args.get("density").and_then(Value::as_f64) {
                cfg.density = d as f32;
            }
            if let Some(g) = args.get("scattering_g").and_then(Value::as_f64) {
                cfg.scattering_g = g as f32;
            }
            if let Some(steps) = args.get("ray_steps").and_then(Value::as_u64) {
                cfg.ray_steps = steps as u32;
            }
            if let Some(lc) = args.get("laser_count").and_then(Value::as_u64) {
                cfg.laser_count = lc as u32;
            }
            if let Some(inten) = args.get("intensity").and_then(Value::as_f64) {
                cfg.intensity = inten as f32;
            }
            guard
                .bus
                .execute(
                    &mut guard.project,
                    EditCommand::SetVolumetricVfx {
                        volumetric_vfx: cfg.clone(),
                    },
                    CommandSource::Mcp,
                    None,
                )
                .map_err(|e| e.to_string())?;
            Ok(mcp_text(&json!({ "ok": true, "volumetric_vfx": cfg })))
        }
        "apply_shader_preset" => {
            let preset = args
                .get("shader_preset")
                .and_then(Value::as_str)
                .map(parse_shader_preset)
                .unwrap_or(ShaderGraphPreset::EnergyShieldHex);
            let mut graph = VisualShaderGraphConfig::from_preset(preset);
            if let Some(en) = args.get("enabled").and_then(Value::as_bool) {
                graph.enabled = en;
            }
            if let Some(op) = args.get("blend_opacity").and_then(Value::as_f64) {
                graph.blend_opacity = op as f32;
            }
            let (wgsl, valid) = compile_and_validate_visual_shader_graph(&graph)?;
            guard
                .bus
                .execute(
                    &mut guard.project,
                    EditCommand::SetVisualShaderGraph {
                        visual_shader_graph: graph.clone(),
                    },
                    CommandSource::Mcp,
                    None,
                )
                .map_err(|e| e.to_string())?;
            Ok(mcp_text(&json!({
                "ok": true,
                "preset": graph.preset,
                "node_count": graph.nodes.len(),
                "naga_valid": valid,
                "wgsl_bytes": wgsl.len()
            })))
        }
        "add_shader_node" => {
            let mut graph = guard
                .project
                .active_scene()
                .ok_or("no active scene")?
                .visual_shader_graph
                .clone();
            if graph.nodes.is_empty() {
                graph = VisualShaderGraphConfig::from_preset(ShaderGraphPreset::WatercolorPaint);
            }
            let node_id = args
                .get("node_id")
                .and_then(Value::as_str)
                .unwrap_or("fx_custom")
                .to_string();
            let op = args
                .get("node_op")
                .and_then(Value::as_str)
                .unwrap_or("posterize");
            let a = finite_clamped(args.get("param_a"), 8.0, 0.1, 720.0) as f32;
            let b = finite_clamped(args.get("param_b"), 0.5, 0.0, 3.0) as f32;
            let kind = match op {
                "crt_scanline" => ShaderNodeKind::CrtScanline {
                    lines: a.clamp(32.0, 720.0),
                    strength: b.clamp(0.0, 1.0),
                },
                "hex_shield" => ShaderNodeKind::HexShield {
                    scale: a.clamp(4.0, 48.0),
                    glow: b.clamp(0.1, 2.0),
                },
                "noise2d" => ShaderNodeKind::Noise2D {
                    scale: a.clamp(2.0, 64.0),
                },
                "fresnel_rim" => ShaderNodeKind::FresnelRim {
                    power: a.clamp(0.5, 6.0),
                    color: RgbaColor {
                        r: 0.35,
                        g: 0.85,
                        b: 1.0,
                        a: 1.0,
                    },
                },
                "sin_wave" => ShaderNodeKind::SinWave {
                    freq: a.clamp(2.0, 120.0),
                    amp: b.clamp(0.1, 1.5),
                },
                _ => ShaderNodeKind::Posterize {
                    levels: a.clamp(2.0, 24.0),
                },
            };
            graph.nodes.retain(|n| n.id != node_id);
            graph.nodes.push(ShaderGraphNode {
                id: node_id.clone(),
                label: format!("Custom {op}"),
                position: [310.0, 210.0],
                kind,
            });
            if matches!(op, "posterize" | "crt_scanline") {
                graph.links.retain(|l| l.to_node != node_id);
                graph.links.push(ShaderGraphLink {
                    from_node: "src".into(),
                    to_node: node_id.clone(),
                    to_port: "in".into(),
                });
            }
            graph.enabled = true;
            let (wgsl, valid) = compile_and_validate_visual_shader_graph(&graph)?;
            guard
                .bus
                .execute(
                    &mut guard.project,
                    EditCommand::SetVisualShaderGraph {
                        visual_shader_graph: graph.clone(),
                    },
                    CommandSource::Mcp,
                    None,
                )
                .map_err(|e| e.to_string())?;
            Ok(mcp_text(&json!({
                "ok": true,
                "node_id": node_id,
                "node_count": graph.nodes.len(),
                "naga_valid": valid,
                "wgsl_bytes": wgsl.len()
            })))
        }
        "compile_validate_wgsl" => {
            let graph = guard
                .project
                .active_scene()
                .ok_or("no active scene")?
                .visual_shader_graph
                .clone();
            let effective = if graph.nodes.is_empty() {
                VisualShaderGraphConfig::from_preset(ShaderGraphPreset::WatercolorPaint)
            } else {
                graph
            };
            let (wgsl, valid) = compile_and_validate_visual_shader_graph(&effective)?;
            let builtin = validate_all_builtin_wgsl_shaders();
            Ok(mcp_text(&json!({
                "ok": true,
                "naga_valid": valid,
                "wgsl_source": wgsl,
                "builtin_wgsl_count": builtin.len(),
                "all_builtin_valid": builtin.iter().all(|c| c.valid)
            })))
        }
        "save_hot_shader" => {
            let mut graph = guard
                .project
                .active_scene()
                .ok_or("no active scene")?
                .visual_shader_graph
                .clone();
            if graph.nodes.is_empty() {
                graph = VisualShaderGraphConfig::from_preset(ShaderGraphPreset::EnergyShieldHex);
            }
            let (wgsl, valid) = compile_and_validate_visual_shader_graph(&graph)?;
            let fname = args
                .get("shader_filename")
                .and_then(Value::as_str)
                .unwrap_or("visual_graph_v13.wgsl");
            let safe_name = std::path::Path::new(fname)
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("visual_graph_v13.wgsl");
            let saved_path = if let Some(ref folder) = guard.folder {
                let dir = folder.root().join("shaders");
                let _ = std::fs::create_dir_all(&dir);
                let out_path = dir.join(safe_name);
                std::fs::write(&out_path, &wgsl)
                    .map_err(|e| format!("failed to write hot shader: {e}"))?;
                Some(out_path.display().to_string())
            } else {
                None
            };
            graph.sync_hot_shader_filename = Some(safe_name.into());
            guard
                .bus
                .execute(
                    &mut guard.project,
                    EditCommand::SetVisualShaderGraph {
                        visual_shader_graph: graph,
                    },
                    CommandSource::Mcp,
                    None,
                )
                .map_err(|e| e.to_string())?;
            Ok(mcp_text(&json!({
                "ok": true,
                "naga_valid": valid,
                "shader_filename": safe_name,
                "saved_path": saved_path
            })))
        }
        other => Err(format!(
            "unknown build_visual_wgsl_shader_graph action: {other}"
        )),
    }
}

fn call_voronoi_fracture_and_coupling(
    guard: &mut EditorSession,
    fps: FrameRate,
    args: &Value,
) -> Result<Value, String> {
    let action = args
        .get("action")
        .and_then(Value::as_str)
        .unwrap_or("status");

    match action {
        "status" => {
            let scene = guard.project.active_scene().ok_or("no active scene")?;
            let items: Vec<Value> = scene
                .layers
                .iter()
                .enumerate()
                .flat_map(|(li, layer)| {
                    layer.items.iter().filter_map(move |it| match &it.kind {
                        ItemKind::VoronoiFracture { config } => Some(json!({
                            "item_id": it.id.to_string(),
                            "name": it.name,
                            "layer_index": li,
                            "preset": config.preset,
                            "cell_count": config.cell_count,
                            "blast_force": config.blast_force,
                            "impact_time_sec": config.impact_time_sec
                        })),
                        _ => None,
                    })
                })
                .collect();
            Ok(mcp_text(&json!({
                "ok": true,
                "fracture_item_count": items.len(),
                "fluid_coupling": scene.fluid_coupling,
                "items": items
            })))
        }
        "add_fracture" => {
            let layer_index = args.get("layer_index").and_then(Value::as_u64).unwrap_or(0) as usize;
            let start_t = parse_time_arg(args, "start_frame", "start_sec", fps, RationalTime::ZERO);
            let dur_t = parse_time_arg(
                args,
                "duration_frames",
                "duration_sec",
                fps,
                RationalTime::from_seconds(4.0),
            );
            let preset = args
                .get("preset")
                .and_then(Value::as_str)
                .map(parse_fracture_preset)
                .unwrap_or(VoronoiFracturePreset::GlassShatter);
            let mut cfg = VoronoiFractureConfig::from_preset(preset);
            if let Some(s) = args.get("seed").and_then(Value::as_u64) {
                cfg.seed = s;
            }
            if let Some(c) = args.get("cell_count").and_then(Value::as_u64) {
                cfg.cell_count = c as u32;
            }
            if let Some(ix) = args.get("impact_x").and_then(Value::as_f64) {
                cfg.impact_center[0] = ix as f32;
            }
            if let Some(iy) = args.get("impact_y").and_then(Value::as_f64) {
                cfg.impact_center[1] = iy as f32;
            }
            if let Some(it) = args.get("impact_time_sec").and_then(Value::as_f64) {
                cfg.impact_time_sec = it as f32;
            }
            if let Some(bf) = args.get("blast_force").and_then(Value::as_f64) {
                cfg.blast_force = bf as f32;
            }
            if let Some(g) = args.get("gravity_px_s2").and_then(Value::as_f64) {
                cfg.gravity_px_s2 = g as f32;
            }
            if let Some(ed) = args.get("extrude_3d_depth").and_then(Value::as_f64) {
                cfg.extrude_3d_depth = ed as f32;
            }
            let item_name = args
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or("Voronoi Fracture");
            let (sw, sh) = {
                let s = guard.project.active_scene().ok_or("no active scene")?;
                (s.width as f32, s.height as f32)
            };
            let mut item = TimelineItem::new(
                item_name,
                start_t,
                dur_t,
                ItemKind::VoronoiFracture {
                    config: Box::new(cfg.clone()),
                },
            );
            item.transform.x = sw * 0.5;
            item.transform.y = sh * 0.5;
            let item_id = item.id;
            guard
                .bus
                .execute(
                    &mut guard.project,
                    EditCommand::AddObject { layer_index, item },
                    CommandSource::Mcp,
                    None,
                )
                .map_err(|e| e.to_string())?;
            let cells = generate_voronoi_cells_2d(cfg.seed, cfg.cell_count, cfg.impact_center);
            let total_area: f32 = cells.iter().map(|c| c.area).sum();
            Ok(mcp_text(&json!({
                "ok": true,
                "item_id": item_id.to_string(),
                "generated_cells": cells.len(),
                "total_partition_area": total_area
            })))
        }
        "update_fracture" => {
            let item_id = parse_uuid(args, "item_id")?;
            let mut cfg = {
                let scene = guard.project.active_scene().ok_or("no active scene")?;
                scene
                    .layers
                    .iter()
                    .flat_map(|l| l.items.iter())
                    .find(|it| it.id == item_id)
                    .and_then(|it| match &it.kind {
                        ItemKind::VoronoiFracture { config } => Some((**config).clone()),
                        _ => None,
                    })
                    .unwrap_or_default()
            };
            if let Some(p) = args.get("preset").and_then(Value::as_str) {
                cfg = VoronoiFractureConfig::from_preset(parse_fracture_preset(p));
            }
            if let Some(c) = args.get("cell_count").and_then(Value::as_u64) {
                cfg.cell_count = c as u32;
            }
            if let Some(bf) = args.get("blast_force").and_then(Value::as_f64) {
                cfg.blast_force = bf as f32;
            }
            if let Some(it) = args.get("impact_time_sec").and_then(Value::as_f64) {
                cfg.impact_time_sec = it as f32;
            }
            guard
                .bus
                .execute(
                    &mut guard.project,
                    EditCommand::SetVoronoiFracture {
                        item_id,
                        config: Box::new(cfg.clone()),
                    },
                    CommandSource::Mcp,
                    None,
                )
                .map_err(|e| e.to_string())?;
            Ok(mcp_text(&json!({
                "ok": true,
                "item_id": item_id.to_string(),
                "config": cfg
            })))
        }
        "configure_fluid_coupling" => {
            let mut coupling = guard
                .project
                .active_scene()
                .ok_or("no active scene")?
                .fluid_coupling
                .clone();
            if let Some(en) = args.get("fluid_coupling_enabled").and_then(Value::as_bool) {
                coupling.enabled = en;
            } else {
                coupling.enabled = true;
            }
            if let Some(g) = args.get("wind_drag_gain").and_then(Value::as_f64) {
                coupling.wind_drag_gain = g as f32;
            }
            if let Some(l) = args.get("turbulence_lift").and_then(Value::as_f64) {
                coupling.turbulence_lift = l as f32;
            }
            if let Some(ac) = args.get("affect_cloth").and_then(Value::as_bool) {
                coupling.affect_cloth = ac;
            }
            if let Some(af) = args.get("affect_fracture").and_then(Value::as_bool) {
                coupling.affect_fracture = af;
            }
            guard
                .bus
                .execute(
                    &mut guard.project,
                    EditCommand::SetFluidCoupling {
                        fluid_coupling: coupling.clone(),
                    },
                    CommandSource::Mcp,
                    None,
                )
                .map_err(|e| e.to_string())?;
            Ok(mcp_text(&json!({
                "ok": true,
                "fluid_coupling": coupling
            })))
        }
        "evaluate_shards" => {
            let preset = args
                .get("preset")
                .and_then(Value::as_str)
                .map(parse_fracture_preset)
                .unwrap_or(VoronoiFracturePreset::TitleExplosion);
            let cfg = VoronoiFractureConfig::from_preset(preset);
            let eval_t = args
                .get("eval_time_sec")
                .and_then(Value::as_f64)
                .unwrap_or(0.9) as f32;
            let fluid = FluidSimConfig::default();
            let shards = simulate_voronoi_fracture_at_time(&cfg, Some(&fluid), eval_t);
            let max_speed = shards
                .iter()
                .map(|s| s.vel_px[0].hypot(s.vel_px[1]))
                .fold(0.0f32, f32::max);
            Ok(mcp_text(&json!({
                "ok": true,
                "eval_time_sec": eval_t,
                "shard_count": shards.len(),
                "max_shard_speed_px_s": max_speed
            })))
        }
        "bake_keyframes" => {
            let item_id = parse_uuid(args, "item_id")?;
            let (cfg, start_sec, dur_sec) = {
                let scene = guard.project.active_scene().ok_or("no active scene")?;
                let it = scene
                    .layers
                    .iter()
                    .flat_map(|l| l.items.iter())
                    .find(|it| it.id == item_id)
                    .ok_or("item not found")?;
                let c = match &it.kind {
                    ItemKind::VoronoiFracture { config } => (**config).clone(),
                    _ => VoronoiFractureConfig::default(),
                };
                (c, it.start.as_seconds(), it.duration.as_seconds())
            };
            let cmd = build_fracture_bake_keyframes_command(item_id, &cfg, start_sec, dur_sec, fps);
            guard
                .bus
                .execute(&mut guard.project, cmd, CommandSource::Mcp, None)
                .map_err(|e| e.to_string())?;
            Ok(mcp_text(&json!({
                "ok": true,
                "item_id": item_id.to_string(),
                "baked_keyframes": 13
            })))
        }
        other => Err(format!(
            "unknown simulate_voronoi_fracture_and_coupled_physics action: {other}"
        )),
    }
}

fn call_exr_multichannel_relight(guard: &mut EditorSession, args: &Value) -> Result<Value, String> {
    let action = args
        .get("action")
        .and_then(Value::as_str)
        .unwrap_or("status");

    match action {
        "status" => {
            let scene = guard.project.active_scene().ok_or("no active scene")?;
            Ok(mcp_text(&json!({
                "ok": true,
                "photo_relight": scene.photo_relight,
                "node_graph_enabled": scene.node_graph.enabled,
                "node_count": scene.node_graph.nodes.len()
            })))
        }
        "configure_relight" => {
            let mut cfg = guard
                .project
                .active_scene()
                .ok_or("no active scene")?
                .photo_relight
                .clone();
            if let Some(en) = args.get("enabled").and_then(Value::as_bool) {
                cfg.enabled = en;
            } else {
                cfg.enabled = true;
            }
            if let Some(path) = args.get("exr_path").and_then(Value::as_str) {
                cfg.exr_path = if path.trim().is_empty() {
                    None
                } else {
                    Some(path.into())
                };
            }
            if cfg.lights.is_empty() {
                cfg.lights.push(RelightLight3D::default());
            }
            if let Some(lx) = args.get("light_x").and_then(Value::as_f64) {
                cfg.lights[0].position_norm[0] = lx as f32;
            }
            if let Some(ly) = args.get("light_y").and_then(Value::as_f64) {
                cfg.lights[0].position_norm[1] = ly as f32;
            }
            if let Some(lz) = args.get("light_z").and_then(Value::as_f64) {
                cfg.lights[0].position_norm[2] = lz as f32;
            }
            if let Some(li) = args.get("light_intensity").and_then(Value::as_f64) {
                cfg.lights[0].intensity = li as f32;
            }
            if let Some(amb) = args.get("ambient_strength").and_then(Value::as_f64) {
                cfg.ambient_strength = amb as f32;
            }
            if let Some(ns) = args.get("normal_strength").and_then(Value::as_f64) {
                cfg.normal_strength = ns as f32;
            }
            if let Some(fz) = args.get("depth_focus_z").and_then(Value::as_f64) {
                cfg.depth_focus_z = fz as f32;
            }
            if let Some(bk) = args.get("depth_bokeh_strength").and_then(Value::as_f64) {
                cfg.depth_bokeh_strength = bk as f32;
            }
            if let Some(fg) = args.get("depth_fog_strength").and_then(Value::as_f64) {
                cfg.depth_fog_strength = fg as f32;
            }
            guard
                .bus
                .execute(
                    &mut guard.project,
                    EditCommand::SetPhotoRelight {
                        photo_relight: cfg.clone(),
                    },
                    CommandSource::Mcp,
                    None,
                )
                .map_err(|e| e.to_string())?;
            Ok(mcp_text(&json!({ "ok": true, "photo_relight": cfg })))
        }
        "export_sample_exr" => {
            let w = args.get("width").and_then(Value::as_u64).unwrap_or(160) as u32;
            let h = args.get("height").and_then(Value::as_u64).unwrap_or(90) as u32;
            let comp = match args.get("compression").and_then(Value::as_str) {
                Some("none") => ExrCompressionMode::None,
                _ => ExrCompressionMode::Rle,
            };
            let mut frame = ExrMultiChannelFrame::synthetic_studio_sphere(w, h);
            frame.compression = comp;
            let bytes = encode_openexr_half_multichannel(&frame)?;
            let saved_path = if let Some(p) = args.get("exr_path").and_then(Value::as_str) {
                std::fs::write(p, &bytes).map_err(|e| format!("failed to write EXR: {e}"))?;
                Some(p.to_string())
            } else if let Some(ref folder) = guard.folder {
                let p = folder
                    .root()
                    .join("exports")
                    .join("gbuffer_multichannel.exr");
                if let Some(parent) = p.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                std::fs::write(&p, &bytes).map_err(|e| format!("failed to write EXR: {e}"))?;
                Some(p.display().to_string())
            } else {
                None
            };
            Ok(mcp_text(&json!({
                "ok": true,
                "width": frame.width,
                "height": frame.height,
                "compression": comp,
                "channels": ["A", "B", "G", "N.x", "N.y", "N.z", "R", "Z"],
                "exr_bytes": bytes.len(),
                "saved_path": saved_path
            })))
        }
        "inspect_exr" => {
            let path = args
                .get("exr_path")
                .and_then(Value::as_str)
                .ok_or("missing exr_path")?;
            let bytes = std::fs::read(path).map_err(|e| format!("failed to read EXR: {e}"))?;
            let decoded = decode_openexr_half_multichannel(&bytes)?;
            let min_z = decoded
                .depth_z
                .iter()
                .copied()
                .fold(f32::INFINITY, f32::min);
            let max_z = decoded
                .depth_z
                .iter()
                .copied()
                .fold(f32::NEG_INFINITY, f32::max);
            Ok(mcp_text(&json!({
                "ok": true,
                "width": decoded.width,
                "height": decoded.height,
                "compression": decoded.compression,
                "pixel_count": decoded.beauty_rgba.len(),
                "depth_z_min": min_z,
                "depth_z_max": max_z
            })))
        }
        "add_relight_nodes_to_graph" => {
            let scene = guard.project.active_scene().ok_or("no active scene")?;
            let mut graph = if scene.node_graph.nodes.is_empty() {
                ve_core::NodeCompositeGraph::from_scene_layers(scene)
            } else {
                scene.node_graph.clone()
            };
            let ch = args
                .get("channel")
                .and_then(Value::as_str)
                .map(parse_exr_channel)
                .unwrap_or(ExrChannelKind::BeautyRgba);
            let exr_path = args
                .get("exr_path")
                .and_then(Value::as_str)
                .map(ToOwned::to_owned);
            let exr_id = graph.add_node(CompositeNode::new(
                "EXR Multi-Channel",
                [120.0, 260.0],
                CompositeNodeKind::ExrChannelExtract {
                    exr_path,
                    channel: ch,
                },
            ));
            let relight_id = graph.add_node(CompositeNode::new(
                "3D Relight & Z-Bokeh",
                [360.0, 260.0],
                CompositeNodeKind::Relight3D {
                    light_x: args.get("light_x").and_then(Value::as_f64).unwrap_or(0.32) as f32,
                    light_y: args.get("light_y").and_then(Value::as_f64).unwrap_or(0.28) as f32,
                    light_z: args.get("light_z").and_then(Value::as_f64).unwrap_or(0.6) as f32,
                    intensity: args
                        .get("light_intensity")
                        .and_then(Value::as_f64)
                        .unwrap_or(1.4) as f32,
                    color: RgbaColor {
                        r: 1.0,
                        g: 0.88,
                        b: 0.72,
                        a: 1.0,
                    },
                    depth_focus_z: args
                        .get("depth_focus_z")
                        .and_then(Value::as_f64)
                        .unwrap_or(1.6) as f32,
                    bokeh_strength: args
                        .get("depth_bokeh_strength")
                        .and_then(Value::as_f64)
                        .unwrap_or(0.3) as f32,
                },
            ));
            let _ = graph.connect(exr_id, "out", relight_id, "in");
            if let Some(out_id) = graph.output_node_id() {
                graph.connections.retain(|c| c.to_node != out_id);
                let _ = graph.connect(relight_id, "out", out_id, "in");
            }
            graph.enabled = true;
            let node_count = graph.nodes.len();
            guard
                .bus
                .execute(
                    &mut guard.project,
                    EditCommand::SetNodeGraph { graph },
                    CommandSource::Mcp,
                    None,
                )
                .map_err(|e| e.to_string())?;
            Ok(mcp_text(&json!({
                "ok": true,
                "exr_node_id": exr_id.to_string(),
                "relight_node_id": relight_id.to_string(),
                "node_count": node_count
            })))
        }
        other => Err(format!(
            "unknown composite_exr_multichannel_and_relight action: {other}"
        )),
    }
}

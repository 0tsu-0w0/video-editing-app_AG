//! v16.0「Cinema VFX Studio Pro」(#81〜#84) 内蔵 MCP ツール群
//! （4 ツール / 第 16 ドメイン・全 **128 MCP ツール / 16 ドメイン** 達成！）:
//! 1. `apply_ai_inpaint_and_roto_matte_2` (#81): ローカル AI インペインティング（動画オブジェクト除去）＆ ロトマット 2.0
//! 2. `compose_deep_depth_layers` (#82): マルチレイヤー Deep Compositing（深度サンプル厳密分割マージ＆`.vedeep` 往復）
//! 3. `solve_6dof_slam_and_ar_occlusion` (#83): 6DoF SLAM カメラトラッキング ＆ AR 深度オクルージョン合成
//! 4. `develop_camera_raw_and_debayer` (#84): Camera RAW / CinemaDNG / ARRIRAW 5×5 Malvar-He-Cutler デベイヤ＆ACEScg ログ現像

use super::{Value, json};
use crate::session::EditorSession;
use std::path::PathBuf;
use ve_core::{
    AiInpaintRoto2Config, BayerPattern, CameraRawDevelopConfig, CameraRawProfile, CommandSource,
    DeepCompositingConfig, DeepImage, DeepMergeMode, DeepSample, EditCommand, FrameRate,
    InpaintMethod, InpaintRegion2D, Slam6DofConfig, build_slam_camera_bake_command,
    decode_deep_image_bytes, encode_cinema_dng_raw, encode_deep_image_bytes,
    evaluate_slam_pose_at_time, generate_synthetic_bayer_raw, merge_deep_images,
    parse_cinema_dng_raw, solve_slam_6dof_trajectory,
};
use ve_render::{develop_raw_bayer_frame_to_linear, validate_all_builtin_wgsl_shaders};

pub const DOMAIN_ID: &str = "v160_cinema_vfx_pro";
pub const DOMAIN_LABEL: &str = "v16.0 ローカルAIインペインティング＆ロト2.0・Deep合成・6DoF SLAM・Camera RAWデベイヤ (#81〜#84)";

fn ok_json(v: Value) -> Result<Value, String> {
    let text = serde_json::to_string_pretty(&v).unwrap_or_else(|_| v.to_string());
    Ok(json!({ "content": [{ "type": "text", "text": text }] }))
}

fn parse_inpaint_method(s: Option<&str>) -> Option<InpaintMethod> {
    match s?.to_lowercase().as_str() {
        "spatio_temporal_patch_match" | "patchmatch" => {
            Some(InpaintMethod::SpatioTemporalPatchMatch)
        }
        "edge_guided_diffusion" | "diffusion" => Some(InpaintMethod::EdgeGuidedDiffusion),
        "background_clean_plate" | "clean_plate" => Some(InpaintMethod::BackgroundCleanPlate),
        _ => None,
    }
}

fn parse_deep_mode(s: Option<&str>) -> Option<DeepMergeMode> {
    match s?.to_lowercase().as_str() {
        "volumetric_overlap_split" | "overlap" => Some(DeepMergeMode::VolumetricOverlapSplit),
        "front_to_back_exact" | "exact" => Some(DeepMergeMode::FrontToBackExact),
        "depth_holdout_cut" | "holdout" => Some(DeepMergeMode::DepthHoldoutCut),
        _ => None,
    }
}

fn parse_bayer(s: Option<&str>) -> Option<BayerPattern> {
    match s?.to_lowercase().as_str() {
        "rggb" => Some(BayerPattern::Rggb),
        "bggr" => Some(BayerPattern::Bggr),
        "grbg" => Some(BayerPattern::Grbg),
        "gbrg" => Some(BayerPattern::Gbrg),
        _ => None,
    }
}

fn parse_raw_profile(s: Option<&str>) -> Option<CameraRawProfile> {
    match s?.to_lowercase().as_str() {
        "cinema_dng16" | "cinemadng" | "dng" => Some(CameraRawProfile::CinemaDng16),
        "arri_raw_log_c4" | "arriraw" | "arri" => Some(CameraRawProfile::ArriRawLogC4),
        "red_raw_ipp2" | "red" | "r3d" => Some(CameraRawProfile::RedRawIpp2),
        "sony_venice_xocn" | "sony" | "xocn" => Some(CameraRawProfile::SonyVeniceXocn),
        _ => None,
    }
}

pub fn definitions() -> Vec<Value> {
    vec![
        // 1. #81 apply_ai_inpaint_and_roto_matte_2
        json!({
            "name": "apply_ai_inpaint_and_roto_matte_2",
            "description": "v16.0 #81: ローカル AI インペインティング（動画オブジェクト除去領域の追加・設定）およびトリマップ対応ロトマット 2.0（髪の毛エッジ最適化＆スピル抑制）を制御する。",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "action": { "type": "string", "enum": ["inspect", "configure", "add_region"] },
                    "enabled": { "type": "boolean" },
                    "method": { "type": "string", "enum": ["spatio_temporal_patch_match", "edge_guided_diffusion", "background_clean_plate"] },
                    "search_radius_px": { "type": "integer" },
                    "temporal_blend": { "type": "number" },
                    "roto_matte2_enabled": { "type": "boolean" },
                    "hair_detail_boost": { "type": "number" },
                    "despill_strength": { "type": "number" },
                    "region_name": { "type": "string" },
                    "center_x_norm": { "type": "number" },
                    "center_y_norm": { "type": "number" },
                    "radius_x_norm": { "type": "number" },
                    "radius_y_norm": { "type": "number" }
                },
                "required": ["action"]
            }
        }),
        // 2. #82 compose_deep_depth_layers
        json!({
            "name": "compose_deep_depth_layers",
            "description": "v16.0 #82: マルチレイヤー Deep Compositing（体積重なり厳密分割・深度サンプル合成・.vedeep バイナリ往復検証）を設定・実行する。",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "action": { "type": "string", "enum": ["inspect", "configure", "verify_deep_merge"] },
                    "enabled": { "type": "boolean" },
                    "merge_mode": { "type": "string", "enum": ["volumetric_overlap_split", "front_to_back_exact", "depth_holdout_cut"] },
                    "max_samples_per_pixel": { "type": "integer" },
                    "fog_layer_enabled": { "type": "boolean" },
                    "fog_z_near": { "type": "number" },
                    "fog_z_far": { "type": "number" },
                    "fog_density": { "type": "number" },
                    "depth_slice_viz": { "type": "boolean" },
                    "output_vedeep_path": { "type": "string" }
                },
                "required": ["action"]
            }
        }),
        // 3. #83 solve_6dof_slam_and_ar_occlusion
        json!({
            "name": "solve_6dof_slam_and_ar_occlusion",
            "description": "v16.0 #83: 6DoF SLAM カメラトラッキング解決（疎 3D 点群＋地面平面フィッティング＋1-Undo 軌跡ベイク）および深度ベース AR オクルージョン合成を制御する。",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "action": { "type": "string", "enum": ["inspect", "solve_and_bake", "configure"] },
                    "enabled": { "type": "boolean" },
                    "frame_count": { "type": "integer" },
                    "focal_length_mm": { "type": "number" },
                    "ar_occlusion_enabled": { "type": "boolean" },
                    "occlusion_depth_bias": { "type": "number" },
                    "draw_feature_overlay": { "type": "boolean" },
                    "draw_ground_grid": { "type": "boolean" },
                    "sample_time_sec": { "type": "number" }
                },
                "required": ["action"]
            }
        }),
        // 4. #84 develop_camera_raw_and_debayer
        json!({
            "name": "develop_camera_raw_and_debayer",
            "description": "v16.0 #84: Camera RAW / CinemaDNG / ARRIRAW 互換 5×5 Malvar-He-Cutler デベイヤ（第 14 WGSL シェーダー検証付）、WB/EV/ハイライト復元・ACEScg 変換、および `.dng` バイナリ書き出し・解析を実行する。",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "action": { "type": "string", "enum": ["inspect", "configure", "export_and_debayer_dng"] },
                    "enabled": { "type": "boolean" },
                    "profile": { "type": "string", "enum": ["cinema_dng16", "arri_raw_log_c4", "red_raw_ipp2", "sony_venice_xocn"] },
                    "bayer_pattern": { "type": "string", "enum": ["rggb", "bggr", "grbg", "gbrg"] },
                    "bit_depth": { "type": "integer" },
                    "white_balance_kelvin": { "type": "number" },
                    "tint": { "type": "number" },
                    "exposure_ev": { "type": "number" },
                    "highlight_recovery": { "type": "number" },
                    "shadow_lift": { "type": "number" },
                    "chroma_denoise": { "type": "number" },
                    "output_acescg": { "type": "boolean" },
                    "raw_file_path": { "type": "string" }
                },
                "required": ["action"]
            }
        }),
    ]
}

pub fn try_call(
    session: &mut EditorSession,
    fps: FrameRate,
    name: &str,
    args: &Value,
) -> Option<Result<Value, String>> {
    match name {
        "apply_ai_inpaint_and_roto_matte_2" => Some(handle_inpaint_roto2(session, args)),
        "compose_deep_depth_layers" => Some(handle_deep_compositing(session, args)),
        "solve_6dof_slam_and_ar_occlusion" => Some(handle_slam_6dof(session, fps, args)),
        "develop_camera_raw_and_debayer" => Some(handle_camera_raw(session, args)),
        _ => None,
    }
}

fn handle_inpaint_roto2(session: &mut EditorSession, args: &Value) -> Result<Value, String> {
    let action = args
        .get("action")
        .and_then(Value::as_str)
        .unwrap_or("inspect");
    let mut cfg: AiInpaintRoto2Config = session
        .project
        .active_scene()
        .map(|s| s.vfx_inpaint_roto2.clone())
        .unwrap_or_default();

    let mut mutated = false;
    if action == "configure" || action == "add_region" {
        if let Some(v) = args.get("enabled").and_then(Value::as_bool) {
            cfg.enabled = v;
            mutated = true;
        }
        if let Some(m) = parse_inpaint_method(args.get("method").and_then(Value::as_str)) {
            cfg.method = m;
            mutated = true;
        }
        if let Some(v) = args.get("search_radius_px").and_then(Value::as_u64) {
            cfg.search_radius_px = (v as u32).clamp(4, 64);
            mutated = true;
        }
        if let Some(v) = args.get("temporal_blend").and_then(Value::as_f64) {
            cfg.temporal_blend = (v as f32).clamp(0.0, 1.0);
            mutated = true;
        }
        if let Some(v) = args.get("roto_matte2_enabled").and_then(Value::as_bool) {
            cfg.roto_matte2.enabled = v;
            mutated = true;
        }
        if let Some(v) = args.get("hair_detail_boost").and_then(Value::as_f64) {
            cfg.roto_matte2.hair_detail_boost = (v as f32).clamp(0.0, 1.0);
            mutated = true;
        }
        if let Some(v) = args.get("despill_strength").and_then(Value::as_f64) {
            cfg.roto_matte2.despill_strength = (v as f32).clamp(0.0, 1.0);
            mutated = true;
        }
    }

    if action == "add_region" {
        let id = cfg.regions.len() as u32 + 1;
        cfg.regions.push(InpaintRegion2D {
            id,
            name: args
                .get("region_name")
                .and_then(Value::as_str)
                .unwrap_or("Remove Object")
                .to_string(),
            center_x_norm: args
                .get("center_x_norm")
                .and_then(Value::as_f64)
                .unwrap_or(0.5) as f32,
            center_y_norm: args
                .get("center_y_norm")
                .and_then(Value::as_f64)
                .unwrap_or(0.5) as f32,
            radius_x_norm: args
                .get("radius_x_norm")
                .and_then(Value::as_f64)
                .unwrap_or(0.08) as f32,
            radius_y_norm: args
                .get("radius_y_norm")
                .and_then(Value::as_f64)
                .unwrap_or(0.08) as f32,
            feather_px: 6.0,
            enabled: true,
        });
        cfg.enabled = true;
        mutated = true;
    }

    if mutated {
        session
            .bus
            .execute(
                &mut session.project,
                EditCommand::SetInpaintRoto2 {
                    vfx_inpaint_roto2: cfg.clone(),
                },
                CommandSource::Mcp,
                None,
            )
            .map_err(|e| e.to_string())?;
    }

    ok_json(json!({
        "action": action,
        "region_count": cfg.regions.len(),
        "config": cfg,
    }))
}

fn handle_deep_compositing(session: &mut EditorSession, args: &Value) -> Result<Value, String> {
    let action = args
        .get("action")
        .and_then(Value::as_str)
        .unwrap_or("inspect");
    let mut cfg: DeepCompositingConfig = session
        .project
        .active_scene()
        .map(|s| s.deep_compositing.clone())
        .unwrap_or_default();

    if action == "configure" {
        if let Some(v) = args.get("enabled").and_then(Value::as_bool) {
            cfg.enabled = v;
        }
        if let Some(m) = parse_deep_mode(args.get("merge_mode").and_then(Value::as_str)) {
            cfg.merge_mode = m;
        }
        if let Some(v) = args.get("max_samples_per_pixel").and_then(Value::as_u64) {
            cfg.max_samples_per_pixel = (v as usize).clamp(1, 32);
        }
        if let Some(v) = args.get("fog_layer_enabled").and_then(Value::as_bool) {
            cfg.fog_layer_enabled = v;
        }
        if let Some(v) = args.get("fog_z_near").and_then(Value::as_f64) {
            cfg.fog_z_near = (v as f32).clamp(0.1, 20.0);
        }
        if let Some(v) = args.get("fog_z_far").and_then(Value::as_f64) {
            cfg.fog_z_far = (v as f32).clamp(cfg.fog_z_near + 0.1, 50.0);
        }
        if let Some(v) = args.get("fog_density").and_then(Value::as_f64) {
            cfg.fog_density = (v as f32).clamp(0.0, 0.95);
        }
        if let Some(v) = args.get("depth_slice_viz").and_then(Value::as_bool) {
            cfg.depth_slice_viz = v;
        }
        session
            .bus
            .execute(
                &mut session.project,
                EditCommand::SetDeepCompositing {
                    deep_compositing: cfg.clone(),
                },
                CommandSource::Mcp,
                None,
            )
            .map_err(|e| e.to_string())?;
    }

    let deep_verify = if action == "verify_deep_merge" {
        let mut a = DeepImage::new(8, 8);
        let mut b = DeepImage::new(8, 8);
        for i in 0..64 {
            a.pixels[i].push(DeepSample {
                z_front: cfg.fog_z_near,
                z_back: cfg.fog_z_far,
                r: cfg.fog_color[0] * 0.4,
                g: cfg.fog_color[1] * 0.4,
                b: cfg.fog_color[2] * 0.4,
                a: 0.45,
            });
            b.pixels[i].push(DeepSample {
                z_front: (cfg.fog_z_near + cfg.fog_z_far) * 0.5,
                z_back: (cfg.fog_z_near + cfg.fog_z_far) * 0.5 + 0.15,
                r: 0.85,
                g: 0.25,
                b: 0.2,
                a: 0.85,
            });
        }
        let merged = merge_deep_images(&a, &b, cfg.merge_mode, cfg.max_samples_per_pixel);
        let bytes = encode_deep_image_bytes(&merged);
        let decoded = decode_deep_image_bytes(&bytes)?;
        let out_path = args
            .get("output_vedeep_path")
            .and_then(Value::as_str)
            .map(|p| {
                let pb = PathBuf::from(p);
                let _ = std::fs::write(&pb, &bytes);
                pb.display().to_string()
            });
        json!({
            "merged_total_samples": merged.total_samples(),
            "decoded_total_samples": decoded.total_samples(),
            "vedeep_bytes": bytes.len(),
            "output_path": out_path,
        })
    } else {
        Value::Null
    };

    ok_json(json!({
        "action": action,
        "config": cfg,
        "deep_verify": deep_verify,
    }))
}

fn handle_slam_6dof(
    session: &mut EditorSession,
    fps: FrameRate,
    args: &Value,
) -> Result<Value, String> {
    let action = args
        .get("action")
        .and_then(Value::as_str)
        .unwrap_or("inspect");
    let mut cfg: Slam6DofConfig = session
        .project
        .active_scene()
        .map(|s| s.slam_ar.clone())
        .unwrap_or_default();

    let mut report = Value::Null;
    let mut mutated = false;
    if action == "configure" || action == "solve_and_bake" {
        if let Some(v) = args.get("enabled").and_then(Value::as_bool) {
            cfg.enabled = v;
            mutated = true;
        }
        if let Some(v) = args.get("focal_length_mm").and_then(Value::as_f64) {
            cfg.camera_model.focal_length_mm = (v as f32).clamp(8.0, 300.0);
            mutated = true;
        }
        if let Some(v) = args.get("ar_occlusion_enabled").and_then(Value::as_bool) {
            cfg.ar_occlusion_enabled = v;
            mutated = true;
        }
        if let Some(v) = args.get("occlusion_depth_bias").and_then(Value::as_f64) {
            cfg.occlusion_depth_bias = (v as f32).clamp(-1.0, 2.0);
            mutated = true;
        }
        if let Some(v) = args.get("draw_feature_overlay").and_then(Value::as_bool) {
            cfg.draw_feature_overlay = v;
            mutated = true;
        }
        if let Some(v) = args.get("draw_ground_grid").and_then(Value::as_bool) {
            cfg.draw_ground_grid = v;
            mutated = true;
        }
    }

    if action == "solve_and_bake" {
        let frames = args
            .get("frame_count")
            .and_then(Value::as_u64)
            .map(|v| v as usize)
            .unwrap_or(30);
        let rep = solve_slam_6dof_trajectory(frames, fps, &mut cfg);
        report = serde_json::to_value(&rep).unwrap_or(Value::Null);
        mutated = true;
    }

    if mutated {
        session
            .bus
            .execute(
                &mut session.project,
                build_slam_camera_bake_command(cfg.clone()),
                CommandSource::Mcp,
                None,
            )
            .map_err(|e| e.to_string())?;
    }

    let sample_t = args
        .get("sample_time_sec")
        .and_then(Value::as_f64)
        .unwrap_or(0.5);
    let (pos, ypr) = evaluate_slam_pose_at_time(&cfg, sample_t);

    ok_json(json!({
        "action": action,
        "solve_report": report,
        "sample_pose": {
            "time_sec": sample_t,
            "position": pos,
            "rotation_ypr_deg": ypr,
        },
        "keyframe_count": cfg.keyframes.len(),
        "sparse_point_count": cfg.sparse_points.len(),
        "ground_plane": cfg.ground_plane,
    }))
}

fn handle_camera_raw(session: &mut EditorSession, args: &Value) -> Result<Value, String> {
    let action = args
        .get("action")
        .and_then(Value::as_str)
        .unwrap_or("inspect");
    let mut cfg: CameraRawDevelopConfig = session
        .project
        .active_scene()
        .map(|s| s.camera_raw.clone())
        .unwrap_or_default();

    if action == "configure" || action == "export_and_debayer_dng" {
        if let Some(v) = args.get("enabled").and_then(Value::as_bool) {
            cfg.enabled = v;
        }
        if let Some(p) = parse_raw_profile(args.get("profile").and_then(Value::as_str)) {
            cfg.profile = p;
        }
        if let Some(b) = parse_bayer(args.get("bayer_pattern").and_then(Value::as_str)) {
            cfg.bayer_pattern = b;
        }
        if let Some(v) = args.get("bit_depth").and_then(Value::as_u64) {
            cfg.bit_depth = (v as u8).clamp(10, 16);
        }
        if let Some(v) = args.get("white_balance_kelvin").and_then(Value::as_f64) {
            cfg.white_balance_kelvin = (v as f32).clamp(2000.0, 12000.0);
        }
        if let Some(v) = args.get("tint").and_then(Value::as_f64) {
            cfg.tint = (v as f32).clamp(-1.0, 1.0);
        }
        if let Some(v) = args.get("exposure_ev").and_then(Value::as_f64) {
            cfg.exposure_ev = (v as f32).clamp(-4.0, 4.0);
        }
        if let Some(v) = args.get("highlight_recovery").and_then(Value::as_f64) {
            cfg.highlight_recovery = (v as f32).clamp(0.0, 1.0);
        }
        if let Some(v) = args.get("shadow_lift").and_then(Value::as_f64) {
            cfg.shadow_lift = (v as f32).clamp(0.0, 1.0);
        }
        if let Some(v) = args.get("chroma_denoise").and_then(Value::as_f64) {
            cfg.chroma_denoise = (v as f32).clamp(0.0, 1.0);
        }
        if let Some(v) = args.get("output_acescg").and_then(Value::as_bool) {
            cfg.output_acescg = v;
        }
        if let Some(p) = args.get("raw_file_path").and_then(Value::as_str) {
            cfg.raw_file_path = p.to_string();
        }
        session
            .bus
            .execute(
                &mut session.project,
                EditCommand::SetCameraRawDevelop {
                    camera_raw: cfg.clone(),
                },
                CommandSource::Mcp,
                None,
            )
            .map_err(|e| e.to_string())?;
    }

    let wgsl = validate_all_builtin_wgsl_shaders();
    let dng_summary = if action == "export_and_debayer_dng" {
        let raw = generate_synthetic_bayer_raw(64, 36, cfg.bayer_pattern, cfg.bit_depth);
        let dng_bytes = encode_cinema_dng_raw(&raw);
        let parsed = parse_cinema_dng_raw(&dng_bytes)?;
        let img = develop_raw_bayer_frame_to_linear(&parsed, &cfg);
        let mean_luma = img
            .pixels
            .iter()
            .map(|p| 0.2126 * p.r + 0.7152 * p.g + 0.0722 * p.b)
            .sum::<f32>()
            / img.pixels.len().max(1) as f32;
        let out_path = if !cfg.raw_file_path.trim().is_empty() {
            let pb = PathBuf::from(cfg.raw_file_path.trim());
            let _ = std::fs::write(&pb, &dng_bytes);
            Some(pb.display().to_string())
        } else {
            None
        };
        json!({
            "width": parsed.width,
            "height": parsed.height,
            "bit_depth": parsed.bit_depth,
            "dng_bytes": dng_bytes.len(),
            "developed_mean_luma": (mean_luma * 1000.0).round() / 1000.0,
            "output_path": out_path,
        })
    } else {
        Value::Null
    };

    ok_json(json!({
        "action": action,
        "config": cfg,
        "dng_summary": dng_summary,
        "wgsl_total": wgsl.len(),
        "wgsl_all_valid": wgsl.iter().all(|w| w.valid),
        "version": "24.0.0",
        "roadmap_completed": "116/124"
    }))
}

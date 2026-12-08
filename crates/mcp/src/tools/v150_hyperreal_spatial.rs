//! v15.0「Hyper-Real GPU Engine, 3D Gaussian Splatting & Spatial Atmos Audio」(#77〜#80) 内蔵 MCP ツール群
//! （4 ツール / 第 15 ドメイン・全 **124 MCP ツール / 15 ドメイン** 達成！）:
//! 1. `configure_gpu_surface_present` (#77): GPU プレビュー直結スワップチェーン設定＆フレームペーシング・DMA 削減実測・全 13 WGSL 検証
//! 2. `build_multires_waveform_and_filmstrip` (#78): マルチスレッド非同期フィルムストリップ並列生成＆ 4 段階マルチ解像度波形ピラミッド構築
//! 3. `compose_gaussian_splat_3d_or_nerf` (#79): 3D ガウシアンスプラッティング（3DGS `.ply` 入出力）＆ 簡易 NeRF ボリューム合成アイテム生成・描画検証
//! 4. `mix_spatial_atmos_and_export_adm_bwf` (#80): Dolby Atmos 互換 ADM BWF（`axml`/`chna`）書き出し・検査 ＆ 3D オブジェクト空間ミキサー／バイノーラル HRTF 試聴

use super::{Value, json};
use crate::session::EditorSession;
use std::path::PathBuf;
use uuid::Uuid;
use ve_audio::{
    export_atmos_adm_bwf_file, render_atmos_binaural_preview_stereo,
    render_atmos_multichannel_adm_pcm,
};
use ve_core::{
    AtmosAudioObject, AtmosBedLayout, AtmosTrajectoryPreset, CommandSource, EditCommand, FrameRate,
    GaussianRenderMode, GaussianSplat3DConfig, GaussianSplatPreset, GpuSurfacePresentMode,
    ItemKind, RationalTime, SpatialAtmosConfig, SurfaceColorFormat, TimelineItem,
    build_multires_waveform_pyramid, encode_3dgs_ply_ascii, encode_adm_bwf_wav,
    generate_procedural_3dgs_splats, inspect_adm_bwf_wav, parse_3dgs_ply, resolve_gaussian_splats,
};
use ve_render::{
    benchmark_gpu_surface_present, generate_filmstrip_thumbnails_parallel,
    render_gaussian_splat_3d_item, validate_all_builtin_wgsl_shaders,
};

pub const DOMAIN_ID: &str = "v150_hyperreal_spatial";
pub const DOMAIN_LABEL: &str = "v15.0 GPU 直結プレビュー・並列フィルムストリップ/波形ピラミッド・3DGS/NeRF・Dolby Atmos ADM (#77〜#80)";

fn ok_json(v: Value) -> Result<Value, String> {
    let text = serde_json::to_string_pretty(&v).unwrap_or_else(|_| v.to_string());
    Ok(json!({ "content": [{ "type": "text", "text": text }] }))
}

fn parse_surface_mode(s: Option<&str>) -> Option<GpuSurfacePresentMode> {
    match s?.to_lowercase().as_str() {
        "direct_zero_copy" | "zero_copy" | "direct" => Some(GpuSurfacePresentMode::DirectZeroCopy),
        "triple_buffered_f16" | "triple" => Some(GpuSurfacePresentMode::TripleBufferedF16),
        "cpu_fallback" | "cpu" => Some(GpuSurfacePresentMode::CpuFallback),
        _ => None,
    }
}

fn parse_surface_format(s: Option<&str>) -> Option<SurfaceColorFormat> {
    match s?.to_lowercase().as_str() {
        "rgba16_float" | "rgba16f" | "f16" => Some(SurfaceColorFormat::Rgba16Float),
        "bgra8_unorm_srgb" | "bgra8" | "srgb8" => Some(SurfaceColorFormat::Bgra8UnormSrgb),
        "rgb10a2_unorm" | "rgb10a2" | "hdr10" => Some(SurfaceColorFormat::Rgb10a2Unorm),
        _ => None,
    }
}

fn parse_3dgs_preset(s: Option<&str>) -> GaussianSplatPreset {
    match s.unwrap_or("studio_turntable_gem").to_lowercase().as_str() {
        "neon_cyber_street" | "neon" => GaussianSplatPreset::NeonCyberStreet,
        "floating_botanicals" | "botanical" => GaussianSplatPreset::FloatingBotanicals,
        "neural_cloud_nerf" | "nerf" | "cloud" => GaussianSplatPreset::NeuralCloudNerf,
        _ => GaussianSplatPreset::StudioTurntableGem,
    }
}

fn parse_3dgs_mode(s: Option<&str>) -> Option<GaussianRenderMode> {
    match s?.to_lowercase().as_str() {
        "splat_ellipsoid_3dgs" | "3dgs" | "splat" => Some(GaussianRenderMode::SplatEllipsoid3Dgs),
        "nerf_volume_raymarch" | "nerf" | "raymarch" => {
            Some(GaussianRenderMode::NerfVolumeRaymarch)
        }
        "hybrid_splat_nerf" | "hybrid" => Some(GaussianRenderMode::HybridSplatNerf),
        _ => None,
    }
}

fn parse_bed_layout(s: Option<&str>) -> Option<AtmosBedLayout> {
    match s?.to_lowercase().as_str() {
        "bed714" | "bed_7_1_4" | "7.1.4" | "7_1_4" => Some(AtmosBedLayout::Bed714),
        "bed512" | "bed_5_1_2" | "5.1.2" | "5_1_2" => Some(AtmosBedLayout::Bed512),
        "bed51" | "bed_5_1" | "5.1" | "5_1" => Some(AtmosBedLayout::Bed51),
        "binaural_monitor" | "binaural" => Some(AtmosBedLayout::BinauralMonitor),
        _ => None,
    }
}

fn parse_trajectory(s: Option<&str>) -> AtmosTrajectoryPreset {
    match s.unwrap_or("orbit_listener").to_lowercase().as_str() {
        "static" => AtmosTrajectoryPreset::Static,
        "fly_overhead" | "overhead_flyby" | "flyby" => AtmosTrajectoryPreset::FlyOverhead,
        "front_to_back_sweep" | "front_to_back" => AtmosTrajectoryPreset::FrontToBackSweep,
        "figure_eight" | "figure8" => AtmosTrajectoryPreset::FigureEight,
        _ => AtmosTrajectoryPreset::OrbitListener,
    }
}

pub fn definitions() -> Vec<Value> {
    vec![
        // 1. #77 configure_gpu_surface_present
        json!({
            "name": "configure_gpu_surface_present",
            "description": "v15.0 #77: リアルタイム GPU プレビュー直結スワップチェーン（DirectZeroCopy / TripleBufferedF16 / CpuFallback）の設定・DMA 削減実測ベンチマーク・全 13 本組み込み WGSL Naga 静的検証を実行する。",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "action": {
                        "type": "string",
                        "enum": ["inspect", "configure", "benchmark"]
                    },
                    "enabled": { "type": "boolean" },
                    "mode": {
                        "type": "string",
                        "enum": ["direct_zero_copy", "triple_buffered_f16", "cpu_fallback"]
                    },
                    "surface_format": {
                        "type": "string",
                        "enum": ["rgba16_float", "bgra8_unorm_srgb", "rgb10a2_unorm"]
                    },
                    "vsync_mailbox": { "type": "boolean" },
                    "target_present_hz": { "type": "integer" },
                    "max_frames_in_flight": { "type": "integer" },
                    "hdr_passthrough": { "type": "boolean" },
                    "show_pacing_overlay": { "type": "boolean" },
                    "bench_width": { "type": "integer" },
                    "bench_height": { "type": "integer" }
                },
                "required": ["action"]
            }
        }),
        // 2. #78 build_multires_waveform_and_filmstrip
        json!({
            "name": "build_multires_waveform_and_filmstrip",
            "description": "v15.0 #78: マルチスレッド非同期フィルムストリップサムネイル並列生成（std::thread::scope）およびズーム連動 4 段階マルチ解像度波形ピラミッド（1x/4x/16x/64x）の設定・構築を実行する。",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "action": {
                        "type": "string",
                        "enum": ["inspect", "configure", "generate_filmstrip", "build_waveform_pyramid"]
                    },
                    "filmstrip_enabled": { "type": "boolean" },
                    "thumb_width": { "type": "integer" },
                    "thumb_height": { "type": "integer" },
                    "thumbs_per_clip": { "type": "integer" },
                    "worker_threads": { "type": "integer" },
                    "waveform_pyramid_enabled": { "type": "boolean" },
                    "base_samples_per_bin": { "type": "integer" },
                    "viewport_px": { "type": "integer" },
                    "duration_sec": { "type": "number" }
                },
                "required": ["action"]
            }
        }),
        // 3. #79 compose_gaussian_splat_3d_or_nerf
        json!({
            "name": "compose_gaussian_splat_3d_or_nerf",
            "description": "v15.0 #79: 3D ガウシアンスプラッティング（3DGS `.ply` ASCII/Binary 入出力・EWA 楕円体深度ソート）および簡易 NeRF ボリュームレイマーチアイテムの追加・更新・`.ply` 往復検証・プレビュー描画を実行する。",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "action": {
                        "type": "string",
                        "enum": ["add", "update", "export_ply", "inspect_ply"]
                    },
                    "item_id": { "type": "string" },
                    "layer_index": { "type": "integer" },
                    "name": { "type": "string" },
                    "start_sec": { "type": "number" },
                    "duration_sec": { "type": "number" },
                    "preset": {
                        "type": "string",
                        "enum": ["studio_turntable_gem", "neon_cyber_street", "floating_botanicals", "neural_cloud_nerf"]
                    },
                    "render_mode": {
                        "type": "string",
                        "enum": ["splat_ellipsoid_3dgs", "nerf_volume_raymarch", "hybrid_splat_nerf"]
                    },
                    "ply_path": { "type": "string" },
                    "splat_count": { "type": "integer" },
                    "splat_scale": { "type": "number" },
                    "camera_yaw_deg": { "type": "number" },
                    "camera_pitch_deg": { "type": "number" },
                    "camera_distance": { "type": "number" },
                    "orbit_speed_deg_s": { "type": "number" },
                    "nerf_raymarch_steps": { "type": "integer" }
                },
                "required": ["action"]
            }
        }),
        // 4. #80 mix_spatial_atmos_and_export_adm_bwf
        json!({
            "name": "mix_spatial_atmos_and_export_adm_bwf",
            "description": "v15.0 #80: Dolby Atmos 互換 ADM BWF（`bext`/`axml`/`chna` チャンク付き 7.1.4・5.1.2・5.1 WAV）書き出し・検査 ＆ 最大 16 個の 3D オーディオオブジェクト空間ミキサー／バイノーラル HRTF 試聴を制御する。",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "action": {
                        "type": "string",
                        "enum": ["inspect", "configure", "add_object", "binaural_preview", "export_adm_bwf"]
                    },
                    "enabled": { "type": "boolean" },
                    "bed_layout": {
                        "type": "string",
                        "enum": ["bed_7_1_4", "bed_5_1_2", "bed_5_1"]
                    },
                    "binaural_monitor_enabled": { "type": "boolean" },
                    "room_size_m": { "type": "number" },
                    "head_radius_cm": { "type": "number" },
                    "master_gain_db": { "type": "number" },
                    "programme_name": { "type": "string" },
                    "object_name": { "type": "string" },
                    "trajectory": {
                        "type": "string",
                        "enum": ["orbit_clockwise", "overhead_flyby", "figure_eight", "custom_keyframes"]
                    },
                    "orbit_speed_hz": { "type": "number" },
                    "elevation": { "type": "number" },
                    "duration_sec": { "type": "number" },
                    "output_path": { "type": "string" }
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
        "configure_gpu_surface_present" => Some(handle_gpu_surface_present(session, args)),
        "build_multires_waveform_and_filmstrip" => Some(handle_multires_pyramid(session, args)),
        "compose_gaussian_splat_3d_or_nerf" => Some(handle_gaussian_splat_3d(session, args)),
        "mix_spatial_atmos_and_export_adm_bwf" => Some(handle_spatial_atmos(session, args)),
        _ => None,
    }
}

fn handle_gpu_surface_present(session: &mut EditorSession, args: &Value) -> Result<Value, String> {
    let action = args
        .get("action")
        .and_then(Value::as_str)
        .unwrap_or("inspect");

    if action == "configure" {
        let mut cfg = session.project.gpu_surface.clone();
        if let Some(v) = args.get("enabled").and_then(Value::as_bool) {
            cfg.enabled = v;
        }
        if let Some(m) = parse_surface_mode(args.get("mode").and_then(Value::as_str)) {
            cfg.mode = m;
        }
        if let Some(f) = parse_surface_format(args.get("surface_format").and_then(Value::as_str)) {
            cfg.surface_format = f;
        }
        if let Some(v) = args.get("vsync_mailbox").and_then(Value::as_bool) {
            cfg.vsync_mailbox = v;
        }
        if let Some(hz) = args.get("target_present_hz").and_then(Value::as_u64) {
            cfg.target_present_hz = (hz as u32).clamp(24, 240);
        }
        if let Some(fif) = args.get("max_frames_in_flight").and_then(Value::as_u64) {
            cfg.max_frames_in_flight = (fif as u32).clamp(1, 4);
        }
        if let Some(v) = args.get("hdr_passthrough").and_then(Value::as_bool) {
            cfg.hdr_passthrough = v;
        }
        if let Some(v) = args.get("show_pacing_overlay").and_then(Value::as_bool) {
            cfg.show_pacing_overlay = v;
        }
        session
            .bus
            .execute(
                &mut session.project,
                EditCommand::SetGpuSurfacePresent { gpu_surface: cfg },
                CommandSource::Mcp,
                None,
            )
            .map_err(|e| e.to_string())?;
    }

    let bw = args
        .get("bench_width")
        .and_then(Value::as_u64)
        .map(|v| v as u32)
        .unwrap_or(session.project.settings.width);
    let bh = args
        .get("bench_height")
        .and_then(Value::as_u64)
        .map(|v| v as u32)
        .unwrap_or(session.project.settings.height);
    let telemetry = benchmark_gpu_surface_present(bw, bh, &session.project.gpu_surface);
    let wgsl = validate_all_builtin_wgsl_shaders();

    ok_json(json!({
        "action": action,
        "config": session.project.gpu_surface,
        "telemetry": telemetry,
        "wgsl_total": wgsl.len(),
        "wgsl_all_valid": wgsl.iter().all(|w| w.valid),
        "version": "20.0.0",
        "roadmap_completed": "100/108"
    }))
}

fn handle_multires_pyramid(session: &mut EditorSession, args: &Value) -> Result<Value, String> {
    let action = args
        .get("action")
        .and_then(Value::as_str)
        .unwrap_or("inspect");

    if action == "configure" {
        let mut cfg = session.project.media_pyramid.clone();
        if let Some(v) = args
            .get("async_filmstrip_enabled")
            .or_else(|| args.get("filmstrip_enabled"))
            .and_then(Value::as_bool)
        {
            cfg.async_filmstrip_enabled = v;
        }
        if let Some(v) = args.get("thumb_width").and_then(Value::as_u64) {
            cfg.thumb_width = (v as u32).clamp(32, 320);
        }
        if let Some(v) = args.get("thumb_height").and_then(Value::as_u64) {
            cfg.thumb_height = (v as u32).clamp(18, 180);
        }
        if let Some(v) = args.get("thumbs_per_clip").and_then(Value::as_u64) {
            cfg.thumbs_per_clip = (v as usize).clamp(1, 64);
        }
        if let Some(v) = args.get("worker_threads").and_then(Value::as_u64) {
            cfg.worker_threads = (v as usize).clamp(1, 16);
        }
        if let Some(v) = args.get("waveform_mip_levels").and_then(Value::as_u64) {
            cfg.waveform_mip_levels = (v as usize).clamp(1, 4);
        } else if let Some(v) = args
            .get("waveform_pyramid_enabled")
            .and_then(Value::as_bool)
        {
            cfg.waveform_mip_levels = if v { 4 } else { 1 };
        }
        if let Some(v) = args.get("base_samples_per_bin").and_then(Value::as_u64) {
            cfg.base_samples_per_bin = (v as usize).clamp(32, 4096);
        }
        session
            .bus
            .execute(
                &mut session.project,
                EditCommand::SetMediaPyramidConfig { media_pyramid: cfg },
                CommandSource::Mcp,
                None,
            )
            .map_err(|e| e.to_string())?;
    }

    let scene_id = session.project.active_scene_id;
    let filmstrip_slots = if action == "generate_filmstrip" {
        generate_filmstrip_thumbnails_parallel(
            &session.project,
            scene_id,
            &session.project.media_pyramid,
        )
    } else {
        Vec::new()
    };

    let waveform_summary = if action == "build_waveform_pyramid" || action == "inspect" {
        let dur = args
            .get("duration_sec")
            .and_then(Value::as_f64)
            .unwrap_or(2.0)
            .clamp(0.2, 30.0);
        let sr = 48_000u32;
        let frames = (dur * sr as f64).round() as usize;
        let mut mono = Vec::with_capacity(frames);
        for i in 0..frames {
            let t = i as f32 / sr as f32;
            let env = 0.4 + 0.5 * (t * 2.5).sin().abs();
            mono.push((2.0 * std::f32::consts::PI * 220.0 * t).sin() * env);
        }
        let pyr = build_multires_waveform_pyramid(
            &mono,
            sr,
            session.project.media_pyramid.base_samples_per_bin,
        );
        let vp_px = args
            .get("viewport_px")
            .and_then(Value::as_u64)
            .map(|v| v as f64)
            .unwrap_or(320.0);
        let px_per_sec = (vp_px / dur.max(0.1)).max(1.0);
        let (selected_mip, bins) = pyr.query_for_zoom(px_per_sec, 0.0, dur);
        json!({
            "sample_rate": pyr.sample_rate,
            "total_samples": pyr.total_samples,
            "mip_levels": pyr.levels.iter().map(|l| json!({
                "downsample_factor": l.downsample_factor,
                "samples_per_bin": l.samples_per_bin,
                "bin_count": l.bins.len(),
            })).collect::<Vec<_>>(),
            "viewport_selected_mip": selected_mip,
            "viewport_bin_count": bins.len(),
        })
    } else {
        Value::Null
    };

    ok_json(json!({
        "action": action,
        "config": session.project.media_pyramid,
        "filmstrip_count": filmstrip_slots.len(),
        "filmstrip_slots": filmstrip_slots,
        "waveform_pyramid": waveform_summary,
    }))
}

fn handle_gaussian_splat_3d(session: &mut EditorSession, args: &Value) -> Result<Value, String> {
    let action = args.get("action").and_then(Value::as_str).unwrap_or("add");
    let preset = parse_3dgs_preset(args.get("preset").and_then(Value::as_str));

    match action {
        "export_ply" => {
            let count = args
                .get("splat_count")
                .and_then(Value::as_u64)
                .map(|v| v as usize)
                .unwrap_or(96)
                .clamp(8, 2048);
            let splats = generate_procedural_3dgs_splats(preset, count);
            let ply_text = encode_3dgs_ply_ascii(&splats);
            let parsed_back = parse_3dgs_ply(ply_text.as_bytes())?;
            let out_path = args.get("ply_path").and_then(Value::as_str).map(|p| {
                let pb = PathBuf::from(p);
                let _ = std::fs::write(&pb, ply_text.as_bytes());
                pb.display().to_string()
            });
            ok_json(json!({
                "action": "export_ply",
                "preset": preset,
                "exported_splats": splats.len(),
                "roundtrip_parsed_splats": parsed_back.len(),
                "ply_bytes": ply_text.len(),
                "output_path": out_path,
            }))
        }
        "inspect_ply" => {
            let path = args
                .get("ply_path")
                .and_then(Value::as_str)
                .ok_or_else(|| "ply_path is required for inspect_ply".to_string())?;
            let bytes = std::fs::read(path).map_err(|e| format!("failed to read ply: {e}"))?;
            let splats = parse_3dgs_ply(&bytes)?;
            ok_json(json!({
                "action": "inspect_ply",
                "ply_path": path,
                "splat_count": splats.len(),
                "sample_first": splats.first(),
            }))
        }
        "update" => {
            let id_str = args
                .get("item_id")
                .and_then(Value::as_str)
                .ok_or_else(|| "item_id is required for update".to_string())?;
            let item_id = Uuid::parse_str(id_str).map_err(|e| e.to_string())?;
            let mut cfg = session
                .project
                .active_scene()
                .and_then(|s| {
                    s.layers
                        .iter()
                        .flat_map(|l| l.items.iter())
                        .find(|it| it.id == item_id)
                })
                .and_then(|it| match &it.kind {
                    ItemKind::GaussianSplat3D { config } => Some(config.as_ref().clone()),
                    _ => None,
                })
                .ok_or_else(|| "GaussianSplat3D item not found".to_string())?;
            apply_3dgs_args(&mut cfg, args);
            let preview = render_gaussian_splat_3d_item(&cfg, None, 0.25, 160, 120);
            let visible_px = preview.pixels.iter().filter(|p| p.a > 0.08).count();
            let resolved_count = resolve_gaussian_splats(&cfg).len();
            session
                .bus
                .execute(
                    &mut session.project,
                    EditCommand::SetGaussianSplat3D {
                        item_id,
                        config: Box::new(cfg.clone()),
                    },
                    CommandSource::Mcp,
                    None,
                )
                .map_err(|e| e.to_string())?;
            ok_json(json!({
                "action": "update",
                "item_id": item_id.to_string(),
                "resolved_splats": resolved_count,
                "preview_visible_pixels": visible_px,
                "config": cfg,
            }))
        }
        _ => {
            let mut cfg = GaussianSplat3DConfig::from_preset(preset);
            apply_3dgs_args(&mut cfg, args);
            let layer_index = args.get("layer_index").and_then(Value::as_u64).unwrap_or(0) as usize;
            let start_sec = args.get("start_sec").and_then(Value::as_f64).unwrap_or(0.0);
            let dur_sec = args
                .get("duration_sec")
                .and_then(Value::as_f64)
                .unwrap_or(5.0)
                .max(0.2);
            let title = args
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or("3D Gaussian Splat / NeRF");
            let item = TimelineItem::new(
                title,
                RationalTime::from_seconds(start_sec),
                RationalTime::from_seconds(dur_sec),
                ItemKind::GaussianSplat3D {
                    config: Box::new(cfg.clone()),
                },
            );
            let item_id = item.id;
            let preview = render_gaussian_splat_3d_item(&cfg, None, 0.5, 160, 120);
            let visible_px = preview.pixels.iter().filter(|p| p.a > 0.08).count();
            let resolved_count = resolve_gaussian_splats(&cfg).len();
            session
                .bus
                .execute(
                    &mut session.project,
                    EditCommand::AddObject { layer_index, item },
                    CommandSource::Mcp,
                    None,
                )
                .map_err(|e| e.to_string())?;
            ok_json(json!({
                "action": "add",
                "item_id": item_id.to_string(),
                "resolved_splats": resolved_count,
                "preview_visible_pixels": visible_px,
                "config": cfg,
            }))
        }
    }
}

fn apply_3dgs_args(cfg: &mut GaussianSplat3DConfig, args: &Value) {
    if let Some(p) = args.get("preset").and_then(Value::as_str) {
        cfg.preset = parse_3dgs_preset(Some(p));
    }
    if let Some(m) = parse_3dgs_mode(args.get("render_mode").and_then(Value::as_str)) {
        cfg.render_mode = m;
    }
    if let Some(path) = args.get("ply_path").and_then(Value::as_str) {
        cfg.ply_path = path.to_string();
    }
    if let Some(v) = args.get("splat_count").and_then(Value::as_u64) {
        cfg.splat_count = (v as usize).clamp(16, 4096);
    }
    if let Some(v) = args.get("splat_scale").and_then(Value::as_f64) {
        cfg.splat_scale = (v as f32).clamp(0.15, 4.0);
    }
    if let Some(v) = args.get("camera_yaw_deg").and_then(Value::as_f64) {
        cfg.camera_yaw_deg = v as f32;
    }
    if let Some(v) = args.get("camera_pitch_deg").and_then(Value::as_f64) {
        cfg.camera_pitch_deg = (v as f32).clamp(-80.0, 80.0);
    }
    if let Some(v) = args.get("camera_distance").and_then(Value::as_f64) {
        cfg.camera_distance = (v as f32).clamp(1.2, 20.0);
    }
    if let Some(v) = args.get("orbit_speed_deg_s").and_then(Value::as_f64) {
        cfg.orbit_speed_deg_s = (v as f32).clamp(-360.0, 360.0);
    }
    if let Some(v) = args.get("nerf_raymarch_steps").and_then(Value::as_u64) {
        cfg.nerf_raymarch_steps = (v as u32).clamp(8, 48);
    }
}

fn synth_object_mono_tracks(cfg: &SpatialAtmosConfig, duration_sec: f64) -> Vec<Vec<f32>> {
    let sr = cfg.sample_rate.max(8_000) as f32;
    let frames = (duration_sec * sr as f64).round().clamp(160.0, 480_000.0) as usize;
    cfg.objects
        .iter()
        .enumerate()
        .map(|(i, _)| {
            let hz = 220.0 + (i as f32) * 85.0;
            (0..frames)
                .map(|n| {
                    let t = n as f32 / sr;
                    let env = 0.35 + 0.15 * (t * 4.0).sin().abs();
                    (2.0 * std::f32::consts::PI * hz * t).sin() * env
                })
                .collect()
        })
        .collect()
}

fn handle_spatial_atmos(session: &mut EditorSession, args: &Value) -> Result<Value, String> {
    let action = args
        .get("action")
        .and_then(Value::as_str)
        .unwrap_or("inspect");
    let mut cfg: SpatialAtmosConfig = session
        .project
        .active_scene()
        .map(|s| s.spatial_atmos.clone())
        .unwrap_or_default();

    let mut mutated = false;
    if action == "configure" || action == "add_object" {
        if let Some(v) = args.get("enabled").and_then(Value::as_bool) {
            cfg.enabled = v;
            mutated = true;
        }
        if let Some(b) = parse_bed_layout(args.get("bed_layout").and_then(Value::as_str)) {
            cfg.bed_layout = b;
            mutated = true;
        }
        if let Some(v) = args
            .get("binaural_hrtf_monitor")
            .or_else(|| args.get("binaural_monitor_enabled"))
            .and_then(Value::as_bool)
        {
            cfg.binaural_hrtf_monitor = v;
            mutated = true;
        }
        if let Some(v) = args.get("master_lufs_target").and_then(Value::as_f64) {
            cfg.master_lufs_target = (v as f32).clamp(-36.0, -6.0);
            mutated = true;
        }
        if let Some(p) = args.get("programme_name").and_then(Value::as_str) {
            cfg.programme_name = p.to_string();
            mutated = true;
        }
    }

    if action == "add_object" {
        if cfg.objects.len() >= 16 {
            return Err("Atmos spatial object limit (16) reached".to_string());
        }
        let object_id = cfg.objects.len() as u32 + 1;
        let obj_name = args
            .get("object_name")
            .and_then(Value::as_str)
            .unwrap_or("3D Spatial Object")
            .to_string();
        let trajectory = parse_trajectory(args.get("trajectory").and_then(Value::as_str));
        let cycle_sec = args
            .get("cycle_sec")
            .and_then(Value::as_f64)
            .unwrap_or(4.0)
            .clamp(0.5, 60.0) as f32;
        let elevation = args
            .get("elevation")
            .and_then(Value::as_f64)
            .unwrap_or(0.35)
            .clamp(-1.0, 1.0) as f32;
        cfg.objects.push(AtmosAudioObject {
            object_id,
            name: obj_name,
            linked_layer_index: 0,
            position: [0.0, 0.7, elevation],
            gain_db: 0.0,
            spread: 0.2,
            trajectory,
            cycle_sec,
            keyframes: Vec::new(),
        });
        cfg.enabled = true;
        mutated = true;
    }

    if mutated {
        session
            .bus
            .execute(
                &mut session.project,
                EditCommand::SetSpatialAtmos {
                    spatial_atmos: cfg.clone(),
                },
                CommandSource::Mcp,
                None,
            )
            .map_err(|e| e.to_string())?;
    }

    let dur = args
        .get("duration_sec")
        .and_then(Value::as_f64)
        .unwrap_or(0.5)
        .clamp(0.1, 10.0);

    if action == "binaural_preview" {
        let tracks = synth_object_mono_tracks(&cfg, dur);
        let stereo = render_atmos_binaural_preview_stereo(&cfg, &tracks);
        let peak = stereo.iter().fold(0.0_f32, |m, &s| m.max(s.abs()));
        let rms = (stereo.iter().map(|s| s * s).sum::<f32>() / stereo.len().max(1) as f32).sqrt();
        return ok_json(json!({
            "action": "binaural_preview",
            "sample_rate": cfg.sample_rate,
            "duration_sec": dur,
            "stereo_samples": stereo.len(),
            "peak_linear": peak,
            "rms_linear": rms,
            "object_count": cfg.objects.len(),
            "bed_layout": cfg.bed_layout,
        }));
    }

    if action == "export_adm_bwf" {
        let tracks = synth_object_mono_tracks(&cfg, dur);
        if let Some(out_str) = args.get("output_path").and_then(Value::as_str) {
            let out_path = PathBuf::from(out_str);
            let summary = export_atmos_adm_bwf_file(&out_path, &cfg, &tracks)?;
            return ok_json(json!({
                "action": "export_adm_bwf",
                "output_path": out_path.display().to_string(),
                "summary": summary,
            }));
        }
        let (chs, pcm) = render_atmos_multichannel_adm_pcm(&cfg, &tracks);
        let bytes = encode_adm_bwf_wav(&cfg, chs, &pcm)?;
        let summary = inspect_adm_bwf_wav(&bytes)?;
        return ok_json(json!({
            "action": "export_adm_bwf",
            "in_memory_bytes": bytes.len(),
            "summary": summary,
        }));
    }

    let bed_channels = cfg.bed_layout.bed_channel_count();
    let total_adm_channels = bed_channels + cfg.objects.len();
    ok_json(json!({
        "action": action,
        "bed_channels": bed_channels,
        "total_adm_channels": total_adm_channels,
        "config": cfg,
    }))
}

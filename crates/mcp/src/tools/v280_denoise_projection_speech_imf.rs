//! v28.0「Cinema Denoise, 3D Projection, Speech Enhancer & Supplemental IMF」（#129〜#132）MCP 第 28 ドメイン
//!
//! 4 ツール（累計 176 MCP ツール / 28 ドメイン・全 26 本 WGSL シェーダー）:
//! 1. `configure_temporal_nlm_denoise` (#129)
//! 2. `configure_3d_camera_projection_matte` (#130)
//! 3. `enhance_dialogue_speech_deess_dereverb` (#131)
//! 4. `package_supplemental_imp_manifest` (#132)

use crate::EditorSession;
use serde_json::{Value, json};
use ve_core::{
    CommandSource, DenoiseProfile, EditCommand, FrameRate, ImfApplicationProfile,
    ProjectionSurfaceKind, SpeechEnhancePreset, build_supplemental_imp_manifest,
    evaluate_camera_projection_parallax, evaluate_temporal_denoise_report,
    process_spectral_speech_enhancer, synthesize_speech_probe_signal,
};
use ve_render::{TEMPORAL_DENOISE_V280_WGSL, validate_all_builtin_wgsl_shaders, validate_wgsl};

pub const DOMAIN_ID: &str = "v280_denoise_projection_speech_imf";
pub const DOMAIN_LABEL: &str =
    "v28.0 時間軸デノイズ・3Dカメラプロジェクション・対話修復・Supplemental IMP (#129〜#132)";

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
            "name": "configure_temporal_nlm_denoise",
            "description": "v28.0 #129: 時間軸 NLM/ウェーブレットデノイズ＆フィルムデグレインを設定し、26 本目 WGSL シェーダーと MAD ノイズ低減品質を検証する。",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "enabled": { "type": "boolean" },
                    "profile": {
                        "type": "string",
                        "enum": ["iso800_clean", "lowlight_iso6400", "film_degrain_35mm", "animation_clean", "custom"]
                    },
                    "luma_strength": { "type": "number", "minimum": 0.0, "maximum": 1.0 },
                    "chroma_strength": { "type": "number", "minimum": 0.0, "maximum": 1.0 },
                    "temporal_radius": { "type": "integer", "minimum": 1, "maximum": 6 },
                    "degrain_amount": { "type": "number", "minimum": 0.0, "maximum": 1.0 },
                    "show_split_hud": { "type": "boolean" }
                }
            }
        }),
        json!({
            "name": "configure_3d_camera_projection_matte",
            "description": "v28.0 #130: 3D カメラプロジェクション＆マットペインティング多層パララックス合成（平面・曲面サイクロラマ・部屋角）を設定・診断する。",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "enabled": { "type": "boolean" },
                    "surface": {
                        "type": "string",
                        "enum": ["multi_plane", "flat_backdrop", "curved_cyclorama", "box_room_corner"]
                    },
                    "fov_deg": { "type": "number", "minimum": 20.0, "maximum": 110.0 },
                    "camera_pan_deg": { "type": "number", "minimum": -35.0, "maximum": 35.0 },
                    "camera_tilt_deg": { "type": "number", "minimum": -25.0, "maximum": 25.0 },
                    "camera_dolly": { "type": "number", "minimum": -0.5, "maximum": 0.5 },
                    "parallax_depth_layers": { "type": "integer", "minimum": 2, "maximum": 8 },
                    "show_frustum_hud": { "type": "boolean" }
                }
            }
        }),
        json!({
            "name": "enhance_dialogue_speech_deess_dereverb",
            "description": "v28.0 #131: 対話・ナレーション自動ノイズ除去＆デエッサー／デリバーブ（Spectral Speech Enhancer）を設定し、SNR 改善量と歯擦音 GR を計測する。",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "enabled": { "type": "boolean" },
                    "preset": {
                        "type": "string",
                        "enum": ["podcast_studio", "interview_location", "broadcast_voiceover", "aggressive_rescue", "custom"]
                    },
                    "noise_reduction_db": { "type": "number", "minimum": 0.0, "maximum": 36.0 },
                    "deesser_freq_hz": { "type": "number", "minimum": 4000.0, "maximum": 10000.0 },
                    "dereverb_amount": { "type": "number", "minimum": 0.0, "maximum": 1.0 },
                    "show_speech_hud": { "type": "boolean" }
                }
            }
        }),
        json!({
            "name": "package_supplemental_imp_manifest",
            "description": "v28.0 #132: SMPTE ST 2067-2 準拠の IMF/CPL 差分パッケージ（Supplemental IMP: CPL / ASSETMAP / PKL XML + SHA-256）を生成し帯域削減率と往復整合性を検証する。",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "enabled": { "type": "boolean" },
                    "profile": {
                        "type": "string",
                        "enum": ["app2e_4k_hdr", "app2_hd_sdr", "app4_archival", "app5_aces"]
                    },
                    "package_id": { "type": "string" },
                    "supplemental_locale": { "type": "string" },
                    "include_audio_track_delta": { "type": "boolean" },
                    "include_subtitle_track_delta": { "type": "boolean" },
                    "include_video_patch_reel": { "type": "boolean" },
                    "show_imf_hud": { "type": "boolean" }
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
        "configure_temporal_nlm_denoise" => Some(call_configure_denoise(guard, args)),
        "configure_3d_camera_projection_matte" => Some(call_configure_projection(guard, args)),
        "enhance_dialogue_speech_deess_dereverb" => Some(call_enhance_speech(guard, args)),
        "package_supplemental_imp_manifest" => Some(call_package_supplemental_imp(guard, args)),
        _ => None,
    }
}

fn call_configure_denoise(guard: &mut EditorSession, args: &Value) -> Result<Value, String> {
    let scene = guard
        .project
        .active_scene()
        .ok_or_else(|| "no active scene".to_string())?;
    let (w, h) = (scene.width, scene.height);
    let mut cfg = scene.temporal_denoise.clone();

    if let Some(p) = args.get("profile").and_then(Value::as_str) {
        let prof = match p {
            "iso800_clean" => DenoiseProfile::Iso800Clean,
            "lowlight_iso6400" => DenoiseProfile::LowLightIso6400,
            "film_degrain_35mm" => DenoiseProfile::FilmDegrain35mm,
            "animation_clean" => DenoiseProfile::AnimationClean,
            _ => DenoiseProfile::Custom,
        };
        prof.apply_to(&mut cfg);
    }
    if let Some(v) = args.get("enabled").and_then(Value::as_bool) {
        cfg.enabled = v;
    } else {
        cfg.enabled = true;
    }
    if let Some(v) = args.get("luma_strength").and_then(Value::as_f64) {
        cfg.luma_strength = v as f32;
    }
    if let Some(v) = args.get("chroma_strength").and_then(Value::as_f64) {
        cfg.chroma_strength = v as f32;
    }
    if let Some(v) = args.get("temporal_radius").and_then(Value::as_u64) {
        cfg.temporal_radius = v as u32;
    }
    if let Some(v) = args.get("degrain_amount").and_then(Value::as_f64) {
        cfg.degrain_amount = v as f32;
    }
    if let Some(v) = args.get("show_split_hud").and_then(Value::as_bool) {
        cfg.show_split_hud = v;
    }
    cfg = cfg.sanitized();

    exec_mcp(
        guard,
        EditCommand::SetTemporalDenoise {
            temporal_denoise: cfg.clone(),
        },
    )?;

    let report = evaluate_temporal_denoise_report(&cfg, w, h);
    let wgsl_26th_valid = validate_wgsl(TEMPORAL_DENOISE_V280_WGSL).is_ok();
    let all_wgsl = validate_all_builtin_wgsl_shaders();

    ok_json(json!({
        "ok": true,
        "roadmap_item": "#129",
        "config": cfg,
        "denoise_report": report,
        "wgsl_26th_shader": "temporal_denoise_v280.wgsl",
        "wgsl_26th_valid": wgsl_26th_valid,
        "builtin_wgsl_total": all_wgsl.len(),
        "builtin_wgsl_all_valid": all_wgsl.iter().all(|c| c.valid),
    }))
}

fn call_configure_projection(guard: &mut EditorSession, args: &Value) -> Result<Value, String> {
    let scene = guard
        .project
        .active_scene()
        .ok_or_else(|| "no active scene".to_string())?;
    let (w, h) = (scene.width, scene.height);
    let mut cfg = scene.camera_projection.clone();

    if let Some(v) = args.get("enabled").and_then(Value::as_bool) {
        cfg.enabled = v;
    } else {
        cfg.enabled = true;
    }
    if let Some(s) = args.get("surface").and_then(Value::as_str) {
        cfg.surface = match s {
            "flat_backdrop" => ProjectionSurfaceKind::FlatBackdrop,
            "curved_cyclorama" => ProjectionSurfaceKind::CurvedCyclorama,
            "box_room_corner" => ProjectionSurfaceKind::BoxRoomCorner,
            _ => ProjectionSurfaceKind::MultiPlaneLayers,
        };
    }
    if let Some(v) = args.get("fov_deg").and_then(Value::as_f64) {
        cfg.fov_deg = v as f32;
    }
    if let Some(v) = args.get("camera_pan_deg").and_then(Value::as_f64) {
        cfg.camera_pan_deg = v as f32;
    }
    if let Some(v) = args.get("camera_tilt_deg").and_then(Value::as_f64) {
        cfg.camera_tilt_deg = v as f32;
    }
    if let Some(v) = args.get("camera_dolly").and_then(Value::as_f64) {
        cfg.camera_dolly = v as f32;
    }
    if let Some(v) = args.get("parallax_depth_layers").and_then(Value::as_u64) {
        cfg.parallax_depth_layers = v as u32;
    }
    if let Some(v) = args.get("show_frustum_hud").and_then(Value::as_bool) {
        cfg.show_frustum_hud = v;
    }
    cfg = cfg.sanitized();

    exec_mcp(
        guard,
        EditCommand::SetCameraProjection {
            camera_projection: cfg.clone(),
        },
    )?;

    let report = evaluate_camera_projection_parallax(&cfg, w, h);
    ok_json(json!({
        "ok": true,
        "roadmap_item": "#130",
        "config": cfg,
        "projection_report": report,
    }))
}

fn call_enhance_speech(guard: &mut EditorSession, args: &Value) -> Result<Value, String> {
    let scene = guard
        .project
        .active_scene()
        .ok_or_else(|| "no active scene".to_string())?;
    let mut cfg = scene.speech_enhancer.clone();

    if let Some(p) = args.get("preset").and_then(Value::as_str) {
        let preset = match p {
            "podcast_studio" => SpeechEnhancePreset::PodcastStudio,
            "interview_location" => SpeechEnhancePreset::InterviewLocation,
            "broadcast_voiceover" => SpeechEnhancePreset::BroadcastVoiceover,
            "aggressive_rescue" => SpeechEnhancePreset::AggressiveRescue,
            _ => SpeechEnhancePreset::Custom,
        };
        preset.apply_to(&mut cfg);
    }
    if let Some(v) = args.get("enabled").and_then(Value::as_bool) {
        cfg.enabled = v;
    } else {
        cfg.enabled = true;
    }
    if let Some(v) = args.get("noise_reduction_db").and_then(Value::as_f64) {
        cfg.noise_reduction_db = v as f32;
    }
    if let Some(v) = args.get("deesser_freq_hz").and_then(Value::as_f64) {
        cfg.deesser_freq_hz = v as f32;
    }
    if let Some(v) = args.get("dereverb_amount").and_then(Value::as_f64) {
        cfg.dereverb_amount = v as f32;
    }
    if let Some(v) = args.get("show_speech_hud").and_then(Value::as_bool) {
        cfg.show_speech_hud = v;
    }
    cfg = cfg.sanitized();

    exec_mcp(
        guard,
        EditCommand::SetSpeechEnhancer {
            speech_enhancer: cfg.clone(),
        },
    )?;

    let probe = synthesize_speech_probe_signal(48_000, 0.35);
    let (_, report) = process_spectral_speech_enhancer(&probe, 48_000, &cfg);
    ok_json(json!({
        "ok": true,
        "roadmap_item": "#131",
        "config": cfg,
        "speech_report": report,
    }))
}

fn call_package_supplemental_imp(guard: &mut EditorSession, args: &Value) -> Result<Value, String> {
    let scene = guard
        .project
        .active_scene()
        .ok_or_else(|| "no active scene".to_string())?;
    let mut cfg = scene.supplemental_imf.clone();

    if let Some(v) = args.get("enabled").and_then(Value::as_bool) {
        cfg.enabled = v;
    } else {
        cfg.enabled = true;
    }
    if let Some(p) = args.get("profile").and_then(Value::as_str) {
        cfg.profile = match p {
            "app2_hd_sdr" => ImfApplicationProfile::App2HdSdr,
            "app4_archival" => ImfApplicationProfile::App4Archival,
            "app5_aces" => ImfApplicationProfile::App5Aces,
            _ => ImfApplicationProfile::App2E4kHdr,
        };
    }
    if let Some(s) = args.get("package_id").and_then(Value::as_str) {
        cfg.package_id = s.to_string();
    }
    if let Some(s) = args.get("supplemental_locale").and_then(Value::as_str) {
        cfg.supplemental_locale = s.to_string();
    }
    if let Some(v) = args
        .get("include_audio_track_delta")
        .and_then(Value::as_bool)
    {
        cfg.include_audio_track_delta = v;
    }
    if let Some(v) = args
        .get("include_subtitle_track_delta")
        .and_then(Value::as_bool)
    {
        cfg.include_subtitle_track_delta = v;
    }
    if let Some(v) = args
        .get("include_video_patch_reel")
        .and_then(Value::as_bool)
    {
        cfg.include_video_patch_reel = v;
    }
    if let Some(v) = args.get("show_imf_hud").and_then(Value::as_bool) {
        cfg.show_imf_hud = v;
    }
    cfg = cfg.sanitized();

    exec_mcp(
        guard,
        EditCommand::SetSupplementalImf {
            supplemental_imf: cfg.clone(),
        },
    )?;

    let active_scene = guard
        .project
        .active_scene()
        .ok_or_else(|| "no active scene".to_string())?;
    let report = build_supplemental_imp_manifest(active_scene, &cfg);
    ok_json(json!({
        "ok": true,
        "roadmap_item": "#132",
        "config": cfg,
        "imf_report": report,
    }))
}

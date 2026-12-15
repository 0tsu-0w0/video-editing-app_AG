//! v27.0「Finishing VFX, Pro Mastering, Auto Lip-Sync & Interactive Chapters」（#125〜#128）MCP 第 27 ドメイン
//!
//! 4 ツール（累計 172 MCP ツール / 27 ドメイン・全 25 本 WGSL シェーダー）:
//! 1. `configure_lens_distortion_anamorphic` (#125)
//! 2. `analyze_multiband_mastering_limiter` (#126)
//! 3. `generate_auto_lipsync_viseme_timeline` (#127)
//! 4. `author_interactive_video_chapters` (#128)

use crate::EditorSession;
use serde_json::{Value, json};
use ve_core::{
    AnamorphicDesqueeze, ChapterExportFormat, CommandSource, EditCommand, FrameRate,
    LensCalibrationPreset, LipSyncLanguage, MasteringTargetStandard, author_interactive_chapters,
    evaluate_lens_calibration_roundtrip, extract_viseme_timeline_from_scene,
    process_multiband_and_true_peak_limiter, synthesize_mastering_probe_signal,
};
use ve_render::{LENS_DISTORTION_V270_WGSL, validate_all_builtin_wgsl_shaders, validate_wgsl};

pub const DOMAIN_ID: &str = "v270_lens_mastering_lipsync_chapters";
pub const DOMAIN_LABEL: &str =
    "v27.0 レンズ歪み補正・マルチバンドマスタリング・自動リップシンク・チャプター (#125〜#128)";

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
            "name": "configure_lens_distortion_anamorphic",
            "description": "v27.0 #125: Brown-Conrady 放射/接線レンズ歪み補正・アナモルフィック水平デスクイーズ・R/B 色収差補正を設定し、25 本目 WGSL シェーダーと 9×9 サブピクセル往復精度を検証する。",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "enabled": { "type": "boolean" },
                    "preset": {
                        "type": "string",
                        "enum": ["wide_24mm", "anamorphic_cinema", "actioncam_fisheye", "telephoto_85mm", "custom"]
                    },
                    "k1": { "type": "number", "minimum": -0.8, "maximum": 0.8 },
                    "k2": { "type": "number", "minimum": -0.5, "maximum": 0.5 },
                    "desqueeze": {
                        "type": "string",
                        "enum": ["1.0x", "1.33x", "1.5x", "1.8x", "2.0x"]
                    },
                    "chromatic_aberration_rb": { "type": "number", "minimum": -0.05, "maximum": 0.05 },
                    "inverse_redistort": { "type": "boolean" },
                    "show_calibration_grid": { "type": "boolean" }
                }
            }
        }),
        json!({
            "name": "analyze_multiband_mastering_limiter",
            "description": "v27.0 #126: 3 バンド Linkwitz-Riley マスタリングコンプレッサ＆4x オーバーサンプリング True-Peak ブリックウォールリミッタ (ITU-R BS.1770-4) を設定・計測する。",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "enabled": { "type": "boolean" },
                    "standard": {
                        "type": "string",
                        "enum": ["ebu_r128", "youtube", "cinema_atmos", "podcast", "club_loud"]
                    },
                    "true_peak_ceiling_dbtp": { "type": "number", "minimum": -6.0, "maximum": -0.1 },
                    "low_crossover_hz": { "type": "number", "minimum": 60.0, "maximum": 800.0 },
                    "high_crossover_hz": { "type": "number", "minimum": 1200.0, "maximum": 12000.0 },
                    "show_meter_hud": { "type": "boolean" }
                }
            }
        }),
        json!({
            "name": "generate_auto_lipsync_viseme_timeline",
            "description": "v27.0 #127: シーン内字幕（日本語かな/漢字・英語）から 7 クラス Viseme 音素タイムラインと共調音平滑化・顎回転カーブを自動生成し設定を反映する。",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "enabled": { "type": "boolean" },
                    "language": {
                        "type": "string",
                        "enum": ["auto", "japanese", "english"]
                    },
                    "target_item_name": { "type": "string" },
                    "jaw_gain": { "type": "number", "minimum": 0.1, "maximum": 2.5 },
                    "coarticulation_blend": { "type": "number", "minimum": 0.0, "maximum": 0.8 },
                    "show_viseme_hud": { "type": "boolean" }
                }
            }
        }),
        json!({
            "name": "author_interactive_video_chapters",
            "description": "v27.0 #128: タイムラインマーカーから YouTube 概要欄・WebVTT (.vtt)・FFmpeg FFMETADATA1・Podcasting 2.0 JSON v1.2 チャプターを一括生成し往復検証する。",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "enabled": { "type": "boolean" },
                    "format": {
                        "type": "string",
                        "enum": ["all", "youtube", "webvtt", "ffmetadata", "podcast_json"]
                    },
                    "include_cta_links": { "type": "boolean" },
                    "show_chapter_hud": { "type": "boolean" }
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
        "configure_lens_distortion_anamorphic" => Some(call_configure_lens_distortion(guard, args)),
        "analyze_multiband_mastering_limiter" => {
            Some(call_analyze_multiband_mastering(guard, args))
        }
        "generate_auto_lipsync_viseme_timeline" => Some(call_generate_auto_lipsync(guard, args)),
        "author_interactive_video_chapters" => Some(call_author_interactive_chapters(guard, args)),
        _ => None,
    }
}

fn call_configure_lens_distortion(
    guard: &mut EditorSession,
    args: &Value,
) -> Result<Value, String> {
    let scene = guard
        .project
        .active_scene()
        .ok_or_else(|| "no active scene".to_string())?;
    let (w, h) = (scene.width, scene.height);
    let mut cfg = scene.lens_distortion.clone();

    if let Some(p) = args.get("preset").and_then(Value::as_str) {
        let preset = match p {
            "wide_24mm" => LensCalibrationPreset::Wide24mm,
            "anamorphic_cinema" => LensCalibrationPreset::AnamorphicCinema,
            "actioncam_fisheye" => LensCalibrationPreset::ActionCamFisheye,
            "telephoto_85mm" => LensCalibrationPreset::Telephoto85mm,
            _ => LensCalibrationPreset::Custom,
        };
        preset.apply_to(&mut cfg);
    }
    if let Some(v) = args.get("enabled").and_then(Value::as_bool) {
        cfg.enabled = v;
    } else {
        cfg.enabled = true;
    }
    if let Some(v) = args.get("k1").and_then(Value::as_f64) {
        cfg.k1 = v as f32;
    }
    if let Some(v) = args.get("k2").and_then(Value::as_f64) {
        cfg.k2 = v as f32;
    }
    if let Some(d) = args.get("desqueeze").and_then(Value::as_str) {
        cfg.desqueeze = match d {
            "1.33x" => AnamorphicDesqueeze::Anamorphic133x,
            "1.5x" => AnamorphicDesqueeze::Anamorphic150x,
            "1.8x" => AnamorphicDesqueeze::Anamorphic180x,
            "2.0x" => AnamorphicDesqueeze::Anamorphic200x,
            _ => AnamorphicDesqueeze::None1x,
        };
    }
    if let Some(v) = args.get("chromatic_aberration_rb").and_then(Value::as_f64) {
        cfg.chromatic_aberration_rb = v as f32;
    }
    if let Some(v) = args.get("inverse_redistort").and_then(Value::as_bool) {
        cfg.inverse_redistort = v;
    }
    if let Some(v) = args.get("show_calibration_grid").and_then(Value::as_bool) {
        cfg.show_calibration_grid = v;
    }
    cfg = cfg.sanitized();

    exec_mcp(
        guard,
        EditCommand::SetLensDistortion {
            lens_distortion: cfg.clone(),
        },
    )?;

    let report = evaluate_lens_calibration_roundtrip(&cfg, w, h);
    let wgsl_25th_valid = validate_wgsl(LENS_DISTORTION_V270_WGSL).is_ok();
    let all_wgsl = validate_all_builtin_wgsl_shaders();

    ok_json(json!({
        "ok": true,
        "roadmap_item": "#125",
        "config": cfg,
        "calibration_report": report,
        "wgsl_25th_shader": "lens_distortion_v270.wgsl",
        "wgsl_25th_valid": wgsl_25th_valid,
        "builtin_wgsl_total": all_wgsl.len(),
        "builtin_wgsl_all_valid": all_wgsl.iter().all(|c| c.valid),
    }))
}

fn call_analyze_multiband_mastering(
    guard: &mut EditorSession,
    args: &Value,
) -> Result<Value, String> {
    let scene = guard
        .project
        .active_scene()
        .ok_or_else(|| "no active scene".to_string())?;
    let mut cfg = scene.mastering_dynamics.clone();

    if let Some(v) = args.get("enabled").and_then(Value::as_bool) {
        cfg.enabled = v;
    } else {
        cfg.enabled = true;
    }
    if let Some(s) = args.get("standard").and_then(Value::as_str) {
        cfg.standard = match s {
            "ebu_r128" => MasteringTargetStandard::BroadcastEbuR128,
            "cinema_atmos" => MasteringTargetStandard::CinemaAtmos,
            "podcast" => MasteringTargetStandard::PodcastVoice,
            "club_loud" => MasteringTargetStandard::ClubLoud,
            _ => MasteringTargetStandard::YouTubeStreaming,
        };
        cfg.true_peak_ceiling_dbtp = cfg.standard.default_ceiling_dbtp();
    }
    if let Some(v) = args.get("true_peak_ceiling_dbtp").and_then(Value::as_f64) {
        cfg.true_peak_ceiling_dbtp = v as f32;
    }
    if let Some(v) = args.get("low_crossover_hz").and_then(Value::as_f64) {
        cfg.low_crossover_hz = v as f32;
    }
    if let Some(v) = args.get("high_crossover_hz").and_then(Value::as_f64) {
        cfg.high_crossover_hz = v as f32;
    }
    if let Some(v) = args.get("show_meter_hud").and_then(Value::as_bool) {
        cfg.show_meter_hud = v;
    }
    cfg = cfg.sanitized();

    exec_mcp(
        guard,
        EditCommand::SetMasteringDynamics {
            mastering_dynamics: cfg.clone(),
        },
    )?;

    let probe = synthesize_mastering_probe_signal(48_000, 0.35);
    let (_, report) = process_multiband_and_true_peak_limiter(&probe, 48_000, &cfg);

    ok_json(json!({
        "ok": true,
        "roadmap_item": "#126",
        "config": cfg,
        "mastering_report": report,
    }))
}

fn call_generate_auto_lipsync(guard: &mut EditorSession, args: &Value) -> Result<Value, String> {
    let scene = guard
        .project
        .active_scene()
        .ok_or_else(|| "no active scene".to_string())?;
    let mut cfg = scene.auto_lipsync.clone();

    if let Some(v) = args.get("enabled").and_then(Value::as_bool) {
        cfg.enabled = v;
    } else {
        cfg.enabled = true;
    }
    if let Some(l) = args.get("language").and_then(Value::as_str) {
        cfg.language = match l {
            "japanese" => LipSyncLanguage::Japanese,
            "english" => LipSyncLanguage::English,
            _ => LipSyncLanguage::Auto,
        };
    }
    if let Some(n) = args.get("target_item_name").and_then(Value::as_str) {
        cfg.target_item_name = n.to_string();
    }
    if let Some(v) = args.get("jaw_gain").and_then(Value::as_f64) {
        cfg.jaw_gain = v as f32;
    }
    if let Some(v) = args.get("coarticulation_blend").and_then(Value::as_f64) {
        cfg.coarticulation_blend = v as f32;
    }
    if let Some(v) = args.get("show_viseme_hud").and_then(Value::as_bool) {
        cfg.show_viseme_hud = v;
    }
    cfg = cfg.sanitized();

    exec_mcp(
        guard,
        EditCommand::SetAutoLipSync {
            auto_lipsync: cfg.clone(),
        },
    )?;

    let active_scene = guard
        .project
        .active_scene()
        .ok_or_else(|| "no active scene".to_string())?;
    let report = extract_viseme_timeline_from_scene(active_scene, &cfg);

    ok_json(json!({
        "ok": true,
        "roadmap_item": "#127",
        "config": cfg,
        "lipsync_report": report,
    }))
}

fn call_author_interactive_chapters(
    guard: &mut EditorSession,
    args: &Value,
) -> Result<Value, String> {
    let scene = guard
        .project
        .active_scene()
        .ok_or_else(|| "no active scene".to_string())?;
    let mut cfg = scene.interactive_chapters.clone();

    if let Some(v) = args.get("enabled").and_then(Value::as_bool) {
        cfg.enabled = v;
    } else {
        cfg.enabled = true;
    }
    if let Some(f) = args.get("format").and_then(Value::as_str) {
        cfg.format = match f {
            "youtube" => ChapterExportFormat::YouTubeDescription,
            "webvtt" => ChapterExportFormat::WebVtt,
            "ffmetadata" => ChapterExportFormat::FfmpegMetadata,
            "podcast_json" => ChapterExportFormat::PodcastJsonV12,
            _ => ChapterExportFormat::AllFormats,
        };
    }
    if let Some(v) = args.get("include_cta_links").and_then(Value::as_bool) {
        cfg.include_cta_links = v;
    }
    if let Some(v) = args.get("show_chapter_hud").and_then(Value::as_bool) {
        cfg.show_chapter_hud = v;
    }
    cfg = cfg.sanitized();

    exec_mcp(
        guard,
        EditCommand::SetInteractiveChapters {
            interactive_chapters: cfg.clone(),
        },
    )?;

    let active_scene = guard
        .project
        .active_scene()
        .ok_or_else(|| "no active scene".to_string())?;
    let report = author_interactive_chapters(active_scene, &cfg);

    ok_json(json!({
        "ok": true,
        "roadmap_item": "#128",
        "config": cfg,
        "chapters_report": report,
    }))
}

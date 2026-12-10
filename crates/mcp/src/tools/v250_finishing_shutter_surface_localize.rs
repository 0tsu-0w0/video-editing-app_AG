//! v25.0「Autonomous Finishing, Shot Matching AI & Hardware Control Surface 3.0」（#117〜#120）MCP 第 25 ドメイン
//!
//! 4 ツール（累計 164 MCP ツール / 25 ドメイン・ロードマップ 120/124 完了）:
//! 1. `match_multicam_colorchecker_ccm` (#117)
//! 2. `correct_rolling_shutter_and_breathing` (#118)
//! 3. `sync_control_surface_midi2_hui` (#119)
//! 4. `package_multi_region_localizations` (#120)

use crate::EditorSession;
use serde_json::{Value, json};
use ve_core::{
    ColorChartStandard, CommandSource, ControlSurfaceProtocol, EditCommand, FrameRate,
    RegionLocaleTarget, SensorReadoutDirection, analyze_rolling_shutter_and_breathing,
    colorchecker_24_reference_linear, evaluate_control_surface_automation,
    plan_multi_region_localization_packages, solve_colorchecker_3x3_ccm,
};
use ve_render::{COLORCHECKER_CCM_V250_WGSL, validate_all_builtin_wgsl_shaders, validate_wgsl};

pub const DOMAIN_ID: &str = "v250_finishing_shutter_surface_localize";
pub const DOMAIN_LABEL: &str = "v25.0 ColorChecker 24 CCM・ローリングシャッター補正・MIDI 2.0/HUI サーフェス・マルチリージョン (#117〜#120)";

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
            "name": "match_multicam_colorchecker_ccm",
            "description": "v25.0 #117: ColorChecker 24 パッチからリッジ回帰最小二乗 3×3 CCM と .cube 3D LUT を自動生成し、第 23 本目 WGSL シェーダーを検証してシーンへ反映する。",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "enabled": { "type": "boolean" },
                    "chart_standard": {
                        "type": "string",
                        "enum": ["xrite_classic_24", "macbeth_sg_24", "spyder_checkr_24"]
                    },
                    "match_strength": { "type": "number", "minimum": 0.0, "maximum": 1.0 },
                    "ridge_lambda": { "type": "number", "minimum": 0.00001, "maximum": 0.25 },
                    "export_lut_size": { "type": "integer", "minimum": 5, "maximum": 33 },
                    "camera_gain_rgb": {
                        "type": "array",
                        "items": { "type": "number" },
                        "minItems": 3,
                        "maxItems": 3
                    }
                }
            }
        }),
        json!({
            "name": "correct_rolling_shutter_and_breathing",
            "description": "v25.0 #118: CMOS センサー走査線読み出し遅延によるローリングシャッターゼリー歪みとレンズフォーカスブリージングを解析・自動補正してシーンへ適用する。",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "enabled": { "type": "boolean" },
                    "readout_direction": {
                        "type": "string",
                        "enum": ["top_to_bottom", "bottom_to_top", "left_to_right"]
                    },
                    "readout_time_ms": { "type": "number", "minimum": 0.0, "maximum": 50.0 },
                    "pan_velocity_deg_per_sec": { "type": "number", "minimum": -360.0, "maximum": 360.0 },
                    "focus_breathing_scale_delta": { "type": "number", "minimum": -0.15, "maximum": 0.15 },
                    "auto_edge_crop": { "type": "boolean" }
                }
            }
        }),
        json!({
            "name": "sync_control_surface_midi2_hui",
            "description": "v25.0 #119: MIDI 2.0 UMP (32-bit) / Mackie HUI (14-bit) / EuCon 互換モーターフェーダーの制御パケット列を生成・検証しシーンへ反映する。",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "enabled": { "type": "boolean" },
                    "protocol": {
                        "type": "string",
                        "enum": ["midi20_ump", "mackie_hui", "eucon_net"]
                    },
                    "motor_feedback_enabled": { "type": "boolean" },
                    "master_fader_norm": { "type": "number", "minimum": 0.0, "maximum": 1.0 }
                }
            }
        }),
        json!({
            "name": "package_multi_region_localizations",
            "description": "v25.0 #120: マルチリージョン自動ローカライズ（吹替尺合わせテンポ比率＋字幕形式＋タイトル差し替え）の一括納品マニフェストを生成しシーンへ適用する。",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "enabled": { "type": "boolean" },
                    "master_duration_sec": { "type": "number", "minimum": 1.0, "maximum": 86400.0 },
                    "max_dub_stretch_ratio": { "type": "number", "minimum": 1.02, "maximum": 1.50 },
                    "extra_locale": {
                        "type": "object",
                        "properties": {
                            "locale_code": { "type": "string" },
                            "localized_title": { "type": "string" },
                            "dub_duration_sec": { "type": "number" },
                            "subtitle_format": { "type": "string" },
                            "vertical_text": { "type": "boolean" }
                        }
                    }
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
        "match_multicam_colorchecker_ccm" => Some(handle_colorchecker_ccm(args, guard)),
        "correct_rolling_shutter_and_breathing" => Some(handle_rolling_shutter(args, guard)),
        "sync_control_surface_midi2_hui" => Some(handle_control_surface(args, guard)),
        "package_multi_region_localizations" => Some(handle_multi_region_localize(args, guard)),
        _ => None,
    }
}

fn handle_colorchecker_ccm(args: &Value, guard: &mut EditorSession) -> Result<Value, String> {
    let mut cfg = guard
        .project
        .active_scene()
        .map(|s| s.colorchecker_match.clone())
        .unwrap_or_default();

    cfg.enabled = args.get("enabled").and_then(Value::as_bool).unwrap_or(true);
    if let Some(s) = args.get("chart_standard").and_then(Value::as_str) {
        cfg.chart_standard = match s {
            "macbeth_sg_24" => ColorChartStandard::MacbethSg24,
            "spyder_checkr_24" => ColorChartStandard::SpyderCheckr24,
            _ => ColorChartStandard::XriteClassic24,
        };
    }
    if let Some(v) = args.get("match_strength").and_then(Value::as_f64) {
        cfg.match_strength = v as f32;
    }
    if let Some(v) = args.get("ridge_lambda").and_then(Value::as_f64) {
        cfg.ridge_lambda = v as f32;
    }
    if let Some(v) = args.get("export_lut_size").and_then(Value::as_u64) {
        cfg.export_lut_size = v as u32;
    }

    let gain = args
        .get("camera_gain_rgb")
        .and_then(Value::as_array)
        .and_then(|arr| {
            if arr.len() == 3 {
                Some([
                    arr[0].as_f64()? as f32,
                    arr[1].as_f64()? as f32,
                    arr[2].as_f64()? as f32,
                ])
            } else {
                None
            }
        })
        .unwrap_or([0.84, 1.12, 0.76]);

    let refs = colorchecker_24_reference_linear();
    let observed: Vec<[f32; 3]> = refs
        .iter()
        .map(|p| {
            [
                (p[0] * gain[0].clamp(0.25, 2.5)).clamp(0.0, 1.0),
                (p[1] * gain[1].clamp(0.25, 2.5)).clamp(0.0, 1.0),
                (p[2] * gain[2].clamp(0.25, 2.5)).clamp(0.0, 1.0),
            ]
        })
        .collect();

    let (report, cube_lut) = solve_colorchecker_3x3_ccm(&observed, &cfg);
    cfg.ccm_3x3 = report.ccm_3x3;
    cfg.sanitize();

    exec_mcp(
        guard,
        EditCommand::SetColorCheckerMatch {
            colorchecker_match: cfg.clone(),
        },
    )?;

    let wgsl_23rd_valid = validate_wgsl(COLORCHECKER_CCM_V250_WGSL).is_ok();
    let all_wgsl = validate_all_builtin_wgsl_shaders();

    ok_json(json!({
        "ok": true,
        "roadmap_item": "#117",
        "version": "26.0.0",
        "roadmap_completed": "124/124",
        "wgsl_23rd_valid": wgsl_23rd_valid,
        "validated_wgsl_count": all_wgsl.iter().filter(|c| c.valid).count(),
        "colorchecker_report": report,
        "cube_lut_header": cube_lut.lines().take(6).collect::<Vec<_>>().join("\n"),
        "config": cfg
    }))
}

fn handle_rolling_shutter(args: &Value, guard: &mut EditorSession) -> Result<Value, String> {
    let mut cfg = guard
        .project
        .active_scene()
        .map(|s| s.rolling_shutter_fix.clone())
        .unwrap_or_default();
    let (w, h) = guard
        .project
        .active_scene()
        .map(|s| (s.width, s.height))
        .unwrap_or((1920, 1080));

    cfg.enabled = args.get("enabled").and_then(Value::as_bool).unwrap_or(true);
    if let Some(d) = args.get("readout_direction").and_then(Value::as_str) {
        cfg.readout_direction = match d {
            "bottom_to_top" => SensorReadoutDirection::BottomToTop,
            "left_to_right" => SensorReadoutDirection::LeftToRight,
            _ => SensorReadoutDirection::TopToBottom,
        };
    }
    if let Some(v) = args.get("readout_time_ms").and_then(Value::as_f64) {
        cfg.readout_time_ms = v as f32;
    }
    if let Some(v) = args.get("pan_velocity_deg_per_sec").and_then(Value::as_f64) {
        cfg.pan_velocity_deg_per_sec = v as f32;
    }
    if let Some(v) = args
        .get("focus_breathing_scale_delta")
        .and_then(Value::as_f64)
    {
        cfg.focus_breathing_scale_delta = v as f32;
    }
    if let Some(v) = args.get("auto_edge_crop").and_then(Value::as_bool) {
        cfg.auto_edge_crop = v;
    }
    cfg.sanitize();

    exec_mcp(
        guard,
        EditCommand::SetRollingShutterFix {
            rolling_shutter_fix: cfg.clone(),
        },
    )?;

    let report = analyze_rolling_shutter_and_breathing(&cfg, w, h);
    ok_json(json!({
        "ok": true,
        "roadmap_item": "#118",
        "version": "26.0.0",
        "roadmap_completed": "124/124",
        "rolling_shutter_report": report,
        "config": cfg
    }))
}

fn handle_control_surface(args: &Value, guard: &mut EditorSession) -> Result<Value, String> {
    let mut cfg = guard
        .project
        .active_scene()
        .map(|s| s.control_surface_v3.clone())
        .unwrap_or_default();

    cfg.enabled = args.get("enabled").and_then(Value::as_bool).unwrap_or(true);
    if let Some(p) = args.get("protocol").and_then(Value::as_str) {
        cfg.protocol = match p {
            "mackie_hui" => ControlSurfaceProtocol::MackieHui,
            "eucon_net" => ControlSurfaceProtocol::EuConNet,
            _ => ControlSurfaceProtocol::Midi20Ump,
        };
    }
    if let Some(v) = args.get("motor_feedback_enabled").and_then(Value::as_bool) {
        cfg.motor_feedback_enabled = v;
    }
    if let Some(v) = args.get("master_fader_norm").and_then(Value::as_f64)
        && let Some(last) = cfg.channels.last_mut()
    {
        last.fader_norm = v as f32;
    }
    cfg.sanitize();

    exec_mcp(
        guard,
        EditCommand::SetControlSurfaceV3 {
            control_surface_v3: cfg.clone(),
        },
    )?;

    let report = evaluate_control_surface_automation(&cfg);
    ok_json(json!({
        "ok": true,
        "roadmap_item": "#119",
        "version": "26.0.0",
        "roadmap_completed": "124/124",
        "control_surface_report": report,
        "config": cfg
    }))
}

fn handle_multi_region_localize(args: &Value, guard: &mut EditorSession) -> Result<Value, String> {
    let mut cfg = guard
        .project
        .active_scene()
        .map(|s| s.multi_region_localize.clone())
        .unwrap_or_default();

    cfg.enabled = args.get("enabled").and_then(Value::as_bool).unwrap_or(true);
    if let Some(v) = args.get("master_duration_sec").and_then(Value::as_f64) {
        cfg.master_duration_sec = v;
    }
    if let Some(v) = args.get("max_dub_stretch_ratio").and_then(Value::as_f64) {
        cfg.max_dub_stretch_ratio = v as f32;
    }
    if let Some(extra) = args.get("extra_locale").and_then(Value::as_object) {
        let code = extra
            .get("locale_code")
            .and_then(Value::as_str)
            .unwrap_or("fr-FR")
            .to_string();
        let title = extra
            .get("localized_title")
            .and_then(Value::as_str)
            .unwrap_or("Guide de Studio")
            .to_string();
        let dub = extra
            .get("dub_duration_sec")
            .and_then(Value::as_f64)
            .unwrap_or(cfg.master_duration_sec);
        let fmt = extra
            .get("subtitle_format")
            .and_then(Value::as_str)
            .unwrap_or("EBU-TT-D")
            .to_string();
        let vert = extra
            .get("vertical_text")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        cfg.regions.push(RegionLocaleTarget {
            locale_code: code,
            localized_title: title,
            dub_duration_sec: dub,
            subtitle_format: fmt,
            vertical_text: vert,
        });
    }
    cfg.sanitize();

    exec_mcp(
        guard,
        EditCommand::SetMultiRegionLocalize {
            multi_region_localize: cfg.clone(),
        },
    )?;

    let report = plan_multi_region_localization_packages(&cfg);
    ok_json(json!({
        "ok": true,
        "roadmap_item": "#120",
        "version": "26.0.0",
        "roadmap_completed": "124/124",
        "localization_report": report,
        "config": cfg
    }))
}

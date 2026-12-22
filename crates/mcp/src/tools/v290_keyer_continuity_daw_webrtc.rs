//! v29.0「Pro Chroma Keyer, Continuity AI, DAW Interchange & WebRTC Review」（#133〜#136）MCP 第 29 ドメイン
//!
//! 4 ツール（累計 180 MCP ツール / 29 ドメイン・全 27 本 WGSL シェーダー）:
//! 1. `configure_pro_chroma_keyer_despill` (#133)
//! 2. `audit_shot_continuity_180_rule` (#134)
//! 3. `export_daw_reaper_rpp_aaf` (#135)
//! 4. `create_webrtc_whip_review_room` (#136)

use crate::EditorSession;
use serde_json::{Value, json};
use ve_core::{
    ChromaScreenColor, CommandSource, ContinuityShotEntry, DawExchangeFormat, EditCommand,
    EyelineDirection, FrameRate, ProKeyerViewMode, WebRtcVideoCodec, audit_shot_continuity,
    build_whip_sdp_offer, evaluate_pro_chroma_keyer_quality, export_daw_interchange_bundle,
};
use ve_render::{PRO_CHROMA_KEYER_V290_WGSL, validate_all_builtin_wgsl_shaders, validate_wgsl};

pub const DOMAIN_ID: &str = "v290_keyer_continuity_daw_webrtc";
pub const DOMAIN_LABEL: &str =
    "v29.0 プロ・クロマキーヤー・ショット連続性監査・DAW交換・WebRTC試写ルーム (#133〜#136)";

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
            "name": "configure_pro_chroma_keyer_despill",
            "description": "v29.0 #133: リアルタイム・プロクロマキーヤー（スピル抑制＆エッジ色境界デコンタミネーション）を設定し、27 本目 WGSL シェーダーとマット分離品質を検証する。",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "enabled": { "type": "boolean" },
                    "screen_color": {
                        "type": "string",
                        "enum": ["green", "blue", "custom"]
                    },
                    "view_mode": {
                        "type": "string",
                        "enum": ["final_composite", "alpha_matte", "spill_map", "status_overlay"]
                    },
                    "clip_black": { "type": "number", "minimum": 0.0, "maximum": 0.9 },
                    "clip_white": { "type": "number", "minimum": 0.1, "maximum": 1.0 },
                    "spill_suppression": { "type": "number", "minimum": 0.0, "maximum": 1.0 },
                    "edge_decontaminate": { "type": "number", "minimum": 0.0, "maximum": 1.0 },
                    "screen_balance": { "type": "number", "minimum": 0.0, "maximum": 1.0 },
                    "show_matte_hud": { "type": "boolean" }
                }
            }
        }),
        json!({
            "name": "audit_shot_continuity_180_rule",
            "description": "v29.0 #134: AI ショット連続性チェッカーで隣接カット間の 180 度ルール違反・視線方向（アイライン）不一致・衣装タグ変化・照明色温度ジャンプを一括監査する。",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "enabled": { "type": "boolean" },
                    "max_axis_delta_deg": { "type": "number", "minimum": 90.0, "maximum": 175.0 },
                    "max_kelvin_jump": { "type": "number", "minimum": 200.0, "maximum": 3000.0 },
                    "strict_wardrobe_check": { "type": "boolean" },
                    "show_continuity_hud": { "type": "boolean" },
                    "shots": {
                        "type": "array",
                        "items": {
                            "type": "object",
                            "properties": {
                                "shot_name": { "type": "string" },
                                "time_sec": { "type": "number" },
                                "camera_axis_deg": { "type": "number" },
                                "eyeline": { "type": "string", "enum": ["left_to_right", "right_to_left", "center_camera"] },
                                "wardrobe_tag": { "type": "string" },
                                "lighting_kelvin": { "type": "number" }
                            }
                        }
                    }
                }
            }
        }),
        json!({
            "name": "export_daw_reaper_rpp_aaf",
            "description": "v29.0 #135: タイムコード同期マルチトラック MIDI / DAW 交換バンドル（REAPER .rpp ＆ 拡張 AAF-XML）を生成し、トラック・マーカー往復整合性を検証する。",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "enabled": { "type": "boolean" },
                    "format": {
                        "type": "string",
                        "enum": ["both", "reaper_rpp", "aaf_xml_ext"]
                    },
                    "project_bpm": { "type": "number", "minimum": 30.0, "maximum": 300.0 },
                    "sample_rate_hz": { "type": "integer", "enum": [44100, 48000, 96000] },
                    "smpte_start_tc": { "type": "string" },
                    "include_tempo_map": { "type": "boolean" },
                    "include_markers": { "type": "boolean" },
                    "show_daw_hud": { "type": "boolean" }
                }
            }
        }),
        json!({
            "name": "create_webrtc_whip_review_room",
            "description": "v29.0 #136: 低遅延 WebRTC / WHIP ライブプレビュー＆リモート試写ルームを設定し、RFC 8829 準拠 SDP Offer・DTLS SHA-256 フィンガープリント・ガラス間遅延見積りを検証する。",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "enabled": { "type": "boolean" },
                    "room_id": { "type": "string" },
                    "whip_endpoint": { "type": "string" },
                    "codec": {
                        "type": "string",
                        "enum": ["h264", "av1", "vp9"]
                    },
                    "target_bitrate_kbps": { "type": "integer", "minimum": 1000, "maximum": 50000 },
                    "target_latency_ms": { "type": "integer", "minimum": 40, "maximum": 1000 },
                    "max_viewers": { "type": "integer", "minimum": 1, "maximum": 64 },
                    "require_passcode": { "type": "boolean" },
                    "sync_playhead_clients": { "type": "boolean" },
                    "show_webrtc_hud": { "type": "boolean" }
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
        "configure_pro_chroma_keyer_despill" => Some(call_configure_keyer(guard, args)),
        "audit_shot_continuity_180_rule" => Some(call_audit_continuity(guard, args)),
        "export_daw_reaper_rpp_aaf" => Some(call_export_daw(guard, args)),
        "create_webrtc_whip_review_room" => Some(call_create_webrtc_room(guard, args)),
        _ => None,
    }
}

fn call_configure_keyer(guard: &mut EditorSession, args: &Value) -> Result<Value, String> {
    let scene = guard
        .project
        .active_scene()
        .ok_or_else(|| "no active scene".to_string())?;
    let mut cfg = scene.pro_chroma_keyer.clone();

    if let Some(v) = args.get("enabled").and_then(Value::as_bool) {
        cfg.enabled = v;
    } else {
        cfg.enabled = true;
    }
    if let Some(s) = args.get("screen_color").and_then(Value::as_str) {
        cfg.screen_color = match s {
            "blue" => ChromaScreenColor::BlueScreen,
            "custom" => ChromaScreenColor::CustomColor,
            _ => ChromaScreenColor::GreenScreen,
        };
    }
    if let Some(m) = args.get("view_mode").and_then(Value::as_str) {
        cfg.view_mode = match m {
            "alpha_matte" => ProKeyerViewMode::AlphaMatte,
            "spill_map" => ProKeyerViewMode::SpillMap,
            "status_overlay" => ProKeyerViewMode::StatusOverlay,
            _ => ProKeyerViewMode::FinalComposite,
        };
    }
    if let Some(v) = args.get("clip_black").and_then(Value::as_f64) {
        cfg.clip_black = v as f32;
    }
    if let Some(v) = args.get("clip_white").and_then(Value::as_f64) {
        cfg.clip_white = v as f32;
    }
    if let Some(v) = args.get("spill_suppression").and_then(Value::as_f64) {
        cfg.spill_suppression = v as f32;
    }
    if let Some(v) = args.get("edge_decontaminate").and_then(Value::as_f64) {
        cfg.edge_decontaminate = v as f32;
    }
    if let Some(v) = args.get("screen_balance").and_then(Value::as_f64) {
        cfg.screen_balance = v as f32;
    }
    if let Some(v) = args.get("show_matte_hud").and_then(Value::as_bool) {
        cfg.show_matte_hud = v;
    }
    cfg = cfg.sanitized();

    exec_mcp(
        guard,
        EditCommand::SetProChromaKeyer {
            pro_chroma_keyer: cfg.clone(),
        },
    )?;

    let report = evaluate_pro_chroma_keyer_quality(&cfg);
    let wgsl_27th_valid = validate_wgsl(PRO_CHROMA_KEYER_V290_WGSL).is_ok();
    let all_wgsl = validate_all_builtin_wgsl_shaders();

    ok_json(json!({
        "ok": true,
        "roadmap_item": "#133",
        "config": cfg,
        "keyer_report": report,
        "wgsl_27th_shader": "pro_chroma_keyer_v290.wgsl",
        "wgsl_27th_valid": wgsl_27th_valid,
        "builtin_wgsl_total": all_wgsl.len(),
        "builtin_wgsl_all_valid": all_wgsl.iter().all(|c| c.valid),
    }))
}

fn call_audit_continuity(guard: &mut EditorSession, args: &Value) -> Result<Value, String> {
    let scene = guard
        .project
        .active_scene()
        .ok_or_else(|| "no active scene".to_string())?;
    let mut cfg = scene.shot_continuity.clone();

    if let Some(v) = args.get("enabled").and_then(Value::as_bool) {
        cfg.enabled = v;
    } else {
        cfg.enabled = true;
    }
    if let Some(v) = args.get("max_axis_delta_deg").and_then(Value::as_f64) {
        cfg.max_axis_delta_deg = v as f32;
    }
    if let Some(v) = args.get("max_kelvin_jump").and_then(Value::as_f64) {
        cfg.max_kelvin_jump = v as f32;
    }
    if let Some(v) = args.get("strict_wardrobe_check").and_then(Value::as_bool) {
        cfg.strict_wardrobe_check = v;
    }
    if let Some(v) = args.get("show_continuity_hud").and_then(Value::as_bool) {
        cfg.show_continuity_hud = v;
    }
    if let Some(arr) = args.get("shots").and_then(Value::as_array) {
        let mut parsed = Vec::with_capacity(arr.len());
        for (i, item) in arr.iter().enumerate() {
            let eyeline = match item.get("eyeline").and_then(Value::as_str) {
                Some("right_to_left") => EyelineDirection::RightToLeft,
                Some("center_camera") => EyelineDirection::CenterCamera,
                _ => EyelineDirection::LeftToRight,
            };
            parsed.push(ContinuityShotEntry {
                shot_name: item
                    .get("shot_name")
                    .and_then(Value::as_str)
                    .map(String::from)
                    .unwrap_or_else(|| format!("Shot_{:02}", i + 1)),
                time_sec: item
                    .get("time_sec")
                    .and_then(Value::as_f64)
                    .unwrap_or(i as f64 * 2.0),
                camera_axis_deg: item
                    .get("camera_axis_deg")
                    .and_then(Value::as_f64)
                    .unwrap_or(30.0) as f32,
                eyeline,
                wardrobe_tag: item
                    .get("wardrobe_tag")
                    .and_then(Value::as_str)
                    .unwrap_or("DefaultWardrobe")
                    .to_string(),
                lighting_kelvin: item
                    .get("lighting_kelvin")
                    .and_then(Value::as_f64)
                    .unwrap_or(5600.0) as f32,
            });
        }
        if !parsed.is_empty() {
            cfg.shots = parsed;
        }
    }
    cfg = cfg.sanitized();

    exec_mcp(
        guard,
        EditCommand::SetShotContinuity {
            shot_continuity: cfg.clone(),
        },
    )?;

    let report = audit_shot_continuity(&cfg);
    ok_json(json!({
        "ok": true,
        "roadmap_item": "#134",
        "config": cfg,
        "continuity_report": report,
    }))
}

fn call_export_daw(guard: &mut EditorSession, args: &Value) -> Result<Value, String> {
    let scene = guard
        .project
        .active_scene()
        .ok_or_else(|| "no active scene".to_string())?;
    let mut cfg = scene.daw_interchange.clone();

    if let Some(v) = args.get("enabled").and_then(Value::as_bool) {
        cfg.enabled = v;
    } else {
        cfg.enabled = true;
    }
    if let Some(f) = args.get("format").and_then(Value::as_str) {
        cfg.format = match f {
            "reaper_rpp" => DawExchangeFormat::ReaperRpp,
            "aaf_xml_ext" => DawExchangeFormat::AafXmlExt,
            _ => DawExchangeFormat::Both,
        };
    }
    if let Some(v) = args.get("project_bpm").and_then(Value::as_f64) {
        cfg.project_bpm = v as f32;
    }
    if let Some(v) = args.get("sample_rate_hz").and_then(Value::as_u64) {
        cfg.sample_rate_hz = v as u32;
    }
    if let Some(s) = args.get("smpte_start_tc").and_then(Value::as_str) {
        cfg.smpte_start_tc = s.to_string();
    }
    if let Some(v) = args.get("include_tempo_map").and_then(Value::as_bool) {
        cfg.include_tempo_map = v;
    }
    if let Some(v) = args.get("include_markers").and_then(Value::as_bool) {
        cfg.include_markers = v;
    }
    if let Some(v) = args.get("show_daw_hud").and_then(Value::as_bool) {
        cfg.show_daw_hud = v;
    }
    cfg = cfg.sanitized();

    exec_mcp(
        guard,
        EditCommand::SetDawInterchange {
            daw_interchange: cfg.clone(),
        },
    )?;

    let active_scene = guard
        .project
        .active_scene()
        .ok_or_else(|| "no active scene".to_string())?;
    let report = export_daw_interchange_bundle(active_scene, &cfg);
    ok_json(json!({
        "ok": true,
        "roadmap_item": "#135",
        "config": cfg,
        "daw_report": report,
    }))
}

fn call_create_webrtc_room(guard: &mut EditorSession, args: &Value) -> Result<Value, String> {
    let scene = guard
        .project
        .active_scene()
        .ok_or_else(|| "no active scene".to_string())?;
    let mut cfg = scene.webrtc_review.clone();

    if let Some(v) = args.get("enabled").and_then(Value::as_bool) {
        cfg.enabled = v;
    } else {
        cfg.enabled = true;
    }
    if let Some(s) = args.get("room_id").and_then(Value::as_str) {
        cfg.room_id = s.to_string();
    }
    if let Some(s) = args.get("whip_endpoint").and_then(Value::as_str) {
        cfg.whip_endpoint = s.to_string();
    }
    if let Some(c) = args.get("codec").and_then(Value::as_str) {
        cfg.codec = match c {
            "av1" => WebRtcVideoCodec::Av1LowLatency,
            "vp9" => WebRtcVideoCodec::Vp9Svc,
            _ => WebRtcVideoCodec::H264ConstrainedBaseline,
        };
    }
    if let Some(v) = args.get("target_bitrate_kbps").and_then(Value::as_u64) {
        cfg.target_bitrate_kbps = v as u32;
    }
    if let Some(v) = args.get("target_latency_ms").and_then(Value::as_u64) {
        cfg.target_latency_ms = v as u32;
    }
    if let Some(v) = args.get("max_viewers").and_then(Value::as_u64) {
        cfg.max_viewers = v as u32;
    }
    if let Some(v) = args.get("require_passcode").and_then(Value::as_bool) {
        cfg.require_passcode = v;
    }
    if let Some(v) = args.get("sync_playhead_clients").and_then(Value::as_bool) {
        cfg.sync_playhead_clients = v;
    }
    if let Some(v) = args.get("show_webrtc_hud").and_then(Value::as_bool) {
        cfg.show_webrtc_hud = v;
    }
    cfg = cfg.sanitized();

    exec_mcp(
        guard,
        EditCommand::SetWebRtcReview {
            webrtc_review: cfg.clone(),
        },
    )?;

    let active_scene = guard
        .project
        .active_scene()
        .ok_or_else(|| "no active scene".to_string())?;
    let report = build_whip_sdp_offer(active_scene, &cfg);
    ok_json(json!({
        "ok": true,
        "roadmap_item": "#136",
        "config": cfg,
        "webrtc_report": report,
    }))
}

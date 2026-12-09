//! v21.0「Collaborative Live Production Cloud-Free OS & Hardware Ecosystem 2.0」（#101〜#104）MCP 第 21 ドメイン
//!
//! 4 ツール（累計 148 MCP ツール / 21 ドメイン）:
//! 1. `plan_lan_gpu_render_fabric` (#101)
//! 2. `configure_ar_live_studio_keyless` (#102)
//! 3. `generate_dmx512_osc_midi_ltc_sync` (#103)
//! 4. `analyze_pro_qc_scopes_cie_true_peak` (#104)

use crate::EditorSession;
use serde_json::{Value, json};
use ve_core::{
    CommandSource, EditCommand, FrameRate, GamutStandard, LanFabricNodeStatus, VirtualSetTheme,
    analyze_pro_qc_scopes, estimate_keyless_foreground_matte, generate_dmx_artnet_and_osc_frame,
    schedule_lan_render_tiles, synthesize_smpte_ltc_pcm, verify_tile_reassembly_sha256,
};
use ve_render::{AR_LIVE_STUDIO_V210_WGSL, validate_all_builtin_wgsl_shaders, validate_wgsl};

pub const DOMAIN_ID: &str = "v210_live_fabric_qc";
pub const DOMAIN_LABEL: &str =
    "v21.0 LAN レンダーファブリック・AR ライブスタジオ・DMX512/LTC・Pro QC スコープ (#101〜#104)";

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
            "name": "plan_lan_gpu_render_fabric",
            "description": "v21.0 #101: 分散型 LAN マルチマシン GPU レンダーファブリックを設定し、4K/8K フレームのタイル分割・耐障害再割当・SHA-256 結合検証プランを生成する。",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "enabled": { "type": "boolean" },
                    "tile_cols": { "type": "integer", "minimum": 1, "maximum": 8 },
                    "tile_rows": { "type": "integer", "minimum": 1, "maximum": 8 },
                    "frame_width": { "type": "integer", "minimum": 64, "maximum": 7680 },
                    "frame_height": { "type": "integer", "minimum": 64, "maximum": 4320 },
                    "frame_index": { "type": "integer", "minimum": 0 },
                    "simulate_node_failover": { "type": "boolean" },
                    "hud_overlay": { "type": "boolean" }
                }
            }
        }),
        json!({
            "name": "configure_ar_live_studio_keyless",
            "description": "v21.0 #102: リアルタイム AR ライブスタジオ（クロマキー不要前景分離・スピル抑制・3D 仮想セット・仮想モニター・第 19 本目 WGSL シェーダー）を設定＆診断する。",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "enabled": { "type": "boolean" },
                    "theme": {
                        "type": "string",
                        "enum": ["news_broadcast_desk", "cyber_esports_arena", "minimalist_loft", "sci_fi_command_bridge"]
                    },
                    "matte_threshold": { "type": "number", "minimum": 0.05, "maximum": 0.95 },
                    "edge_feather": { "type": "number", "minimum": 0.0, "maximum": 1.0 },
                    "spill_suppression": { "type": "number", "minimum": 0.0, "maximum": 1.0 },
                    "camera_yaw_deg": { "type": "number", "minimum": -45.0, "maximum": 45.0 },
                    "camera_pitch_deg": { "type": "number", "minimum": -25.0, "maximum": 25.0 },
                    "virtual_monitor_enabled": { "type": "boolean" },
                    "show_matte_pip": { "type": "boolean" }
                }
            }
        }),
        json!({
            "name": "generate_dmx512_osc_midi_ltc_sync",
            "description": "v21.0 #103: 双方向 OSC / MIDI / DMX512 (Art-Net 互換) 照明パケットおよび SMPTE 12M LTC バイフェーズ音声タイムコード波形を生成＆設定する。",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "enabled": { "type": "boolean" },
                    "artnet_universe": { "type": "integer", "minimum": 0, "maximum": 32767 },
                    "osc_port": { "type": "integer", "minimum": 1024, "maximum": 65535 },
                    "midi_channel": { "type": "integer", "minimum": 1, "maximum": 16 },
                    "beat_bpm": { "type": "number", "minimum": 40.0, "maximum": 240.0 },
                    "time_sec": { "type": "number", "minimum": 0.0 },
                    "color_reactive": { "type": "boolean" },
                    "show_dmx_hud": { "type": "boolean" }
                }
            }
        }),
        json!({
            "name": "analyze_pro_qc_scopes_cie_true_peak",
            "description": "v21.0 #104: CIE 1931 xy 色度図（Rec.709 / DCI-P3 / Rec.2020 ガモット検証）・3D LUT 格子変形・L/R 位相相関・4x True Peak (dBTP) プロフェッショナル QC スコープ群を設定＆診断する。",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "enabled": { "type": "boolean" },
                    "target_gamut": { "type": "string", "enum": ["rec709", "dci_p3", "rec2020"] },
                    "true_peak_limit_dbtp": { "type": "number", "minimum": -6.0, "maximum": 0.0 },
                    "lut_warmth_shift": { "type": "number", "minimum": -0.5, "maximum": 0.5 },
                    "lut_contrast_gain": { "type": "number", "minimum": 0.5, "maximum": 2.0 },
                    "invert_right_phase": { "type": "boolean" }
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
        "plan_lan_gpu_render_fabric" => Some(tool_lan_render_fabric(guard, args)),
        "configure_ar_live_studio_keyless" => Some(tool_ar_live_studio(guard, args)),
        "generate_dmx512_osc_midi_ltc_sync" => Some(tool_stage_lighting_ltc(guard, args)),
        "analyze_pro_qc_scopes_cie_true_peak" => Some(tool_pro_qc_scopes(guard, args)),
        _ => None,
    }
}

fn tool_lan_render_fabric(guard: &mut EditorSession, args: &Value) -> Result<Value, String> {
    let mut cfg = guard
        .project
        .active_scene()
        .map(|s| s.lan_render_fabric.clone())
        .unwrap_or_default();

    cfg.enabled = args
        .get("enabled")
        .and_then(|v| v.as_bool())
        .unwrap_or(true);
    if let Some(cols) = args.get("tile_cols").and_then(|v| v.as_u64()) {
        cfg.tile_cols = cols as u32;
    }
    if let Some(rows) = args.get("tile_rows").and_then(|v| v.as_u64()) {
        cfg.tile_rows = rows as u32;
    }
    if let Some(hud) = args.get("hud_overlay").and_then(|v| v.as_bool()) {
        cfg.hud_overlay = hud;
    }
    let sim_failover = args
        .get("simulate_node_failover")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    if sim_failover && cfg.nodes.len() >= 2 {
        cfg.nodes[1].status = LanFabricNodeStatus::Offline;
        cfg.nodes[1].last_heartbeat_ms = 0;
    }
    cfg.sanitize();

    let w = args
        .get("frame_width")
        .and_then(|v| v.as_u64())
        .unwrap_or(3840) as u32;
    let h = args
        .get("frame_height")
        .and_then(|v| v.as_u64())
        .unwrap_or(2160) as u32;
    let frame_index = args
        .get("frame_index")
        .and_then(|v| v.as_u64())
        .unwrap_or(0);

    let plan = schedule_lan_render_tiles(&cfg, w, h, 2_000, frame_index);
    let verified = verify_tile_reassembly_sha256(&plan);

    exec_mcp(
        guard,
        EditCommand::SetLanRenderFabric {
            lan_render_fabric: cfg.clone(),
        },
    )?;

    ok_json(json!({
        "ok": true,
        "version": "23.0.0",
        "roadmap_completed": "112/124",
        "feature": "#101 Distributed LAN Multi-Machine GPU Render Fabric",
        "active_nodes": plan.active_nodes,
        "offline_nodes": plan.offline_nodes,
        "total_tiles": plan.total_tiles,
        "reassigned_tiles": plan.reassigned_tiles,
        "estimated_speedup": plan.estimated_speedup,
        "sha256_verified": verified,
        "combined_frame_sha256": plan.combined_frame_sha256,
        "lan_render_fabric": cfg,
    }))
}

fn tool_ar_live_studio(guard: &mut EditorSession, args: &Value) -> Result<Value, String> {
    let mut cfg = guard
        .project
        .active_scene()
        .map(|s| s.ar_live_studio.clone())
        .unwrap_or_default();

    cfg.enabled = args
        .get("enabled")
        .and_then(|v| v.as_bool())
        .unwrap_or(true);
    if let Some(theme) = args.get("theme").and_then(|v| v.as_str()) {
        cfg.theme = match theme {
            "cyber_esports_arena" => VirtualSetTheme::CyberEsportsArena,
            "minimalist_loft" => VirtualSetTheme::MinimalistLoft,
            "sci_fi_command_bridge" => VirtualSetTheme::SciFiCommandBridge,
            _ => VirtualSetTheme::NewsBroadcastDesk,
        };
    }
    if let Some(v) = args.get("matte_threshold").and_then(|v| v.as_f64()) {
        cfg.matte_threshold = v as f32;
    }
    if let Some(v) = args.get("edge_feather").and_then(|v| v.as_f64()) {
        cfg.edge_feather = v as f32;
    }
    if let Some(v) = args.get("spill_suppression").and_then(|v| v.as_f64()) {
        cfg.spill_suppression = v as f32;
    }
    if let Some(v) = args.get("camera_yaw_deg").and_then(|v| v.as_f64()) {
        cfg.camera_yaw_deg = v as f32;
    }
    if let Some(v) = args.get("camera_pitch_deg").and_then(|v| v.as_f64()) {
        cfg.camera_pitch_deg = v as f32;
    }
    if let Some(v) = args
        .get("virtual_monitor_enabled")
        .and_then(|v| v.as_bool())
    {
        cfg.virtual_monitor_enabled = v;
    }
    if let Some(v) = args.get("show_matte_pip").and_then(|v| v.as_bool()) {
        cfg.show_matte_pip = v;
    }
    cfg.sanitize();

    let (w, h) = (32usize, 18usize);
    let mut luma = vec![0.10f32; w * h];
    let mut sat = vec![0.06f32; w * h];
    for y in 4..15 {
        for x in 10..22 {
            luma[y * w + x] = 0.82;
            sat[y * w + x] = 0.48;
        }
    }
    let (_matte, report) = estimate_keyless_foreground_matte(&luma, &sat, w, h, &cfg);
    let wgsl_v210_valid = validate_wgsl(AR_LIVE_STUDIO_V210_WGSL).is_ok();
    let all_wgsl = validate_all_builtin_wgsl_shaders();

    exec_mcp(
        guard,
        EditCommand::SetArLiveStudio {
            ar_live_studio: cfg.clone(),
        },
    )?;

    ok_json(json!({
        "ok": true,
        "version": "23.0.0",
        "roadmap_completed": "112/124",
        "feature": "#102 Realtime AR Live Studio (Keyless Matte + 3D Virtual Set)",
        "wgsl_v210_valid": wgsl_v210_valid,
        "total_builtin_wgsl_shaders": all_wgsl.len(),
        "all_wgsl_valid": all_wgsl.iter().all(|w| w.valid),
        "segmentation_report": report,
        "ar_live_studio": cfg,
    }))
}

fn tool_stage_lighting_ltc(guard: &mut EditorSession, args: &Value) -> Result<Value, String> {
    let mut cfg = guard
        .project
        .active_scene()
        .map(|s| s.stage_lighting_sync.clone())
        .unwrap_or_default();

    cfg.enabled = args
        .get("enabled")
        .and_then(|v| v.as_bool())
        .unwrap_or(true);
    if let Some(u) = args.get("artnet_universe").and_then(|v| v.as_u64()) {
        cfg.artnet_universe = u as u16;
    }
    if let Some(p) = args.get("osc_port").and_then(|v| v.as_u64()) {
        cfg.osc_port = p as u16;
    }
    if let Some(ch) = args.get("midi_channel").and_then(|v| v.as_u64()) {
        cfg.midi_channel = ch as u8;
    }
    if let Some(bpm) = args.get("beat_bpm").and_then(|v| v.as_f64()) {
        cfg.beat_bpm = bpm as f32;
    }
    if let Some(cr) = args.get("color_reactive").and_then(|v| v.as_bool()) {
        cfg.color_reactive = cr;
    }
    if let Some(hud) = args.get("show_dmx_hud").and_then(|v| v.as_bool()) {
        cfg.show_dmx_hud = hud;
    }
    cfg.sanitize();

    let time_sec = args.get("time_sec").and_then(|v| v.as_f64()).unwrap_or(5.0);
    let dmx = generate_dmx_artnet_and_osc_frame(&cfg, time_sec, [0.92, 0.42, 0.25], 1);
    let (_ltc_pcm, ltc_report) = synthesize_smpte_ltc_pcm(&cfg, time_sec, 48_000, 2);

    exec_mcp(
        guard,
        EditCommand::SetStageLightingSync {
            stage_lighting_sync: cfg.clone(),
        },
    )?;

    ok_json(json!({
        "ok": true,
        "version": "23.0.0",
        "roadmap_completed": "112/124",
        "feature": "#103 Bidirectional OSC/MIDI/DMX512 & SMPTE LTC Sync",
        "smpte_tc": dmx.smpte_tc,
        "artnet_packet_bytes_len": dmx.artnet_packet_bytes.len(),
        "dmx_channels_len": dmx.channels.len(),
        "osc_message_count": dmx.osc_messages.len(),
        "midi_cc_count": dmx.midi_cc_events.len(),
        "ltc_report": ltc_report,
        "stage_lighting_sync": cfg,
    }))
}

fn tool_pro_qc_scopes(guard: &mut EditorSession, args: &Value) -> Result<Value, String> {
    let mut cfg = guard
        .project
        .active_scene()
        .map(|s| s.pro_qc_scopes.clone())
        .unwrap_or_default();

    cfg.enabled = args
        .get("enabled")
        .and_then(|v| v.as_bool())
        .unwrap_or(true);
    if let Some(g) = args.get("target_gamut").and_then(|v| v.as_str()) {
        cfg.target_gamut = match g {
            "dci_p3" => GamutStandard::DciP3,
            "rec2020" => GamutStandard::Rec2020,
            _ => GamutStandard::Rec709,
        };
    }
    if let Some(v) = args.get("true_peak_limit_dbtp").and_then(|v| v.as_f64()) {
        cfg.true_peak_limit_dbtp = v as f32;
    }
    if let Some(v) = args.get("lut_warmth_shift").and_then(|v| v.as_f64()) {
        cfg.lut_warmth_shift = v as f32;
    }
    if let Some(v) = args.get("lut_contrast_gain").and_then(|v| v.as_f64()) {
        cfg.lut_contrast_gain = v as f32;
    }
    cfg.sanitize();

    let invert_right = args
        .get("invert_right_phase")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);

    let pixels = vec![
        [0.80, 0.25, 0.15],
        [0.20, 0.72, 0.28],
        [0.14, 0.22, 0.86],
        [0.62, 0.60, 0.58],
    ];
    let mut left = Vec::with_capacity(128);
    let mut right = Vec::with_capacity(128);
    for i in 0..128 {
        let s = ((i as f32) * 0.22).sin() * 0.52;
        left.push(s);
        right.push(if invert_right { -s } else { s * 0.98 });
    }
    let report = analyze_pro_qc_scopes(&pixels, &left, &right, &cfg);

    exec_mcp(
        guard,
        EditCommand::SetProQcScopes {
            pro_qc_scopes: cfg.clone(),
        },
    )?;

    ok_json(json!({
        "ok": true,
        "version": "23.0.0",
        "roadmap_completed": "112/124",
        "feature": "#104 Pro QC Scopes (CIE 1931 / 3D LUT / Phase / 4x True Peak)",
        "qc_report": report,
        "pro_qc_scopes": cfg,
    }))
}

//! v26.0「Studio OS Ultra — Zero-Downtime Live Play-Out, Archival Vault 2.0 & Complete Benchmark Suite」（#121〜#124）MCP 第 26 ドメイン
//!
//! 4 ツール（累計 168 MCP ツール / 26 ドメイン・ロードマップ全 124/124 項目完全達成）:
//! 1. `configure_live_playout_scte35` (#121)
//! 2. `archive_lto_ltfs_vault_manifest` (#122)
//! 3. `run_wgsl_24_pipeline_microbench` (#123)
//! 4. `certify_studio_os_v26_complete` (#124)

use crate::EditorSession;
use serde_json::{Value, json};
use ve_core::{
    BenchmarkResolutionTier, CommandSource, EditCommand, FrameRate, LtoGeneration,
    PlayoutFailoverMode, evaluate_playout_automation_schedule,
    evaluate_studio_os_v26_certification, evaluate_wgsl_pipeline_micro_benchmark,
    verify_ltfs_vault_archive_roundtrip,
};
use ve_render::{PLAYOUT_SCTE35_V260_WGSL, validate_all_builtin_wgsl_shaders, validate_wgsl};

pub const DOMAIN_ID: &str = "v260_playout_lto_bench_certified";
pub const DOMAIN_LABEL: &str = "v26.0 24/7 SCTE-35 プレイアウト・LTO/LTFS Vault・24 WGSL ベンチ・Studio OS 完全認定 (#121〜#124)";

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
            "name": "configure_live_playout_scte35",
            "description": "v26.0 #121: 24/7 無停止オートメーション・プレイアウト（ANSI/SCTE-35 広告挿入パケット＆MPEG-2 CRC-32・フェイルセーフ緊急差し替え）を設定し、第 24 本目 WGSL シェーダーを検証する。",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "enabled": { "type": "boolean" },
                    "channel_id": { "type": "string" },
                    "failover_mode": {
                        "type": "string",
                        "enum": ["hold_last_good_frame", "emergency_slate", "backup_playlist_loop"]
                    },
                    "failover_active": { "type": "boolean" }
                }
            }
        }),
        json!({
            "name": "archive_lto_ltfs_vault_manifest",
            "description": "v26.0 #122: LTO-8/9/10 テープ＆コールドストレージ向けに 512B POSIX USTAR TAR ヘッダ群・LTFS Index v2.5 XML マニフェスト・冗長パリティ容量を検証生成しシーンへ反映する。",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "enabled": { "type": "boolean" },
                    "tape_barcode": { "type": "string" },
                    "generation": {
                        "type": "string",
                        "enum": ["lto8_12tb", "lto9_18tb", "lto10_36tb"]
                    },
                    "parity_redundancy_pct": { "type": "integer", "minimum": 5, "maximum": 50 }
                }
            }
        }),
        json!({
            "name": "run_wgsl_24_pipeline_microbench",
            "description": "v26.0 #123: 全 24 本組み込み WGSL Compute シェーダーを Naga 静的検証し、1080p/4K/8K 帯域モデルで決定論マイクロベンチマーク＆回帰トレースを算出する。",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "enabled": { "type": "boolean" },
                    "resolution_tier": {
                        "type": "string",
                        "enum": ["hd_1080p", "uhd_4k", "uhd_8k"]
                    },
                    "target_fps": { "type": "number", "minimum": 24.0, "maximum": 240.0 }
                }
            }
        }),
        json!({
            "name": "certify_studio_os_v26_complete",
            "description": "v26.0 #124: Studio OS v26.0 Ultra 完全認定スイートを実行し、124/124 ロードマップ・168 MCP ツール / 26 ドメイン・全 24 本 WGSL・ゼロ unsafe の最終認定証明書を発行する。",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "enabled": { "type": "boolean" }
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
        "configure_live_playout_scte35" => Some(handle_live_playout(args, guard)),
        "archive_lto_ltfs_vault_manifest" => Some(handle_lto_ltfs_vault(args, guard)),
        "run_wgsl_24_pipeline_microbench" => Some(handle_wgsl_microbench(args, guard)),
        "certify_studio_os_v26_complete" => Some(handle_studio_os_certified(args, guard)),
        _ => None,
    }
}

fn handle_live_playout(args: &Value, guard: &mut EditorSession) -> Result<Value, String> {
    let mut cfg = guard
        .project
        .active_scene()
        .map(|s| s.live_playout.clone())
        .unwrap_or_default();

    cfg.enabled = args.get("enabled").and_then(Value::as_bool).unwrap_or(true);
    if let Some(ch) = args.get("channel_id").and_then(Value::as_str) {
        cfg.channel_id = ch.to_string();
    }
    if let Some(m) = args.get("failover_mode").and_then(Value::as_str) {
        cfg.failover_mode = match m {
            "hold_last_good_frame" => PlayoutFailoverMode::HoldLastGoodFrame,
            "backup_playlist_loop" => PlayoutFailoverMode::BackupPlaylistLoop,
            _ => PlayoutFailoverMode::EmergencySlate,
        };
    }
    if let Some(v) = args.get("failover_active").and_then(Value::as_bool) {
        cfg.failover_active = v;
    }
    cfg.sanitize();

    exec_mcp(
        guard,
        EditCommand::SetLivePlayout {
            live_playout: cfg.clone(),
        },
    )?;

    let report = evaluate_playout_automation_schedule(&cfg);
    let wgsl_24th_valid = validate_wgsl(PLAYOUT_SCTE35_V260_WGSL).is_ok();
    let all_wgsl = validate_all_builtin_wgsl_shaders();

    ok_json(json!({
        "ok": true,
        "roadmap_item": "#121",
        "version": "26.0.0",
        "roadmap_completed": "124/124",
        "wgsl_24th_valid": wgsl_24th_valid,
        "validated_wgsl_count": all_wgsl.iter().filter(|c| c.valid).count(),
        "playout_report": report,
        "config": cfg
    }))
}

fn handle_lto_ltfs_vault(args: &Value, guard: &mut EditorSession) -> Result<Value, String> {
    let mut cfg = guard
        .project
        .active_scene()
        .map(|s| s.lto_ltfs_vault.clone())
        .unwrap_or_default();

    cfg.enabled = args.get("enabled").and_then(Value::as_bool).unwrap_or(true);
    if let Some(b) = args.get("tape_barcode").and_then(Value::as_str) {
        cfg.tape_barcode = b.to_string();
    }
    if let Some(g) = args.get("generation").and_then(Value::as_str) {
        cfg.generation = match g {
            "lto8_12tb" => LtoGeneration::Lto8TwelveTb,
            "lto10_36tb" => LtoGeneration::Lto10ThirtySixTb,
            _ => LtoGeneration::Lto9EighteenTb,
        };
    }
    if let Some(p) = args.get("parity_redundancy_pct").and_then(Value::as_u64) {
        cfg.parity_redundancy_pct = p as u32;
    }
    cfg.sanitize();

    exec_mcp(
        guard,
        EditCommand::SetLtoLtfsVault {
            lto_ltfs_vault: cfg.clone(),
        },
    )?;

    let (xml, report) = verify_ltfs_vault_archive_roundtrip(&cfg);
    ok_json(json!({
        "ok": true,
        "roadmap_item": "#122",
        "version": "26.0.0",
        "roadmap_completed": "124/124",
        "vault_report": report,
        "ltfs_xml_preview": xml.lines().take(10).collect::<Vec<_>>().join("\n"),
        "config": cfg
    }))
}

fn handle_wgsl_microbench(args: &Value, guard: &mut EditorSession) -> Result<Value, String> {
    let mut cfg = guard
        .project
        .active_scene()
        .map(|s| s.wgsl_bench_suite.clone())
        .unwrap_or_default();

    cfg.enabled = args.get("enabled").and_then(Value::as_bool).unwrap_or(true);
    if let Some(t) = args.get("resolution_tier").and_then(Value::as_str) {
        cfg.resolution_tier = match t {
            "hd_1080p" => BenchmarkResolutionTier::Hd1080p,
            "uhd_8k" => BenchmarkResolutionTier::Uhd8k,
            _ => BenchmarkResolutionTier::Uhd4k,
        };
    }
    if let Some(fps) = args.get("target_fps").and_then(Value::as_f64) {
        cfg.target_fps = fps as f32;
    }
    cfg.sanitize();

    exec_mcp(
        guard,
        EditCommand::SetWgslBenchSuite {
            wgsl_bench_suite: cfg.clone(),
        },
    )?;

    let checks = validate_all_builtin_wgsl_shaders();
    let tuples: Vec<(&str, &str, bool)> = checks
        .iter()
        .map(|c| (c.name, c.milestone, c.valid))
        .collect();
    let report = evaluate_wgsl_pipeline_micro_benchmark(&cfg, &tuples);

    ok_json(json!({
        "ok": true,
        "roadmap_item": "#123",
        "version": "26.0.0",
        "roadmap_completed": "124/124",
        "benchmark_report": report,
        "config": cfg
    }))
}

fn handle_studio_os_certified(args: &Value, guard: &mut EditorSession) -> Result<Value, String> {
    let mut cfg = guard
        .project
        .active_scene()
        .map(|s| s.studio_os_v26_certified.clone())
        .unwrap_or_default();

    cfg.enabled = args.get("enabled").and_then(Value::as_bool).unwrap_or(true);
    cfg.sanitize();

    exec_mcp(
        guard,
        EditCommand::SetStudioOsV26Certified {
            studio_os_v26_certified: cfg.clone(),
        },
    )?;

    let catalog = super::tool_domain_catalog();
    let actual_domains = catalog.len();
    let actual_tools: usize = catalog.iter().map(|d| d.tool_count).sum();
    let checks = validate_all_builtin_wgsl_shaders();
    let actual_wgsl_valid = checks.iter().filter(|c| c.valid).count();

    let cert = evaluate_studio_os_v26_certification(
        &cfg,
        124,
        actual_tools,
        actual_domains,
        actual_wgsl_valid,
    );

    ok_json(json!({
        "ok": true,
        "roadmap_item": "#124",
        "version": "26.0.0",
        "roadmap_completed": "124/124",
        "mcp_total_tools": actual_tools,
        "mcp_domains": actual_domains,
        "validated_wgsl_count": actual_wgsl_valid,
        "certification_report": cert,
        "config": cfg
    }))
}

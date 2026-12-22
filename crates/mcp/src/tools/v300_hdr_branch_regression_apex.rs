//! v30.0「Studio OS Apex Edition」（#137〜#140）MCP 第 30 ドメイン
//!
//! 4 ツール（累計 184 MCP ツール / 30 ドメイン・全 28 本 WGSL シェーダー・140/140 完全認定）:
//! 1. `calibrate_hdr_3d_lut_delta_e2000` (#137)
//! 2. `manage_git_branch_timeline_snapshot` (#138)
//! 3. `run_zero_regression_harness_v30` (#139)
//! 4. `certify_studio_os_v30_apex` (#140)

use crate::EditorSession;
use crate::tools::{tool_definitions, tool_domain_catalog};
use serde_json::{Value, json};
use ve_core::{
    ApexCertificationTier, BranchMergeStrategy, CommandSource, EditCommand, FrameRate,
    HdrMasteringTarget, RegressionGateProfile, create_timeline_snapshot,
    evaluate_hdr_lut_calibration_v300, evaluate_studio_os_v30_apex_certification,
    evaluate_zero_regression_harness, verify_branch_timeline_dag,
};
use ve_render::{HDR_DELTAE2000_V300_WGSL, validate_all_builtin_wgsl_shaders, validate_wgsl};

pub const DOMAIN_ID: &str = "v300_hdr_branch_regression_apex";
pub const DOMAIN_LABEL: &str = "v30.0 Studio OS Apex Edition — HDR ΔE2000・ブランチタイムライン・回帰ゲート・140/140 完全認定 (#137〜#140)";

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
            "name": "calibrate_hdr_3d_lut_delta_e2000",
            "description": "v30.0 #137: ハードウェア HDR キャリブレーション＆3D LUT 検証レポートを実行し、第 28 WGSL シェーダーと 12 パッチ CIEDE2000 ΔE2000 を計測する。",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "enabled": { "type": "boolean" },
                    "target": {
                        "type": "string",
                        "enum": ["rec2020_pq_1000", "rec2020_pq_4000", "hlg_1000", "dci_p3_d65"]
                    },
                    "peak_nits": { "type": "number", "minimum": 100.0, "maximum": 10000.0 },
                    "lut_grid_size": { "type": "integer", "enum": [17, 33, 65] },
                    "delta_e_threshold": { "type": "number", "minimum": 0.2, "maximum": 5.0 },
                    "white_point_gain": {
                        "type": "array",
                        "items": { "type": "number" },
                        "minItems": 3,
                        "maxItems": 3
                    },
                    "show_delta_e_hud": { "type": "boolean" }
                }
            }
        }),
        json!({
            "name": "manage_git_branch_timeline_snapshot",
            "description": "v30.0 #138: クラッシュレス分散キャッシュ＆プロジェクトスナップショット Git-like ブランチタイムラインを更新し、SHA-256 DAG 整合性と WAL 復旧準備状態を検証する。",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "enabled": { "type": "boolean" },
                    "branch_name": { "type": "string" },
                    "commit_message": { "type": "string" },
                    "merge_strategy": {
                        "type": "string",
                        "enum": ["fast_forward_or_3way", "ours", "theirs"]
                    },
                    "distributed_cache_replicas": { "type": "integer", "minimum": 1, "maximum": 8 },
                    "enable_wal_journal": { "type": "boolean" },
                    "create_snapshot": { "type": "boolean" },
                    "show_branch_hud": { "type": "boolean" }
                }
            }
        }),
        json!({
            "name": "run_zero_regression_harness_v30",
            "description": "v30.0 #139: 全 28 WGSL シェーダー・全 184 MCP ツール / 30 ドメイン・フレーム/メモリ予算のパフォーマンス回帰自動ゲート（Zero-Regression Harness）を実行する。",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "enabled": { "type": "boolean" },
                    "profile": {
                        "type": "string",
                        "enum": ["strict_release_ci", "realtime_4k60", "archive_8k30"]
                    },
                    "max_frame_budget_ms": { "type": "number", "minimum": 4.0, "maximum": 100.0 },
                    "max_memory_mb": { "type": "number", "minimum": 64.0, "maximum": 4096.0 },
                    "show_regression_hud": { "type": "boolean" }
                }
            }
        }),
        json!({
            "name": "certify_studio_os_v30_apex",
            "description": "v30.0 #140: Studio OS v30.0 Apex 完全認定スイートを実行し、140/140 ロードマップ・全 28 WGSL・全 184 MCP ツール / 30 ドメインの SHA-256 認定証を発行する。",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "enabled": { "type": "boolean" },
                    "tier": {
                        "type": "string",
                        "enum": ["studio_os_apex_140", "broadcast_master_apex", "cinema_finishing_apex"]
                    },
                    "studio_name": { "type": "string" },
                    "show_apex_badge_hud": { "type": "boolean" }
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
        "calibrate_hdr_3d_lut_delta_e2000" => Some(call_calibrate_hdr(guard, args)),
        "manage_git_branch_timeline_snapshot" => Some(call_branch_timeline(guard, args)),
        "run_zero_regression_harness_v30" => Some(call_zero_regression(guard, args)),
        "certify_studio_os_v30_apex" => Some(call_certify_apex(guard, args)),
        _ => None,
    }
}

fn call_calibrate_hdr(guard: &mut EditorSession, args: &Value) -> Result<Value, String> {
    let scene = guard
        .project
        .active_scene()
        .ok_or_else(|| "no active scene".to_string())?;
    let mut cfg = scene.hdr_calibration.clone();

    if let Some(v) = args.get("enabled").and_then(Value::as_bool) {
        cfg.enabled = v;
    } else {
        cfg.enabled = true;
    }
    if let Some(t) = args.get("target").and_then(Value::as_str) {
        cfg.target = match t {
            "rec2020_pq_4000" => HdrMasteringTarget::Rec2020Pq4000,
            "hlg_1000" => HdrMasteringTarget::Hlg1000Broadcast,
            "dci_p3_d65" => HdrMasteringTarget::DciP3D65Reference,
            _ => HdrMasteringTarget::Rec2020Pq1000,
        };
        cfg.peak_nits = cfg.target.default_peak_nits();
    }
    if let Some(v) = args.get("peak_nits").and_then(Value::as_f64) {
        cfg.peak_nits = v as f32;
    }
    if let Some(v) = args.get("lut_grid_size").and_then(Value::as_u64) {
        cfg.lut_grid_size = v as u32;
    }
    if let Some(v) = args.get("delta_e_threshold").and_then(Value::as_f64) {
        cfg.delta_e_threshold = v as f32;
    }
    if let Some(arr) = args.get("white_point_gain").and_then(Value::as_array)
        && arr.len() == 3
    {
        cfg.white_point_gain = [
            arr[0].as_f64().unwrap_or(1.0) as f32,
            arr[1].as_f64().unwrap_or(1.0) as f32,
            arr[2].as_f64().unwrap_or(1.0) as f32,
        ];
    }
    if let Some(v) = args.get("show_delta_e_hud").and_then(Value::as_bool) {
        cfg.show_delta_e_hud = v;
    }
    cfg = cfg.sanitized();

    exec_mcp(
        guard,
        EditCommand::SetHdrCalibration {
            hdr_calibration: cfg.clone(),
        },
    )?;

    let report = evaluate_hdr_lut_calibration_v300(&cfg);
    let wgsl_28th_valid = validate_wgsl(HDR_DELTAE2000_V300_WGSL).is_ok();
    let all_wgsl = validate_all_builtin_wgsl_shaders();

    ok_json(json!({
        "ok": true,
        "roadmap_item": "#137",
        "config": cfg,
        "calibration_report": report,
        "wgsl_28th_shader": "hdr_deltae2000_v300.wgsl",
        "wgsl_28th_valid": wgsl_28th_valid,
        "builtin_wgsl_total": all_wgsl.len(),
        "builtin_wgsl_all_valid": all_wgsl.iter().all(|c| c.valid),
    }))
}

fn call_branch_timeline(guard: &mut EditorSession, args: &Value) -> Result<Value, String> {
    let scene_snapshot = guard
        .project
        .active_scene()
        .ok_or_else(|| "no active scene".to_string())?
        .clone();
    let mut cfg = scene_snapshot.branch_timeline.clone();

    if let Some(v) = args.get("enabled").and_then(Value::as_bool) {
        cfg.enabled = v;
    } else {
        cfg.enabled = true;
    }
    if let Some(m) = args.get("merge_strategy").and_then(Value::as_str) {
        cfg.merge_strategy = match m {
            "ours" => BranchMergeStrategy::OursPreferred,
            "theirs" => BranchMergeStrategy::TheirsPreferred,
            _ => BranchMergeStrategy::FastForwardOrThreeWay,
        };
    }
    if let Some(v) = args
        .get("distributed_cache_replicas")
        .and_then(Value::as_u64)
    {
        cfg.distributed_cache_replicas = v as u32;
    }
    if let Some(v) = args.get("enable_wal_journal").and_then(Value::as_bool) {
        cfg.enable_wal_journal = v;
    }
    if let Some(v) = args.get("show_branch_hud").and_then(Value::as_bool) {
        cfg.show_branch_hud = v;
    }

    let branch = args
        .get("branch_name")
        .and_then(Value::as_str)
        .unwrap_or(&cfg.active_branch)
        .to_string();
    let msg = args
        .get("commit_message")
        .and_then(Value::as_str)
        .unwrap_or("MCP timeline snapshot")
        .to_string();
    let do_snap = args
        .get("create_snapshot")
        .and_then(Value::as_bool)
        .unwrap_or(true);

    let created = if do_snap {
        Some(create_timeline_snapshot(
            &scene_snapshot,
            &mut cfg,
            &branch,
            &msg,
        ))
    } else {
        cfg.active_branch = branch;
        None
    };
    cfg = cfg.sanitized();

    exec_mcp(
        guard,
        EditCommand::SetBranchTimeline {
            branch_timeline: cfg.clone(),
        },
    )?;

    let report = verify_branch_timeline_dag(&scene_snapshot, &cfg);
    ok_json(json!({
        "ok": true,
        "roadmap_item": "#138",
        "config": cfg,
        "created_snapshot": created,
        "branch_report": report,
    }))
}

fn call_zero_regression(guard: &mut EditorSession, args: &Value) -> Result<Value, String> {
    let scene = guard
        .project
        .active_scene()
        .ok_or_else(|| "no active scene".to_string())?;
    let mut cfg = scene.zero_regression.clone();

    if let Some(v) = args.get("enabled").and_then(Value::as_bool) {
        cfg.enabled = v;
    } else {
        cfg.enabled = true;
    }
    if let Some(p) = args.get("profile").and_then(Value::as_str) {
        cfg.profile = match p {
            "realtime_4k60" => RegressionGateProfile::Realtime4k60Budget,
            "archive_8k30" => RegressionGateProfile::Archive8k30Budget,
            _ => RegressionGateProfile::StrictReleaseCi,
        };
    }
    if let Some(v) = args.get("max_frame_budget_ms").and_then(Value::as_f64) {
        cfg.max_frame_budget_ms = v as f32;
    }
    if let Some(v) = args.get("max_memory_mb").and_then(Value::as_f64) {
        cfg.max_memory_mb = v as f32;
    }
    if let Some(v) = args.get("show_regression_hud").and_then(Value::as_bool) {
        cfg.show_regression_hud = v;
    }
    cfg = cfg.sanitized();

    exec_mcp(
        guard,
        EditCommand::SetZeroRegression {
            zero_regression: cfg.clone(),
        },
    )?;

    let all_wgsl = validate_all_builtin_wgsl_shaders();
    let tuples: Vec<(&str, &str, bool)> = all_wgsl
        .iter()
        .map(|c| (c.name, c.milestone, c.valid))
        .collect();
    let mcp_total = tool_definitions().as_array().map_or(0, Vec::len);
    let mcp_domains = tool_domain_catalog().len();
    let report = evaluate_zero_regression_harness(&cfg, &tuples, mcp_total, mcp_domains);

    ok_json(json!({
        "ok": true,
        "roadmap_item": "#139",
        "config": cfg,
        "regression_report": report,
    }))
}

fn call_certify_apex(guard: &mut EditorSession, args: &Value) -> Result<Value, String> {
    let scene = guard
        .project
        .active_scene()
        .ok_or_else(|| "no active scene".to_string())?;
    let mut cfg = scene.apex_certification.clone();

    if let Some(v) = args.get("enabled").and_then(Value::as_bool) {
        cfg.enabled = v;
    } else {
        cfg.enabled = true;
    }
    if let Some(t) = args.get("tier").and_then(Value::as_str) {
        cfg.tier = match t {
            "broadcast_master_apex" => ApexCertificationTier::BroadcastMasterApex,
            "cinema_finishing_apex" => ApexCertificationTier::CinemaFinishingApex,
            _ => ApexCertificationTier::StudioOsApex140,
        };
    }
    if let Some(s) = args.get("studio_name").and_then(Value::as_str) {
        cfg.studio_name = s.to_string();
    }
    if let Some(v) = args.get("show_apex_badge_hud").and_then(Value::as_bool) {
        cfg.show_apex_badge_hud = v;
    }
    cfg = cfg.sanitized();

    exec_mcp(
        guard,
        EditCommand::SetApexCertification {
            apex_certification: cfg.clone(),
        },
    )?;

    let all_wgsl = validate_all_builtin_wgsl_shaders();
    let wgsl_valid = all_wgsl.iter().filter(|c| c.valid).count();
    let mcp_total = tool_definitions().as_array().map_or(0, Vec::len);
    let mcp_domains = tool_domain_catalog().len();
    let report = evaluate_studio_os_v30_apex_certification(
        &cfg,
        140,
        140,
        mcp_total,
        mcp_domains,
        wgsl_valid,
    );

    ok_json(json!({
        "ok": true,
        "roadmap_item": "#140",
        "version": "30.0.0",
        "roadmap_completed": "140/140",
        "mcp_total_tools": mcp_total,
        "mcp_domains": mcp_domains,
        "validated_wgsl_count": wgsl_valid,
        "config": cfg,
        "apex_report": report,
    }))
}

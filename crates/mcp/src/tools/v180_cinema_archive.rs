//! v18.0「Next-Gen Autonomous Cinema & Post-Quantum Long-Term Archive」(#89〜#92) 内蔵 MCP ツール群
//! （4 ツール / 第 18 ドメイン・全 **136 MCP ツール / 18 ドメイン**・ロードマップ **92/92 100%** 達成！）:
//!
//! - #89 `direct_autonomous_multicam_pacing`: 自律マルチカム監督 AI・感情曲線ペーシング生成・1-Undo タイムラインマーカー配置
//! - #90 `generate_procedural_3d_world_weather_crowd`: 日英プロンプト解析・fBm 地形・雨雪雷・Craig Reynolds Boids 群衆生成
//! - #91 `package_smpte_dcp_imf_master`: SMPTE DCP/IMF XYZ D65 12-bit 変換・第 16 WGSL 検証・CPL/PKL/ASSETMAP XML 生成＆準拠監査
//! - #92 `seal_and_recover_pq_parity_archive`: 耐量子 WOTS+ (SHA-256) 署名＆GF(2^8) Reed-Solomon 2 シャード同時消失自己修復検証＆50 年再現マニフェスト

use super::*;
use crate::session::EditorSession;
use ve_core::{
    EmotionPacingArc, MasteringPackageFormat, PqSignatureScheme, WeatherCondition,
    WorldBiomePreset, audit_dcp_imf_compliance, build_50_year_repro_manifest_json,
    build_autonomous_director_markers_command, encode_gf256_rs_parity_archive,
    generate_smpte_assetmap_xml, generate_smpte_cpl_xml, generate_smpte_pkl_xml,
    parse_world_prompt_to_config, pq_wots_keygen_and_sign, pq_wots_verify,
    recover_gf256_rs_parity_archive, sample_procedural_fbm_height, simulate_crowd_boids_at_time,
    synthesize_emotion_curve_and_cues,
};
use ve_render::{
    DCP_XYZ_D65_12BIT_V180_WGSL, LinearImage, LinearPremul, decode_dcp_xyz12_to_linear_image,
    encode_linear_image_to_dcp_xyz12, validate_all_builtin_wgsl_shaders, validate_wgsl,
};

pub const DOMAIN_ID: &str = "v180_cinema_archive";
pub const DOMAIN_LABEL: &str = "v18.0 自律マルチカム監督AI・プロシージャル3D世界＆群衆・SMPTE DCP/IMF・耐量子長期アーカイブ (#89〜#92)";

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

fn parse_arc(s: &str) -> EmotionPacingArc {
    match s.trim().to_ascii_lowercase().as_str() {
        "documentary" | "documentary_calm" => EmotionPacingArc::DocumentaryCalm,
        "shorts" | "high_energy_shorts" => EmotionPacingArc::HighEnergyShorts,
        "podcast" | "podcast_conversation" => EmotionPacingArc::PodcastConversation,
        _ => EmotionPacingArc::DramaticBuild,
    }
}

fn parse_biome(s: &str) -> WorldBiomePreset {
    match s.trim().to_ascii_lowercase().as_str() {
        "alpine" | "alpine_mountains" => WorldBiomePreset::AlpineMountains,
        "desert" | "desert_canyon" => WorldBiomePreset::DesertCanyon,
        "ocean" | "ocean_archipelago" => WorldBiomePreset::OceanArchipelago,
        _ => WorldBiomePreset::CyberpunkMetropolis,
    }
}

fn parse_weather(s: &str) -> WeatherCondition {
    match s.trim().to_ascii_lowercase().as_str() {
        "clear" | "clear_sun" => WeatherCondition::ClearSun,
        "snow" | "blizzard_snow" => WeatherCondition::BlizzardSnow,
        "thunder" | "thunderstorm" => WeatherCondition::Thunderstorm,
        _ => WeatherCondition::HeavyRain,
    }
}

fn parse_mastering_format(s: &str) -> MasteringPackageFormat {
    match s.trim().to_ascii_lowercase().as_str() {
        "dcp4k" | "smpte_dcp4k" | "4k" => MasteringPackageFormat::SmpteDcp4k,
        "imf" | "smpte_imf_app2_e" | "imf_app2e" => MasteringPackageFormat::SmpteImfApp2E,
        _ => MasteringPackageFormat::SmpteDcp2k,
    }
}

fn parse_pq_scheme(s: &str) -> PqSignatureScheme {
    match s.trim().to_ascii_lowercase().as_str() {
        "lamport" | "lamport_sha256_merkle" => PqSignatureScheme::LamportSha256Merkle,
        _ => PqSignatureScheme::WotsPlusSha256,
    }
}

pub fn definitions() -> Vec<Value> {
    vec![
        json!({
            "name": "direct_autonomous_multicam_pacing",
            "description": "v18.0 #89: 視聴者感情曲線（Valence / Arousal / Pacing BPM）をモデル化し、自律マルチカム自動スイッチング＆B-roll キューシート生成および 1-Undo タイムラインマーカー配置を実行する。",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "enabled": { "type": "boolean" },
                    "arc_preset": { "type": "string", "enum": ["dramatic_build", "documentary_calm", "high_energy_shorts", "podcast_conversation"] },
                    "camera_count": { "type": "integer", "minimum": 2, "maximum": 9 },
                    "total_duration_sec": { "type": "number" },
                    "auto_insert_broll": { "type": "boolean" },
                    "apply_markers": { "type": "boolean" },
                    "seed": { "type": "integer" }
                }
            }
        }),
        json!({
            "name": "generate_procedural_3d_world_weather_crowd",
            "description": "v18.0 #90: 日英テキストプロンプトまたはパラメータからプロシージャル 3D 世界（fBm 地形・サイバーパンク都市・アルプス・砂漠・海）・雨雪雷気象・Craig Reynolds Boids 群衆を完全オフライン決定論生成する。",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "enabled": { "type": "boolean" },
                    "prompt": { "type": "string" },
                    "biome": { "type": "string" },
                    "weather": { "type": "string" },
                    "crowd_boids_count": { "type": "integer", "minimum": 0, "maximum": 96 },
                    "weather_intensity": { "type": "number" },
                    "sample_time_sec": { "type": "number" }
                }
            }
        }),
        json!({
            "name": "package_smpte_dcp_imf_master",
            "description": "v18.0 #91: SMPTE ST 429 DCP / ST 2067 IMF マスタリング設定を更新し、CIE XYZ D65 12-bit 2.6γ 変換・第 16 WGSL シェーダー検証・CPL/PKL/ASSETMAP XML 生成および準拠監査を実行する。",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "enabled": { "type": "boolean" },
                    "format": { "type": "string", "enum": ["smpte_dcp2k", "smpte_dcp4k", "smpte_imf_app2_e"] },
                    "content_title": { "type": "string" },
                    "issuer": { "type": "string" },
                    "xyz_d65_12bit_enabled": { "type": "boolean" },
                    "target_bitrate_mbps": { "type": "number" },
                    "link_atmos_adm_bwf": { "type": "boolean" }
                }
            }
        }),
        json!({
            "name": "seal_and_recover_pq_parity_archive",
            "description": "v18.0 #92: 50 年長期保存アーカイブ向けに 50 年再現環境マニフェスト生成、ポスト量子 WOTS+ (SHA-256) ハッシュ署名＆改ざん検証、および GF(2^8) Reed-Solomon 2 シャード同時消失からの完全自己修復検証を実行する。",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "enabled": { "type": "boolean" },
                    "scheme": { "type": "string", "enum": ["wots_plus_sha256", "lamport_sha256_merkle"] },
                    "retention_years": { "type": "integer", "minimum": 5, "maximum": 200 },
                    "data_shards": { "type": "integer", "minimum": 2, "maximum": 16 },
                    "parity_shards": { "type": "integer", "minimum": 1, "maximum": 8 },
                    "seed": { "type": "string" }
                }
            }
        }),
    ]
}

pub fn try_call(
    guard: &mut EditorSession,
    fps: FrameRate,
    name: &str,
    args: &Value,
) -> Option<Result<Value, String>> {
    match name {
        "direct_autonomous_multicam_pacing" => {
            Some(call_direct_autonomous_multicam_pacing(guard, fps, args))
        }
        "generate_procedural_3d_world_weather_crowd" => {
            Some(call_generate_procedural_3d_world_weather_crowd(guard, args))
        }
        "package_smpte_dcp_imf_master" => Some(call_package_smpte_dcp_imf_master(guard, args)),
        "seal_and_recover_pq_parity_archive" => {
            Some(call_seal_and_recover_pq_parity_archive(guard, args))
        }
        _ => None,
    }
}

fn call_direct_autonomous_multicam_pacing(
    guard: &mut EditorSession,
    fps: FrameRate,
    args: &Value,
) -> Result<Value, String> {
    let mut cfg = guard
        .project
        .active_scene()
        .map(|s| s.autonomous_director.clone())
        .ok_or_else(|| "アクティブシーンが存在しません".to_string())?;

    cfg.enabled = args.get("enabled").and_then(Value::as_bool).unwrap_or(true);
    if let Some(arc) = args.get("arc_preset").and_then(Value::as_str) {
        cfg.arc_preset = parse_arc(arc);
    }
    if let Some(cams) = args.get("camera_count").and_then(Value::as_u64) {
        cfg.camera_count = (cams as usize).clamp(2, 9);
    }
    if let Some(broll) = args.get("auto_insert_broll").and_then(Value::as_bool) {
        cfg.auto_insert_broll = broll;
    }

    let dur = args
        .get("total_duration_sec")
        .and_then(Value::as_f64)
        .unwrap_or(24.0)
        .clamp(4.0, 3600.0);
    let seed = args.get("seed").and_then(Value::as_u64).unwrap_or(2026);
    let report = synthesize_emotion_curve_and_cues(&mut cfg, dur, seed);

    let apply_markers = args
        .get("apply_markers")
        .and_then(Value::as_bool)
        .unwrap_or(true);
    let mut cmds = vec![EditCommand::SetAutonomousDirector {
        autonomous_director: cfg.clone(),
    }];
    if apply_markers {
        cmds.push(build_autonomous_director_markers_command(&cfg, fps));
    }
    exec_mcp(
        guard,
        EditCommand::Batch {
            label: "Autonomous Multicam Director Plan".to_string(),
            commands: cmds,
        },
    )?;

    ok_json(json!({
        "ok": true,
        "arc_preset": cfg.arc_preset,
        "report": report,
        "cue_count": cfg.cue_sheet.len(),
        "markers_applied": apply_markers,
        "version": "23.0.0",
        "roadmap_completed": "112/124"
    }))
}

fn call_generate_procedural_3d_world_weather_crowd(
    guard: &mut EditorSession,
    args: &Value,
) -> Result<Value, String> {
    let mut cfg = guard
        .project
        .active_scene()
        .map(|s| s.procedural_world.clone())
        .ok_or_else(|| "アクティブシーンが存在しません".to_string())?;

    if let Some(prompt) = args.get("prompt").and_then(Value::as_str) {
        cfg = parse_world_prompt_to_config(prompt, &cfg);
    }
    if let Some(v) = args.get("enabled").and_then(Value::as_bool) {
        cfg.enabled = v;
    } else {
        cfg.enabled = true;
    }
    if let Some(b) = args.get("biome").and_then(Value::as_str) {
        cfg.biome = parse_biome(b);
    }
    if let Some(w) = args.get("weather").and_then(Value::as_str) {
        cfg.weather = parse_weather(w);
    }
    if let Some(c) = args.get("crowd_boids_count").and_then(Value::as_u64) {
        cfg.crowd_boids_count = (c as u32).clamp(0, 96);
    }
    if let Some(wi) = args.get("weather_intensity").and_then(Value::as_f64) {
        cfg.weather_intensity = (wi as f32).clamp(0.0, 1.0);
    }

    exec_mcp(
        guard,
        EditCommand::SetProceduralWorld {
            procedural_world: cfg.clone(),
        },
    )?;

    let sample_t = args
        .get("sample_time_sec")
        .and_then(Value::as_f64)
        .unwrap_or(1.5);
    let boids = simulate_crowd_boids_at_time(&cfg, sample_t);
    let terrain_center_h = sample_procedural_fbm_height(0.5, 0.5, cfg.terrain_octaves, cfg.seed);

    ok_json(json!({
        "ok": true,
        "world": cfg,
        "terrain_center_height": terrain_center_h,
        "simulated_boids_count": boids.len(),
        "version": "23.0.0",
        "roadmap_completed": "112/124"
    }))
}

fn call_package_smpte_dcp_imf_master(
    guard: &mut EditorSession,
    args: &Value,
) -> Result<Value, String> {
    let (mut cfg, width, height, fps_val) = guard
        .project
        .active_scene()
        .map(|s| {
            (
                s.cinema_mastering.clone(),
                s.width,
                s.height,
                s.fps.as_f64() as f32,
            )
        })
        .ok_or_else(|| "アクティブシーンが存在しません".to_string())?;

    cfg.enabled = args.get("enabled").and_then(Value::as_bool).unwrap_or(true);
    if let Some(fmt) = args.get("format").and_then(Value::as_str) {
        cfg.format = parse_mastering_format(fmt);
    }
    if let Some(title) = args.get("content_title").and_then(Value::as_str) {
        cfg.content_title = title.to_string();
    }
    if let Some(issuer) = args.get("issuer").and_then(Value::as_str) {
        cfg.issuer = issuer.to_string();
    }
    if let Some(xyz) = args.get("xyz_d65_12bit_enabled").and_then(Value::as_bool) {
        cfg.xyz_d65_12bit_enabled = xyz;
    }
    if let Some(br) = args.get("target_bitrate_mbps").and_then(Value::as_f64) {
        cfg.target_bitrate_mbps = (br as f32).clamp(20.0, 1000.0);
    }
    if let Some(adm) = args.get("link_atmos_adm_bwf").and_then(Value::as_bool) {
        cfg.link_atmos_adm_bwf = adm;
    }

    exec_mcp(
        guard,
        EditCommand::SetCinemaMastering {
            cinema_mastering: cfg.clone(),
        },
    )?;

    let cpl = generate_smpte_cpl_xml(&cfg);
    let pkl = generate_smpte_pkl_xml(&cfg, &cpl);
    let assetmap = generate_smpte_assetmap_xml(&cfg);
    let compliance = audit_dcp_imf_compliance(&cfg, width, height, fps_val);

    let sample = LinearImage::new(
        16,
        16,
        LinearPremul {
            r: 0.60,
            g: 0.35,
            b: 0.22,
            a: 1.0,
        },
    );
    let xyz12 = encode_linear_image_to_dcp_xyz12(&sample);
    let roundtrip = decode_dcp_xyz12_to_linear_image(&xyz12, 16, 16);

    let wgsl_ok = validate_wgsl(DCP_XYZ_D65_12BIT_V180_WGSL).is_ok();
    let all_wgsl = validate_all_builtin_wgsl_shaders();

    ok_json(json!({
        "ok": true,
        "format": cfg.format,
        "compliance": compliance,
        "cpl_xml": cpl,
        "pkl_xml": pkl,
        "assetmap_xml": assetmap,
        "xyz12_pixel_count": xyz12.len(),
        "xyz12_roundtrip_r": roundtrip.pixels[0].r,
        "dcp_wgsl_valid": wgsl_ok,
        "total_builtin_wgsl_shaders": all_wgsl.len(),
        "all_wgsl_valid": all_wgsl.iter().all(|w| w.valid),
        "version": "23.0.0",
        "roadmap_completed": "112/124"
    }))
}

fn call_seal_and_recover_pq_parity_archive(
    guard: &mut EditorSession,
    args: &Value,
) -> Result<Value, String> {
    let (mut cfg, project_name) = guard
        .project
        .active_scene()
        .map(|s| (s.pq_archive.clone(), guard.project.name.clone()))
        .ok_or_else(|| "アクティブシーンが存在しません".to_string())?;

    cfg.enabled = args.get("enabled").and_then(Value::as_bool).unwrap_or(true);
    if let Some(sc) = args.get("scheme").and_then(Value::as_str) {
        cfg.scheme = parse_pq_scheme(sc);
    }
    if let Some(yrs) = args.get("retention_years").and_then(Value::as_u64) {
        cfg.retention_years = (yrs as u16).clamp(5, 200);
    }
    if let Some(k) = args.get("data_shards").and_then(Value::as_u64) {
        cfg.data_shards = (k as u16).clamp(2, 16);
    }
    if let Some(m) = args.get("parity_shards").and_then(Value::as_u64) {
        cfg.parity_shards = (m as u16).clamp(1, 8);
    }

    let seed = args
        .get("seed")
        .and_then(Value::as_str)
        .unwrap_or("ve-studio-50yr-pq-seed-2026");

    let proj_json = serde_json::to_vec(&guard.project).unwrap_or_default();
    let proj_hash = ve_core::sha256_hex(&proj_json);
    let manifest = build_50_year_repro_manifest_json(
        &project_name,
        &cfg,
        &[("project.json".to_string(), proj_hash)],
    );

    // 1. 耐量子 WOTS+ (SHA-256) 署名＆検証
    let (kp, sig) = pq_wots_keygen_and_sign(seed.as_bytes(), manifest.as_bytes());
    let sig_valid = pq_wots_verify(&kp.public_key_hex, manifest.as_bytes(), &sig);
    let tamper_rejected = !pq_wots_verify(&kp.public_key_hex, b"corrupted-manifest", &sig);

    // 2. GF(2^8) Reed-Solomon 自己修復パリティ（最大 parity_shards 個のデータシャード欠損からの完全復元を実証）
    let k = cfg.data_shards as usize;
    let m = cfg.parity_shards as usize;
    let bundle = encode_gf256_rs_parity_archive(manifest.as_bytes(), k, m);
    let drop_count = m.min(k);
    let surviving: Vec<usize> = (drop_count..(k + m)).take(k).collect();
    let recovered = recover_gf256_rs_parity_archive(&bundle, &surviving)?;
    let rs_self_heal_ok = recovered == manifest.as_bytes();

    cfg.last_public_key_hex = kp.public_key_hex.clone();
    cfg.last_manifest_sha256 = sig.manifest_sha256_hex.clone();
    cfg.last_verified_ok = sig_valid && tamper_rejected && rs_self_heal_ok;

    exec_mcp(
        guard,
        EditCommand::SetPqArchive {
            pq_archive: cfg.clone(),
        },
    )?;

    ok_json(json!({
        "ok": true,
        "keypair": kp,
        "signature_verified": sig_valid,
        "tamper_rejected": tamper_rejected,
        "rs_data_shards": k,
        "rs_parity_shards": m,
        "rs_dropped_data_shards_simulated": drop_count,
        "rs_self_heal_bit_exact": rs_self_heal_ok,
        "retention_years": cfg.retention_years,
        "manifest_bytes": manifest.len(),
        "version": "23.0.0",
        "roadmap_completed": "112/124"
    }))
}

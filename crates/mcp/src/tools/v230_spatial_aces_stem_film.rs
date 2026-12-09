//! v23.0「Immersive Spatial MV-HEVC, ACES 2.0/OCIO v2, 4-Stem Music Mixer & Film Print Lab」（#109〜#112）MCP 第 23 ドメイン
//!
//! 4 ツール（累計 156 MCP ツール / 23 ドメイン・ロードマップ 112/124 完了）:
//! 1. `configure_spatial_video_mv_hevc` (#109)
//! 2. `configure_aces20_ocio_v2_transform` (#110)
//! 3. `remix_4_stem_music_offline` (#111)
//! 4. `configure_film_print_lab_physics` (#112)

use crate::EditorSession;
use serde_json::{Value, json};
use ve_core::{
    Aces20OutputDevice, CommandSource, EditCommand, FilmStockEmulation, StemRemixPreset,
    StereoProjectionLayout, analyze_spatial_video_comfort_zone, compute_film_lab_frame_metrics,
    separate_and_remix_4_stems, verify_ocio_v2_roundtrip,
};
use ve_render::{SPATIAL_STEREO_V230_WGSL, validate_all_builtin_wgsl_shaders, validate_wgsl};

pub const DOMAIN_ID: &str = "v230_spatial_aces_stem_film";
pub const DOMAIN_LABEL: &str =
    "v23.0 Spatial Video MV-HEVC・ACES 2.0/OCIO v2・4-Stem 音楽分離・Film Print Lab (#109〜#112)";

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
            "name": "configure_spatial_video_mv_hevc",
            "description": "v23.0 #109: Apple Vision Pro / Spatial Video (MV-HEVC / Side-by-Side / Over-Under / Anaglyph) ステレオ視差＆コンフォートゾーン自動最適化を設定・解析し、第 21 本目 WGSL シェーダーを検証する。",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "enabled": { "type": "boolean" },
                    "layout": {
                        "type": "string",
                        "enum": ["side_by_side", "over_under", "anaglyph_red_cyan", "mv_hevc_spatial"]
                    },
                    "ipd_mm": { "type": "number", "minimum": 45.0, "maximum": 80.0 },
                    "horizontal_fov_deg": { "type": "number", "minimum": 25.0, "maximum": 130.0 },
                    "convergence_distance_m": { "type": "number", "minimum": 0.4, "maximum": 50.0 },
                    "near_subject_m": { "type": "number", "minimum": 0.25, "maximum": 50.0 },
                    "far_subject_m": { "type": "number", "minimum": 0.5, "maximum": 200.0 },
                    "auto_clamp_comfort_zone": { "type": "boolean" },
                    "disparity_strength_px": { "type": "number", "minimum": 0.0, "maximum": 64.0 }
                }
            }
        }),
        json!({
            "name": "configure_aces20_ocio_v2_transform",
            "description": "v23.0 #110: Pure-Rust OpenColorIO v2 (.ocio) コンフィグ往復生成＆ACES 2.0 Output Transform（JMh 知覚色域圧縮 / DRT）をシーンへ適用・検証する。",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "enabled": { "type": "boolean" },
                    "output_device": {
                        "type": "string",
                        "enum": ["sdr_rec709_100nit", "hdr_pq_1000nit", "hdr_pq_4000nit", "dci_p3_48nit", "rec2020_hlg_1000nit"]
                    },
                    "working_space": { "type": "string" },
                    "exposure_ev": { "type": "number", "minimum": -6.0, "maximum": 6.0 },
                    "jmh_gamut_compress": { "type": "number", "minimum": 0.0, "maximum": 1.0 },
                    "highlight_rolloff": { "type": "number", "minimum": 0.2, "maximum": 1.0 },
                    "active_look": { "type": "string" }
                }
            }
        }),
        json!({
            "name": "remix_4_stem_music_offline",
            "description": "v23.0 #111: Pure-Rust オフライン 4-Stem 音楽分離ミキサー（Vocals / Drums / Bass / Other）をシーンへ設定し、決定論テスト波形の分離・リミックス RMS/Peak レポートを返す。",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "enabled": { "type": "boolean" },
                    "preset": {
                        "type": "string",
                        "enum": ["original_mix", "karaoke_vocal_cut", "drum_and_bass_boost", "ambient_instrumental", "dialogue_duck_bed"]
                    },
                    "vocals_gain": { "type": "number", "minimum": 0.0, "maximum": 2.0 },
                    "drums_gain": { "type": "number", "minimum": 0.0, "maximum": 2.0 },
                    "bass_gain": { "type": "number", "minimum": 0.0, "maximum": 2.0 },
                    "other_gain": { "type": "number", "minimum": 0.0, "maximum": 2.0 },
                    "target_bpm": { "type": "number", "minimum": 40.0, "maximum": 240.0 }
                }
            }
        }),
        json!({
            "name": "configure_film_print_lab_physics",
            "description": "v23.0 #112: プロ映画ラボ（16mm/35mm/65mm 3 層乳剤グレイン・赤層ハレーション・ゲートウィーブ・光学ビネット）をシーンへ適用しフレーム物理メトリクスを返す。",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "enabled": { "type": "boolean" },
                    "stock": {
                        "type": "string",
                        "enum": ["kodak_5219_500t", "kodak_5207_250d", "fuji_eterna_500", "ilford_hp5_mono", "imax_65mm_250d"]
                    },
                    "grain_amount": { "type": "number", "minimum": 0.0, "maximum": 1.0 },
                    "halation_amount": { "type": "number", "minimum": 0.0, "maximum": 1.0 },
                    "gate_weave_px": { "type": "number", "minimum": 0.0, "maximum": 4.0 },
                    "optical_vignette": { "type": "number", "minimum": 0.0, "maximum": 0.6 },
                    "frame_index": { "type": "integer", "minimum": 0 }
                }
            }
        }),
    ]
}

pub fn try_call(
    guard: &mut EditorSession,
    _fps: ve_core::FrameRate,
    name: &str,
    args: &Value,
) -> Option<Result<Value, String>> {
    match name {
        "configure_spatial_video_mv_hevc" => Some(handle_spatial_video_mv_hevc(args, guard)),
        "configure_aces20_ocio_v2_transform" => Some(handle_aces20_ocio_v2(args, guard)),
        "remix_4_stem_music_offline" => Some(handle_remix_4_stem_music(args, guard)),
        "configure_film_print_lab_physics" => Some(handle_film_print_lab(args, guard)),
        _ => None,
    }
}

fn handle_spatial_video_mv_hevc(args: &Value, guard: &mut EditorSession) -> Result<Value, String> {
    let mut cfg = guard
        .project
        .active_scene()
        .map(|s| s.spatial_video_stereo.clone())
        .unwrap_or_default();
    let (w, h) = guard
        .project
        .active_scene()
        .map(|s| (s.width, s.height))
        .unwrap_or((1920, 1080));

    cfg.enabled = args.get("enabled").and_then(Value::as_bool).unwrap_or(true);
    if let Some(layout) = args.get("layout").and_then(Value::as_str) {
        cfg.layout = match layout {
            "over_under" => StereoProjectionLayout::OverUnder,
            "anaglyph_red_cyan" => StereoProjectionLayout::AnaglyphRedCyan,
            "mv_hevc_spatial" => StereoProjectionLayout::MvHevcSpatial,
            _ => StereoProjectionLayout::SideBySide,
        };
    }
    if let Some(v) = args.get("ipd_mm").and_then(Value::as_f64) {
        cfg.ipd_mm = v as f32;
    }
    if let Some(v) = args.get("horizontal_fov_deg").and_then(Value::as_f64) {
        cfg.horizontal_fov_deg = v as f32;
    }
    if let Some(v) = args.get("convergence_distance_m").and_then(Value::as_f64) {
        cfg.convergence_distance_m = v as f32;
    }
    if let Some(v) = args.get("near_subject_m").and_then(Value::as_f64) {
        cfg.near_subject_m = v as f32;
    }
    if let Some(v) = args.get("far_subject_m").and_then(Value::as_f64) {
        cfg.far_subject_m = v as f32;
    }
    if let Some(v) = args.get("auto_clamp_comfort_zone").and_then(Value::as_bool) {
        cfg.auto_clamp_comfort_zone = v;
    }
    if let Some(v) = args.get("disparity_strength_px").and_then(Value::as_f64) {
        cfg.disparity_strength_px = v as f32;
    }
    cfg.sanitize();

    exec_mcp(
        guard,
        EditCommand::SetSpatialVideoStereo {
            spatial_video_stereo: cfg.clone(),
        },
    )?;

    let report = analyze_spatial_video_comfort_zone(&cfg, w, h);
    let wgsl_21st_valid = validate_wgsl(SPATIAL_STEREO_V230_WGSL).is_ok();
    let all_wgsl = validate_all_builtin_wgsl_shaders();

    ok_json(json!({
        "ok": true,
        "roadmap_item": "#109",
        "version": "25.0.0",
        "roadmap_completed": "120/124",
        "wgsl_21st_valid": wgsl_21st_valid,
        "validated_wgsl_count": all_wgsl.iter().filter(|c| c.valid).count(),
        "config": cfg,
        "comfort_report": report
    }))
}

fn handle_aces20_ocio_v2(args: &Value, guard: &mut EditorSession) -> Result<Value, String> {
    let mut cfg = guard
        .project
        .active_scene()
        .map(|s| s.aces20_ocio.clone())
        .unwrap_or_default();

    cfg.enabled = args.get("enabled").and_then(Value::as_bool).unwrap_or(true);
    if let Some(dev) = args.get("output_device").and_then(Value::as_str) {
        cfg.output_device = match dev {
            "hdr_pq_1000nit" => Aces20OutputDevice::HdrPq1000nit,
            "hdr_pq_4000nit" => Aces20OutputDevice::HdrPq4000nit,
            "dci_p3_48nit" => Aces20OutputDevice::DciP3D65_48nit,
            "rec2020_hlg_1000nit" => Aces20OutputDevice::Rec2020Hlg1000nit,
            _ => Aces20OutputDevice::SdrRec709_100nit,
        };
    }
    if let Some(ws) = args.get("working_space").and_then(Value::as_str) {
        cfg.working_space = ws.to_string();
    }
    if let Some(ev) = args.get("exposure_ev").and_then(Value::as_f64) {
        cfg.exposure_ev = ev as f32;
    }
    if let Some(gc) = args.get("jmh_gamut_compress").and_then(Value::as_f64) {
        cfg.jmh_gamut_compress = gc as f32;
    }
    if let Some(hr) = args.get("highlight_rolloff").and_then(Value::as_f64) {
        cfg.highlight_rolloff = hr as f32;
    }
    if let Some(lk) = args.get("active_look").and_then(Value::as_str) {
        cfg.active_look = lk.to_string();
    }
    cfg.sanitize();

    exec_mcp(
        guard,
        EditCommand::SetAces20Ocio {
            aces20_ocio: cfg.clone(),
        },
    )?;

    let report = verify_ocio_v2_roundtrip(&cfg);
    ok_json(json!({
        "ok": true,
        "roadmap_item": "#110",
        "version": "25.0.0",
        "roadmap_completed": "120/124",
        "config": cfg,
        "ocio_report": report
    }))
}

fn handle_remix_4_stem_music(args: &Value, guard: &mut EditorSession) -> Result<Value, String> {
    let mut cfg = guard
        .project
        .active_scene()
        .map(|s| s.music_stem_mixer.clone())
        .unwrap_or_default();

    cfg.enabled = args.get("enabled").and_then(Value::as_bool).unwrap_or(true);
    if let Some(p) = args.get("preset").and_then(Value::as_str) {
        cfg.preset = match p {
            "karaoke_vocal_cut" => StemRemixPreset::KaraokeVocalCut,
            "drum_and_bass_boost" => StemRemixPreset::DrumAndBassBoost,
            "ambient_instrumental" => StemRemixPreset::AmbientInstrumental,
            "dialogue_duck_bed" => StemRemixPreset::DialogueDuckBed,
            _ => StemRemixPreset::OriginalMix,
        };
        let (v, d, b, o) = cfg.preset.stem_gains();
        cfg.vocals_gain = v;
        cfg.drums_gain = d;
        cfg.bass_gain = b;
        cfg.other_gain = o;
    }
    if let Some(v) = args.get("vocals_gain").and_then(Value::as_f64) {
        cfg.vocals_gain = v as f32;
    }
    if let Some(v) = args.get("drums_gain").and_then(Value::as_f64) {
        cfg.drums_gain = v as f32;
    }
    if let Some(v) = args.get("bass_gain").and_then(Value::as_f64) {
        cfg.bass_gain = v as f32;
    }
    if let Some(v) = args.get("other_gain").and_then(Value::as_f64) {
        cfg.other_gain = v as f32;
    }
    if let Some(v) = args.get("target_bpm").and_then(Value::as_f64) {
        cfg.target_bpm = v as f32;
    }
    cfg.sanitize();

    exec_mcp(
        guard,
        EditCommand::SetMusicStemMixer {
            music_stem_mixer: cfg.clone(),
        },
    )?;

    // 決定論プローブ波形（Bass 90Hz + Vocal 740Hz + Side Synth 4.4kHz + Drum Impulse）で 4-Stem 分離検証
    let sr = 48_000u32;
    let frames = 2_400usize;
    let mut probe = Vec::with_capacity(frames * 2);
    for i in 0..frames {
        let t = (i as f32) / (sr as f32);
        let bass = 0.30 * (std::f32::consts::TAU * 90.0 * t).sin();
        let vocal = 0.32 * (std::f32::consts::TAU * 740.0 * t).sin();
        let side = 0.18 * (std::f32::consts::TAU * 4400.0 * t).sin();
        let drum = if i % 600 < 10 { 0.42 } else { 0.0 };
        probe.push(bass + vocal + side + drum);
        probe.push(bass + vocal - side + drum);
    }
    let remix = separate_and_remix_4_stems(&probe, sr, &cfg);

    ok_json(json!({
        "ok": true,
        "roadmap_item": "#111",
        "version": "25.0.0",
        "roadmap_completed": "120/124",
        "config": cfg,
        "stem_report": remix.report
    }))
}

fn handle_film_print_lab(args: &Value, guard: &mut EditorSession) -> Result<Value, String> {
    let mut cfg = guard
        .project
        .active_scene()
        .map(|s| s.film_print_lab.clone())
        .unwrap_or_default();

    cfg.enabled = args.get("enabled").and_then(Value::as_bool).unwrap_or(true);
    if let Some(st) = args.get("stock").and_then(Value::as_str) {
        cfg.stock = match st {
            "kodak_5207_250d" => FilmStockEmulation::Kodak5207_250D,
            "fuji_eterna_500" => FilmStockEmulation::FujiEterna500,
            "ilford_hp5_mono" => FilmStockEmulation::IlfordHp5Mono,
            "imax_65mm_250d" => FilmStockEmulation::Imax65mm250D,
            _ => FilmStockEmulation::Kodak5219_500T,
        };
    }
    if let Some(v) = args.get("grain_amount").and_then(Value::as_f64) {
        cfg.grain_amount = v as f32;
    }
    if let Some(v) = args.get("halation_amount").and_then(Value::as_f64) {
        cfg.halation_amount = v as f32;
    }
    if let Some(v) = args.get("gate_weave_px").and_then(Value::as_f64) {
        cfg.gate_weave_px = v as f32;
    }
    if let Some(v) = args.get("optical_vignette").and_then(Value::as_f64) {
        cfg.optical_vignette = v as f32;
    }
    cfg.sanitize();
    let frame_idx = args
        .get("frame_index")
        .and_then(Value::as_u64)
        .unwrap_or(24);

    exec_mcp(
        guard,
        EditCommand::SetFilmPrintLab {
            film_print_lab: cfg.clone(),
        },
    )?;

    let report = compute_film_lab_frame_metrics(&cfg, frame_idx);
    ok_json(json!({
        "ok": true,
        "roadmap_item": "#112",
        "version": "25.0.0",
        "roadmap_completed": "120/124",
        "config": cfg,
        "film_metrics": report
    }))
}

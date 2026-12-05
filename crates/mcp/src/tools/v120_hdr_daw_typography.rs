//! v12.0 #65〜#68 Cinema Color Science, HDR Mastering, Pro DAW & Typography 2.0 MCP ツール群
//! （4 ツール / 12 ドメイン・全 108 MCP ツール体系化）:
//! - #65 `master_hdr_and_analyze_cll`
//! - #66 `grade_power_window_and_color_warper`
//! - #67 `pro_daw_stretch_eq_and_stems`
//! - #68 `create_vertical_ruby_text_and_repeater`

use super::*;
use crate::session::EditorSession;
use ve_audio::{
    apply_parametric_eq_8, apply_sidechain_compressor, compute_fft_spectrum_db,
    export_project_stems_and_aaf, process_phase_vocoder_pcm,
};
use ve_core::{
    ColorWarperGrid, ColorWarperPreset, EqFilterType, FilmPrintStock, HdrMasteringConfig,
    HdrStandard, PowerWindowGrade, PowerWindowShape, ProColoristConfig, ProDawConfig,
    RepeaterPattern, ShapeRepeaterConfig, VerticalTypographyConfig, apply_film_print_stock_rgb,
    build_aaf_stem_manifest, build_beveled_3d_text_mesh, build_ffmpeg_hdr_mastering_args,
    compute_eq_frequency_response_db, evaluate_shape_repeater_instances,
    export_dolby_vision_compatible_xml, layout_vertical_ruby_columns,
};
use ve_render::{apply_hdr_mastering_pass, compute_hdr_nit_waveform};

pub(crate) const DOMAIN_ID: &str = "v120_hdr_daw_typography";
pub(crate) const DOMAIN_LABEL: &str = "v12.0 HDRマスタリング・PowerWindow/カラーワーパー・プロDAW/STEM・縦書きルビ/リピーター (#65〜#68)";

pub(crate) fn definitions() -> Vec<Value> {
    vec![
        json!({
            "name": "master_hdr_and_analyze_cll",
            "description": "v12.0 #65: ST 2084 PQ (1000/4000nit) / ARIB STD-B67 HLG マスタリング・SDR トリムプレビュー・実フレーム MaxCLL/MaxFALL＆Nit Waveform 解析・Dolby Vision CMv4.0 互換 XML 出力・FFmpeg HDR10 メタデータ引数を生成する",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "action": { "type": "string", "enum": ["status", "configure", "analyze_frame", "export_dolby_xml", "ffmpeg_args"] },
                    "enabled": { "type": "boolean" },
                    "standard": { "type": "string", "enum": ["off", "hdr10_pq_1000", "hdr10_pq_4000", "hlg_arib_b67"] },
                    "reference_white_nits": { "type": "number" },
                    "mastering_peak_nits": { "type": "number" },
                    "rolloff_knee_nits": { "type": "number" },
                    "sdr_trim_preview": { "type": "boolean" },
                    "sdr_trim_gain": { "type": "number" },
                    "sdr_trim_saturation": { "type": "number" },
                    "time_sec": { "type": "number" },
                    "target_width": { "type": "integer" },
                    "target_height": { "type": "integer" },
                    "output_xml_path": { "type": "string" }
                }
            }
        }),
        json!({
            "name": "grade_power_window_and_color_warper",
            "description": "v12.0 #66: トラッキング連動パワーウィンドウ（楕円/多角形/線形グラデーション＋内外独立グレーディング）・6×6 2D 色度カラーワーパー・Kodak 2383 / Fuji 3513 銀塩フィルムプリント物理エミュレーションを設定する",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "action": { "type": "string", "enum": ["status", "configure", "add_power_window", "apply_warper_preset", "set_film_print"] },
                    "enabled": { "type": "boolean" },
                    "window_name": { "type": "string" },
                    "shape": { "type": "string", "enum": ["ellipse", "polygon", "linear_gradient"] },
                    "center_x": { "type": "number" },
                    "center_y": { "type": "number" },
                    "radius_x": { "type": "number" },
                    "radius_y": { "type": "number" },
                    "rotation_deg": { "type": "number" },
                    "softness": { "type": "number" },
                    "invert": { "type": "boolean" },
                    "track_source_item_id": { "type": "string" },
                    "inside_exposure": { "type": "number" },
                    "outside_exposure": { "type": "number" },
                    "inside_saturation": { "type": "number" },
                    "outside_saturation": { "type": "number" },
                    "inside_temp": { "type": "number" },
                    "warper_preset": { "type": "string", "enum": ["neutral", "teal_orange_cinema", "emerald_sky", "golden_autumn"] },
                    "warper_hue_idx": { "type": "integer" },
                    "warper_sat_idx": { "type": "integer" },
                    "warper_hue_shift_deg": { "type": "number" },
                    "warper_sat_scale": { "type": "number" },
                    "film_stock": { "type": "string", "enum": ["off", "kodak_2383_d65", "kodak_2383_d55", "fuji_3513_d65"] },
                    "film_strength": { "type": "number" },
                    "film_density_contrast": { "type": "number" },
                    "film_warmth": { "type": "number" }
                }
            }
        }),
        json!({
            "name": "pro_daw_stretch_eq_and_stems",
            "description": "v12.0 #67: 8-Band RBJ パラメトリック EQ（リアルタイム FFT スペクトラム＆周波数特性カーブ）・STFT 位相ボコーダー タイムストレッチ＆フォルマント保護ピッチシフト・サイドチェインコンプレッサー・Pro Tools / Audition 互換マルチトラック STEM WAV＋AAF マニフェスト書き出しを実行する",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "action": { "type": "string", "enum": ["status", "configure", "eq_response", "process_demo_vocoder", "export_stems_aaf"] },
                    "eq_enabled": { "type": "boolean" },
                    "eq_band_index": { "type": "integer" },
                    "eq_filter_type": { "type": "string", "enum": ["low_cut", "low_shelf", "bell", "high_shelf", "high_cut"] },
                    "eq_freq_hz": { "type": "number" },
                    "eq_gain_db": { "type": "number" },
                    "eq_q": { "type": "number" },
                    "vocoder_enabled": { "type": "boolean" },
                    "time_stretch_ratio": { "type": "number" },
                    "pitch_shift_semitones": { "type": "number" },
                    "preserve_formants": { "type": "boolean" },
                    "fft_size": { "type": "integer" },
                    "sidechain_enabled": { "type": "boolean" },
                    "sidechain_threshold_db": { "type": "number" },
                    "sidechain_ratio": { "type": "number" },
                    "output_dir": { "type": "string" }
                }
            }
        }),
        json!({
            "name": "create_vertical_ruby_text_and_repeater",
            "description": "v12.0 #68: 日本語縦書き完全組版（右→左列・縦中横・90° 約物回転・JIS 禁則・<rb>/<rt> ルビ）・VectorShape 幾何学リピーター（Linear/Radial/Grid/Spiral＋遅延アニメ）・3D 面取りベベル押し出しテキストを生成・設定する",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "action": { "type": "string", "enum": ["add_vertical_text", "configure_vertical_text", "add_repeater_shape", "configure_repeater", "add_beveled_3d_text"] },
                    "item_id": { "type": "string" },
                    "layer_index": { "type": "integer" },
                    "start_sec": { "type": "number" },
                    "duration_sec": { "type": "number" },
                    "content": { "type": "string" },
                    "font_size": { "type": "number" },
                    "tatechuyoko_enabled": { "type": "boolean" },
                    "kinsoku_enabled": { "type": "boolean" },
                    "rotate_punctuation": { "type": "boolean" },
                    "max_chars_per_column": { "type": "integer" },
                    "ruby_scale": { "type": "number" },
                    "pattern": { "type": "string", "enum": ["linear", "radial", "grid", "spiral"] },
                    "copies": { "type": "integer" },
                    "radius_px": { "type": "number" },
                    "offset_x": { "type": "number" },
                    "offset_y": { "type": "number" },
                    "rotation_step_deg": { "type": "number" },
                    "scale_decay": { "type": "number" },
                    "opacity_decay": { "type": "number" },
                    "delay_sec_per_copy": { "type": "number" },
                    "extrude_depth": { "type": "number" },
                    "bevel_size": { "type": "number" },
                    "bevel_segments": { "type": "integer" }
                }
            }
        }),
    ]
}

pub(crate) fn try_call(
    guard: &mut EditorSession,
    fps: FrameRate,
    name: &str,
    args: &Value,
) -> Option<Result<Value, String>> {
    match name {
        "master_hdr_and_analyze_cll" => Some(call_hdr_mastering(guard, args)),
        "grade_power_window_and_color_warper" => Some(call_pro_colorist(guard, args)),
        "pro_daw_stretch_eq_and_stems" => Some(call_pro_daw(guard, args)),
        "create_vertical_ruby_text_and_repeater" => Some(call_typography_v2(guard, fps, args)),
        _ => None,
    }
}

fn parse_hdr_standard(raw: &str) -> HdrStandard {
    match raw {
        "off" => HdrStandard::Off,
        "hdr10_pq_4000" => HdrStandard::Hdr10Pq4000,
        "hlg_arib_b67" => HdrStandard::HlgAribB67,
        _ => HdrStandard::Hdr10Pq1000,
    }
}

fn call_hdr_mastering(guard: &mut EditorSession, args: &Value) -> Result<Value, String> {
    let action = args
        .get("action")
        .and_then(Value::as_str)
        .unwrap_or("analyze_frame");
    let mut cfg: HdrMasteringConfig = guard
        .project
        .active_scene()
        .ok_or("no active scene")?
        .hdr_mastering
        .clone();

    if action == "configure" {
        if let Some(v) = args.get("enabled").and_then(Value::as_bool) {
            cfg.enabled = v;
        } else {
            cfg.enabled = true;
        }
        if let Some(std_str) = args.get("standard").and_then(Value::as_str) {
            cfg.standard = parse_hdr_standard(std_str);
            cfg.mastering_peak_nits = cfg.standard.default_peak_nits();
        } else if cfg.standard == HdrStandard::Off {
            cfg.standard = HdrStandard::Hdr10Pq1000;
        }
        cfg.reference_white_nits = finite_clamped(
            args.get("reference_white_nits"),
            f64::from(cfg.reference_white_nits),
            80.0,
            400.0,
        ) as f32;
        cfg.mastering_peak_nits = finite_clamped(
            args.get("mastering_peak_nits"),
            f64::from(cfg.mastering_peak_nits),
            100.0,
            10_000.0,
        ) as f32;
        cfg.rolloff_knee_nits = finite_clamped(
            args.get("rolloff_knee_nits"),
            f64::from(cfg.rolloff_knee_nits),
            100.0,
            4000.0,
        ) as f32;
        if let Some(v) = args.get("sdr_trim_preview").and_then(Value::as_bool) {
            cfg.sdr_trim_preview = v;
        }
        cfg.sdr_trim_gain = finite_clamped(
            args.get("sdr_trim_gain"),
            f64::from(cfg.sdr_trim_gain),
            0.25,
            2.5,
        ) as f32;
        cfg.sdr_trim_saturation = finite_clamped(
            args.get("sdr_trim_saturation"),
            f64::from(cfg.sdr_trim_saturation),
            0.0,
            2.0,
        ) as f32;

        guard
            .bus
            .execute(
                &mut guard.project,
                EditCommand::SetHdrMastering {
                    hdr_mastering: cfg.clone(),
                },
                CommandSource::Mcp,
                None,
            )
            .map_err(|e| e.to_string())?;
    }

    let scene_id = guard.project.active_scene_id;
    let scene = guard.project.active_scene().ok_or("no active scene")?;
    let active_cfg = scene.hdr_mastering.clone();
    let time_sec = finite_clamped(args.get("time_sec"), 0.0, 0.0, 36_000.0);
    let tw = args
        .get("target_width")
        .and_then(Value::as_u64)
        .map(|v| (v as u32).clamp(64, 1920))
        .unwrap_or(320);
    let th = args
        .get("target_height")
        .and_then(Value::as_u64)
        .map(|v| (v as u32).clamp(36, 1080))
        .unwrap_or(180);

    // 実レンダリングフレーム（HDR 変換前）を生成し、MaxCLL/MaxFALL & Nit Waveform を実測する
    let mut temp_proj = guard.project.clone();
    if let Some(sc) = temp_proj.active_scene_mut() {
        sc.hdr_mastering.enabled = false;
    }
    let mut rg = RenderGraph::new();
    let mut frame = rg
        .render_project_scene_scaled(
            &temp_proj,
            scene_id,
            RationalTime::from_seconds(time_sec),
            tw,
            th,
            false,
        )
        .ok_or("failed to render frame for HDR analysis")?;

    let eval_cfg = if active_cfg.enabled {
        active_cfg.clone()
    } else {
        HdrMasteringConfig {
            enabled: true,
            standard: HdrStandard::Hdr10Pq1000,
            ..active_cfg.clone()
        }
    };
    let nit_wf = compute_hdr_nit_waveform(&frame, eval_cfg.reference_white_nits);
    let lum_report = apply_hdr_mastering_pass(&mut frame, &eval_cfg);
    let ffmpeg_args = build_ffmpeg_hdr_mastering_args(&eval_cfg, &lum_report);

    let mut dolby_xml_preview: Option<String> = None;
    let mut xml_written_path: Option<String> = None;
    if action == "export_dolby_xml" {
        let active_scene = guard.project.active_scene().ok_or("no active scene")?;
        let xml = export_dolby_vision_compatible_xml(
            &guard.project.name,
            active_scene,
            &eval_cfg,
            &lum_report,
        );
        if let Some(p) = args
            .get("output_xml_path")
            .and_then(Value::as_str)
            .filter(|s| !s.trim().is_empty())
        {
            let out_path = PathBuf::from(p);
            if let Some(parent) = out_path.parent()
                && !parent.as_os_str().is_empty()
            {
                let _ = std::fs::create_dir_all(parent);
            }
            std::fs::write(&out_path, &xml).map_err(|e| format!("write dolby xml failed: {e}"))?;
            xml_written_path = Some(out_path.display().to_string());
        }
        dolby_xml_preview = Some(xml);
    }

    let text = serde_json::to_string_pretty(&json!({
        "action": action,
        "hdr_mastering": active_cfg,
        "luminance_report": lum_report,
        "nit_waveform_summary": {
            "cols": nit_wf.cols,
            "bins": nit_wf.bins,
            "max_cll_nits": nit_wf.report.max_cll_nits,
            "max_fall_nits": nit_wf.report.max_fall_nits,
            "peak_cell_count": nit_wf.grid.iter().copied().max().unwrap_or(0)
        },
        "ffmpeg_hdr_args": ffmpeg_args,
        "dolby_vision_xml_path": xml_written_path,
        "dolby_vision_xml": dolby_xml_preview
    }))
    .unwrap_or_default();
    Ok(json!({ "content": [{ "type": "text", "text": text }] }))
}

fn call_pro_colorist(guard: &mut EditorSession, args: &Value) -> Result<Value, String> {
    let action = args
        .get("action")
        .and_then(Value::as_str)
        .unwrap_or("status");
    let mut cfg: ProColoristConfig = guard
        .project
        .active_scene()
        .ok_or("no active scene")?
        .pro_colorist
        .clone();

    let mut mutated = false;
    match action {
        "add_power_window" => {
            cfg.enabled = true;
            let mut pw = PowerWindowGrade::default();
            if let Some(name) = args.get("window_name").and_then(Value::as_str) {
                pw.name = name.to_string();
            }
            if let Some(sh) = args.get("shape").and_then(Value::as_str) {
                pw.shape = match sh {
                    "polygon" => PowerWindowShape::Polygon,
                    "linear_gradient" => PowerWindowShape::LinearGradient,
                    _ => PowerWindowShape::Ellipse,
                };
            }
            pw.center[0] = finite_clamped(args.get("center_x"), 0.5, 0.0, 1.0) as f32;
            pw.center[1] = finite_clamped(args.get("center_y"), 0.5, 0.0, 1.0) as f32;
            pw.radius[0] = finite_clamped(args.get("radius_x"), 0.24, 0.02, 1.0) as f32;
            pw.radius[1] = finite_clamped(args.get("radius_y"), 0.28, 0.02, 1.0) as f32;
            pw.rotation_deg = finite_clamped(args.get("rotation_deg"), 0.0, -180.0, 180.0) as f32;
            pw.softness = finite_clamped(args.get("softness"), 0.12, 0.01, 0.5) as f32;
            if let Some(inv) = args.get("invert").and_then(Value::as_bool) {
                pw.invert = inv;
            }
            if let Some(tid) = args
                .get("track_source_item_id")
                .and_then(Value::as_str)
                .and_then(|s| Uuid::parse_str(s).ok())
            {
                pw.track_source_item_id = Some(tid);
            }
            pw.inside_exposure =
                finite_clamped(args.get("inside_exposure"), 0.35, -2.5, 2.5) as f32;
            pw.outside_exposure =
                finite_clamped(args.get("outside_exposure"), -0.35, -2.5, 2.5) as f32;
            pw.inside_saturation =
                finite_clamped(args.get("inside_saturation"), 1.08, 0.0, 2.5) as f32;
            pw.outside_saturation =
                finite_clamped(args.get("outside_saturation"), 0.90, 0.0, 2.5) as f32;
            pw.inside_temp = finite_clamped(args.get("inside_temp"), 0.05, -1.0, 1.0) as f32;
            cfg.power_windows.push(pw);
            mutated = true;
        }
        "apply_warper_preset" => {
            cfg.enabled = true;
            let preset = match args
                .get("warper_preset")
                .and_then(Value::as_str)
                .unwrap_or("teal_orange_cinema")
            {
                "neutral" => ColorWarperPreset::Neutral,
                "emerald_sky" => ColorWarperPreset::EmeraldSky,
                "golden_autumn" => ColorWarperPreset::GoldenAutumn,
                _ => ColorWarperPreset::TealOrangeCinema,
            };
            cfg.color_warper = ColorWarperGrid::from_preset(preset);
            if let (Some(hi), Some(si)) = (
                args.get("warper_hue_idx").and_then(Value::as_u64),
                args.get("warper_sat_idx").and_then(Value::as_u64),
            ) {
                let h = (hi as usize).min(5);
                let s = (si as usize).min(5);
                cfg.color_warper.enabled = true;
                cfg.color_warper.hue_offsets_deg[h][s] = finite_clamped(
                    args.get("warper_hue_shift_deg"),
                    f64::from(cfg.color_warper.hue_offsets_deg[h][s]),
                    -60.0,
                    60.0,
                ) as f32;
                cfg.color_warper.sat_scales[h][s] = finite_clamped(
                    args.get("warper_sat_scale"),
                    f64::from(cfg.color_warper.sat_scales[h][s]),
                    0.0,
                    2.0,
                ) as f32;
            }
            mutated = true;
        }
        "set_film_print" | "configure" => {
            cfg.enabled = args.get("enabled").and_then(Value::as_bool).unwrap_or(true);
            if let Some(stock_str) = args.get("film_stock").and_then(Value::as_str) {
                cfg.film_print.stock = match stock_str {
                    "off" => FilmPrintStock::Off,
                    "kodak_2383_d55" | "kodak2383_d55" => FilmPrintStock::Kodak2383D55,
                    "fuji_3513_d65" | "fuji3513_d65" => FilmPrintStock::Fuji3513D65,
                    _ => FilmPrintStock::Kodak2383D65,
                };
            } else if action == "set_film_print" && cfg.film_print.stock == FilmPrintStock::Off {
                cfg.film_print.stock = FilmPrintStock::Kodak2383D65;
            }
            cfg.film_print.strength = finite_clamped(
                args.get("film_strength"),
                f64::from(cfg.film_print.strength),
                0.0,
                1.0,
            ) as f32;
            cfg.film_print.density_contrast = finite_clamped(
                args.get("film_density_contrast"),
                f64::from(cfg.film_print.density_contrast),
                0.5,
                2.0,
            ) as f32;
            cfg.film_print.warmth = finite_clamped(
                args.get("film_warmth"),
                f64::from(cfg.film_print.warmth),
                -0.5,
                0.5,
            ) as f32;
            if let Some(wp) = args.get("warper_preset").and_then(Value::as_str) {
                let preset = match wp {
                    "neutral" => ColorWarperPreset::Neutral,
                    "emerald_sky" => ColorWarperPreset::EmeraldSky,
                    "golden_autumn" => ColorWarperPreset::GoldenAutumn,
                    _ => ColorWarperPreset::TealOrangeCinema,
                };
                cfg.color_warper = ColorWarperGrid::from_preset(preset);
            }
            mutated = true;
        }
        _ => {}
    }

    if mutated {
        guard
            .bus
            .execute(
                &mut guard.project,
                EditCommand::SetProColorist {
                    pro_colorist: cfg.clone(),
                },
                CommandSource::Mcp,
                None,
            )
            .map_err(|e| e.to_string())?;
    }

    let sample_skin_in = [0.76_f32, 0.56, 0.44];
    let sample_skin_out = apply_film_print_stock_rgb(sample_skin_in, &cfg.film_print);
    let (blue_dh, blue_sm) = cfg.color_warper.sample_warp(210.0, 0.65);

    let text = serde_json::to_string_pretty(&json!({
        "action": action,
        "pro_colorist": cfg,
        "power_window_count": cfg.power_windows.len(),
        "preview_probes": {
            "film_print_skin_in": sample_skin_in,
            "film_print_skin_out": sample_skin_out,
            "warper_blue_210deg_hue_delta": blue_dh,
            "warper_blue_210deg_sat_scale": blue_sm
        }
    }))
    .unwrap_or_default();
    Ok(json!({ "content": [{ "type": "text", "text": text }] }))
}

fn call_pro_daw(guard: &mut EditorSession, args: &Value) -> Result<Value, String> {
    let action = args
        .get("action")
        .and_then(Value::as_str)
        .unwrap_or("eq_response");
    let mut cfg: ProDawConfig = guard
        .project
        .active_scene()
        .ok_or("no active scene")?
        .pro_daw
        .clone();

    if action == "configure" {
        if let Some(v) = args.get("eq_enabled").and_then(Value::as_bool) {
            cfg.eq8.enabled = v;
        }
        if let Some(bi) = args.get("eq_band_index").and_then(Value::as_u64) {
            let idx = (bi as usize).min(7);
            cfg.eq8.enabled = true;
            cfg.eq8.bands[idx].enabled = true;
            if let Some(ft) = args.get("eq_filter_type").and_then(Value::as_str) {
                cfg.eq8.bands[idx].filter_type = match ft {
                    "low_cut" => EqFilterType::LowCut,
                    "low_shelf" => EqFilterType::LowShelf,
                    "high_shelf" => EqFilterType::HighShelf,
                    "high_cut" => EqFilterType::HighCut,
                    _ => EqFilterType::Bell,
                };
            }
            cfg.eq8.bands[idx].freq_hz = finite_clamped(
                args.get("eq_freq_hz"),
                f64::from(cfg.eq8.bands[idx].freq_hz),
                20.0,
                20_000.0,
            ) as f32;
            cfg.eq8.bands[idx].gain_db = finite_clamped(
                args.get("eq_gain_db"),
                f64::from(cfg.eq8.bands[idx].gain_db),
                -24.0,
                24.0,
            ) as f32;
            cfg.eq8.bands[idx].q = finite_clamped(
                args.get("eq_q"),
                f64::from(cfg.eq8.bands[idx].q),
                0.15,
                18.0,
            ) as f32;
        }
        if let Some(v) = args.get("vocoder_enabled").and_then(Value::as_bool) {
            cfg.phase_vocoder.enabled = v;
        }
        cfg.phase_vocoder.time_stretch_ratio = finite_clamped(
            args.get("time_stretch_ratio"),
            f64::from(cfg.phase_vocoder.time_stretch_ratio),
            0.5,
            2.0,
        ) as f32;
        cfg.phase_vocoder.pitch_shift_semitones = finite_clamped(
            args.get("pitch_shift_semitones"),
            f64::from(cfg.phase_vocoder.pitch_shift_semitones),
            -12.0,
            12.0,
        ) as f32;
        if let Some(v) = args.get("preserve_formants").and_then(Value::as_bool) {
            cfg.phase_vocoder.preserve_formants = v;
        }
        if let Some(fs) = args.get("fft_size").and_then(Value::as_u64) {
            cfg.phase_vocoder.fft_size = match fs {
                0..=768 => 512,
                769..=1536 => 1024,
                _ => 2048,
            };
        }
        if let Some(v) = args.get("sidechain_enabled").and_then(Value::as_bool) {
            cfg.sidechain_comp.enabled = v;
        }
        cfg.sidechain_comp.threshold_db = finite_clamped(
            args.get("sidechain_threshold_db"),
            f64::from(cfg.sidechain_comp.threshold_db),
            -60.0,
            0.0,
        ) as f32;
        cfg.sidechain_comp.ratio = finite_clamped(
            args.get("sidechain_ratio"),
            f64::from(cfg.sidechain_comp.ratio),
            1.0,
            20.0,
        ) as f32;

        guard
            .bus
            .execute(
                &mut guard.project,
                EditCommand::SetProDaw {
                    pro_daw: cfg.clone(),
                },
                CommandSource::Mcp,
                None,
            )
            .map_err(|e| e.to_string())?;
    }

    let sr = guard.project.settings.audio_sample_rate.max(8000);
    let min_log = 20.0_f32.ln();
    let max_log = 20_000.0_f32.ln();
    let freqs: Vec<f32> = (0..48)
        .map(|i| (min_log + (max_log - min_log) * (i as f32 / 47.0)).exp())
        .collect();
    let curve_db = compute_eq_frequency_response_db(&cfg.eq8, sr as f32, &freqs);

    let vocoder_preview = if action == "process_demo_vocoder" {
        // 0.25秒の 440Hz ステレオテストトーンに 8-Band EQ + Phase Vocoder + Sidechain Comp を適用検証
        let n = (sr as usize / 4).max(1024);
        let mut stereo = Vec::with_capacity(n * 2);
        let mut key = Vec::with_capacity(n * 2);
        for i in 0..n {
            let t = i as f32 / sr as f32;
            let s = (std::f32::consts::TAU * 440.0 * t).sin() * 0.45;
            stereo.push(s);
            stereo.push(s);
            let k = if i < n / 2 { 0.85 } else { 0.0 };
            key.push(k);
            key.push(k);
        }
        apply_parametric_eq_8(&mut stereo, 2, sr, &cfg.eq8);
        let max_gr_db = apply_sidechain_compressor(&mut stereo, &key, 2, sr, &cfg.sidechain_comp);
        let out_pcm = process_phase_vocoder_pcm(
            &stereo,
            2,
            cfg.phase_vocoder.time_stretch_ratio,
            cfg.phase_vocoder.pitch_shift_semitones,
            cfg.phase_vocoder.preserve_formants,
            cfg.phase_vocoder.fft_size,
        );
        let spec_db = compute_fft_spectrum_db(&out_pcm, 2, sr, 1024, 32);
        Some(json!({
            "input_frames": n,
            "output_frames": out_pcm.len() / 2,
            "max_sidechain_gain_reduction_db": max_gr_db,
            "fft_spectrum_bins": spec_db.len(),
            "fft_peak_db": spec_db.iter().map(|&(_, db)| db).fold(f32::NEG_INFINITY, f32::max)
        }))
    } else {
        None
    };

    let stem_export_val = if action == "export_stems_aaf" {
        let out_dir = args
            .get("output_dir")
            .and_then(Value::as_str)
            .filter(|s| !s.trim().is_empty())
            .map(PathBuf::from)
            .or_else(|| {
                guard
                    .folder
                    .as_ref()
                    .map(|f| f.exports_dir().join("stems_aaf_v120"))
            })
            .unwrap_or_else(|| std::env::temp_dir().join("ve_stems_aaf_v120"));
        let ag = AudioGraph::new(sr);
        let res = export_project_stems_and_aaf(
            &guard.project,
            guard.project.active_scene_id,
            &out_dir,
            &ag,
        )?;
        let manifest = build_aaf_stem_manifest(&guard.project, guard.project.active_scene_id)?;
        Some(json!({
            "output_dir": res.output_dir.display().to_string(),
            "stem_count": res.stem_wav_paths.len(),
            "stem_wav_paths": res.stem_wav_paths.iter().map(|p| p.display().to_string()).collect::<Vec<_>>(),
            "aaf_json_path": res.aaf_json_path.display().to_string(),
            "aaf_xml_path": res.aaf_xml_path.display().to_string(),
            "manifest_track_count": manifest.tracks.len(),
            "sample_rate": res.sample_rate,
            "duration_sec": res.duration_sec
        }))
    } else {
        None
    };

    let text = serde_json::to_string_pretty(&json!({
        "action": action,
        "pro_daw": cfg,
        "eq_response_points": curve_db.len(),
        "eq_response_sample_hz_db": freqs.iter().zip(curve_db.iter()).step_by(8).map(|(f, db)| json!({ "freq_hz": f, "gain_db": db })).collect::<Vec<_>>(),
        "vocoder_preview": vocoder_preview,
        "stem_aaf_export": stem_export_val
    }))
    .unwrap_or_default();
    Ok(json!({ "content": [{ "type": "text", "text": text }] }))
}

fn call_typography_v2(
    guard: &mut EditorSession,
    _fps: FrameRate,
    args: &Value,
) -> Result<Value, String> {
    let action = args
        .get("action")
        .and_then(Value::as_str)
        .unwrap_or("add_vertical_text");
    let layer_count = guard
        .project
        .active_scene()
        .map(|s| s.layers.len())
        .unwrap_or(1);
    let layer_idx = (args.get("layer_index").and_then(Value::as_u64).unwrap_or(0) as usize)
        .min(layer_count.saturating_sub(1));
    let start =
        RationalTime::from_seconds(finite_clamped(args.get("start_sec"), 0.0, 0.0, 36_000.0));
    let dur =
        RationalTime::from_seconds(finite_clamped(args.get("duration_sec"), 4.0, 0.2, 3600.0));

    match action {
        "add_vertical_text" => {
            let content = args
                .get("content")
                .and_then(Value::as_str)
                .unwrap_or("<rb>映画<rt>えいが</rt></rb>制作24時間、完！")
                .to_string();
            let font_size = finite_clamped(args.get("font_size"), 48.0, 12.0, 240.0) as f32;
            let vcfg = VerticalTypographyConfig {
                enabled: true,
                tatechuyoko_enabled: args
                    .get("tatechuyoko_enabled")
                    .and_then(Value::as_bool)
                    .unwrap_or(true),
                kinsoku_enabled: args
                    .get("kinsoku_enabled")
                    .and_then(Value::as_bool)
                    .unwrap_or(true),
                rotate_punctuation: args
                    .get("rotate_punctuation")
                    .and_then(Value::as_bool)
                    .unwrap_or(true),
                max_chars_per_column: args
                    .get("max_chars_per_column")
                    .and_then(Value::as_u64)
                    .map(|v| (v as usize).clamp(3, 64))
                    .unwrap_or(12),
                ruby_scale: finite_clamped(args.get("ruby_scale"), 0.45, 0.30, 0.65) as f32,
                ..VerticalTypographyConfig::default()
            };
            let (placements, total_w, total_h) =
                layout_vertical_ruby_columns(&content, font_size, &vcfg);
            let ruby_count = placements.iter().filter(|g| g.is_ruby).count();
            let rotated_count = placements.iter().filter(|g| g.rotate_90_cw).count();

            let (sw, sh) = guard
                .project
                .active_scene()
                .map(|s| (s.width as f32, s.height as f32))
                .unwrap_or((1920.0, 1080.0));
            let mut item = TimelineItem::new(
                "VerticalRubyText",
                start,
                dur,
                ItemKind::Text {
                    content,
                    font_family: "sans-serif".into(),
                    font_size,
                    color: RgbaColor::WHITE,
                    animator: TextAnimator::default(),
                },
            );
            item.transform.x = sw * 0.72;
            item.transform.y = sh * 0.5;
            item.vertical_typography = vcfg.clone();
            let id = item.id;

            guard
                .bus
                .execute(
                    &mut guard.project,
                    EditCommand::AddObject {
                        layer_index: layer_idx,
                        item,
                    },
                    CommandSource::Mcp,
                    None,
                )
                .map_err(|e| e.to_string())?;

            let text = serde_json::to_string_pretty(&json!({
                "action": action,
                "item_id": id,
                "vertical_typography": vcfg,
                "layout_metrics": {
                    "glyph_count": placements.len(),
                    "ruby_glyph_count": ruby_count,
                    "rotated_punctuation_count": rotated_count,
                    "total_width_px": total_w,
                    "total_height_px": total_h
                }
            }))
            .unwrap_or_default();
            Ok(json!({ "content": [{ "type": "text", "text": text }] }))
        }
        "configure_vertical_text" => {
            let item_id = parse_uuid(args, "item_id")?;
            let vcfg = VerticalTypographyConfig {
                enabled: true,
                tatechuyoko_enabled: args
                    .get("tatechuyoko_enabled")
                    .and_then(Value::as_bool)
                    .unwrap_or(true),
                kinsoku_enabled: args
                    .get("kinsoku_enabled")
                    .and_then(Value::as_bool)
                    .unwrap_or(true),
                rotate_punctuation: args
                    .get("rotate_punctuation")
                    .and_then(Value::as_bool)
                    .unwrap_or(true),
                max_chars_per_column: args
                    .get("max_chars_per_column")
                    .and_then(Value::as_u64)
                    .map(|v| (v as usize).clamp(3, 64))
                    .unwrap_or(14),
                ruby_scale: finite_clamped(args.get("ruby_scale"), 0.45, 0.30, 0.65) as f32,
                ..VerticalTypographyConfig::default()
            };
            guard
                .bus
                .execute(
                    &mut guard.project,
                    EditCommand::SetVerticalTypography {
                        item_id,
                        vertical_typography: vcfg.clone(),
                    },
                    CommandSource::Mcp,
                    None,
                )
                .map_err(|e| e.to_string())?;
            let text = serde_json::to_string_pretty(&json!({
                "action": action,
                "item_id": item_id,
                "vertical_typography": vcfg
            }))
            .unwrap_or_default();
            Ok(json!({ "content": [{ "type": "text", "text": text }] }))
        }
        "add_repeater_shape" | "configure_repeater" => {
            let pattern = match args
                .get("pattern")
                .and_then(Value::as_str)
                .unwrap_or("radial")
            {
                "linear" => RepeaterPattern::Linear,
                "grid" => RepeaterPattern::Grid,
                "spiral" => RepeaterPattern::Spiral,
                _ => RepeaterPattern::Radial,
            };
            let rep = ShapeRepeaterConfig {
                enabled: true,
                pattern,
                copies: args
                    .get("copies")
                    .and_then(Value::as_u64)
                    .map(|v| (v as u32).clamp(1, 48))
                    .unwrap_or(8),
                offset_x: finite_clamped(args.get("offset_x"), 48.0, -400.0, 400.0) as f32,
                offset_y: finite_clamped(args.get("offset_y"), 0.0, -400.0, 400.0) as f32,
                radius_px: finite_clamped(args.get("radius_px"), 96.0, 8.0, 600.0) as f32,
                rotation_step_deg: finite_clamped(
                    args.get("rotation_step_deg"),
                    20.0,
                    -180.0,
                    180.0,
                ) as f32,
                scale_decay: finite_clamped(args.get("scale_decay"), 0.94, 0.5, 1.25) as f32,
                opacity_decay: finite_clamped(args.get("opacity_decay"), 0.92, 0.4, 1.0) as f32,
                delay_sec_per_copy: finite_clamped(args.get("delay_sec_per_copy"), 0.05, 0.0, 2.0)
                    as f32,
                ..ShapeRepeaterConfig::default()
            };
            let insts = evaluate_shape_repeater_instances(&rep, 2.0);
            let target_id = if action == "configure_repeater" {
                let id = parse_uuid(args, "item_id")?;
                guard
                    .bus
                    .execute(
                        &mut guard.project,
                        EditCommand::SetShapeRepeater {
                            item_id: id,
                            shape_repeater: rep.clone(),
                        },
                        CommandSource::Mcp,
                        None,
                    )
                    .map_err(|e| e.to_string())?;
                id
            } else {
                let (sw, sh) = guard
                    .project
                    .active_scene()
                    .map(|s| (s.width as f32, s.height as f32))
                    .unwrap_or((1920.0, 1080.0));
                let mut item = TimelineItem::new(
                    "GeometricRepeater",
                    start,
                    dur,
                    ItemKind::VectorShape {
                        config: VectorShapeConfig {
                            width: 64.0,
                            height: 64.0,
                            ..VectorShapeConfig::default()
                        },
                    },
                );
                item.transform.x = sw * 0.5;
                item.transform.y = sh * 0.5;
                item.shape_repeater = rep.clone();
                let id = item.id;
                guard
                    .bus
                    .execute(
                        &mut guard.project,
                        EditCommand::AddObject {
                            layer_index: layer_idx,
                            item,
                        },
                        CommandSource::Mcp,
                        None,
                    )
                    .map_err(|e| e.to_string())?;
                id
            };
            let text = serde_json::to_string_pretty(&json!({
                "action": action,
                "item_id": target_id,
                "shape_repeater": rep,
                "evaluated_instance_count_at_2s": insts.len()
            }))
            .unwrap_or_default();
            Ok(json!({ "content": [{ "type": "text", "text": text }] }))
        }
        "add_beveled_3d_text" => {
            let content = args
                .get("content")
                .and_then(Value::as_str)
                .unwrap_or("CINEMA")
                .to_string();
            let extrude_depth = finite_clamped(args.get("extrude_depth"), 0.36, 0.05, 2.0) as f32;
            let bevel_size = finite_clamped(args.get("bevel_size"), 0.08, 0.0, 0.4) as f32;
            let bevel_segments = args
                .get("bevel_segments")
                .and_then(Value::as_u64)
                .map(|v| (v as u32).clamp(1, 4))
                .unwrap_or(3);
            let mesh =
                build_beveled_3d_text_mesh(&content, extrude_depth, bevel_size, bevel_segments);

            let (sw, sh) = guard
                .project
                .active_scene()
                .map(|s| (s.width as f32, s.height as f32))
                .unwrap_or((1920.0, 1080.0));
            let mut item = TimelineItem::new(
                format!("Beveled3D: {content}"),
                start,
                dur,
                ItemKind::Mesh3D {
                    config: Mesh3DConfig {
                        preset: Mesh3DPreset::ExtrudedText,
                        text_content: content.clone(),
                        extrude_depth,
                        bevel_size,
                        bevel_segments,
                        width: 480.0,
                        height: 240.0,
                        ..Mesh3DConfig::default()
                    },
                },
            );
            item.transform.x = sw * 0.5;
            item.transform.y = sh * 0.5;
            let id = item.id;
            guard
                .bus
                .execute(
                    &mut guard.project,
                    EditCommand::AddObject {
                        layer_index: layer_idx,
                        item,
                    },
                    CommandSource::Mcp,
                    None,
                )
                .map_err(|e| e.to_string())?;

            let text = serde_json::to_string_pretty(&json!({
                "action": action,
                "item_id": id,
                "text_content": content,
                "extrude_depth": extrude_depth,
                "bevel_size": bevel_size,
                "bevel_segments": bevel_segments,
                "mesh_vertex_count": mesh.vertices.len(),
                "mesh_triangle_count": mesh.indices.len() / 3
            }))
            .unwrap_or_default();
            Ok(json!({ "content": [{ "type": "text", "text": text }] }))
        }
        other => Err(format!("unknown typography v2 action: {other}")),
    }
}

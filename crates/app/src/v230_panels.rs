//! v23.0「Immersive Spatial MV-HEVC, ACES 2.0/OCIO v2, 4-Stem Music Mixer & Film Print Lab」（#109〜#112）Studio Hub パネル
//!
//! - **#109** `ui_spatial_video_stereo_tab`: Apple Vision Pro / Spatial Video (MV-HEVC / SBS / OU / Anaglyph) 視差＆コンフォート最適化（第 21 本 WGSL）
//! - **#110** `ui_aces20_ocio_v2_tab`: OpenColorIO v2 (`.ocio`) ＆ ACES 2.0 Output Transform（JMh 知覚色域圧縮 / DRT）
//! - **#111** `ui_music_stem_mixer_tab`: オフライン 4-Stem 音楽分離ミキサー（Vocals / Drums / Bass / Other）
//! - **#112** `ui_film_print_lab_tab`: プロ映画ラボ（16mm/35mm/65mm 3 層乳剤グレイン・ハレーション・ゲートウィーブ）

use eframe::egui;
use ve_core::{
    Aces20OutputDevice, CommandSource, EditCommand, FilmStockEmulation, StemRemixPreset,
    StereoProjectionLayout, analyze_spatial_video_comfort_zone, compute_film_lab_frame_metrics,
    export_ocio_v2_config, separate_and_remix_4_stems, verify_ocio_v2_roundtrip,
};
use ve_mcp::SharedEditorSession;
use ve_render::{SPATIAL_STEREO_V230_WGSL, validate_all_builtin_wgsl_shaders, validate_wgsl};

fn exec_gui(session: &SharedEditorSession, cmd: EditCommand, coalesce: Option<&str>) -> bool {
    let Ok(mut guard) = session.lock() else {
        return false;
    };
    let s = &mut *guard;
    s.bus
        .execute(&mut s.project, cmd, CommandSource::Gui, coalesce)
        .is_ok()
}

/// v23.0 #109〜#112 スタジオパネル状態
pub struct V230PanelsState {
    pub spatial_status: String,
    pub ocio_preview: String,
    pub ocio_status: String,
    pub stem_status: String,
    pub film_status: String,
}

impl Default for V230PanelsState {
    fn default() -> Self {
        Self {
            spatial_status:
                "Spatial Video / MV-HEVC ステレオ視差＆コンフォート最適化（全 24 WGSL）待機中"
                    .into(),
            ocio_preview: String::new(),
            ocio_status: "OpenColorIO v2 (.ocio) & ACES 2.0 JMh DRT 待機中".into(),
            stem_status: "オフライン 4-Stem 音楽分離ミキサー（Vocals/Drums/Bass/Other）待機中"
                .into(),
            film_status:
                "プロ映画ラボ（16mm/35mm/65mm グレイン・ハレーション・ゲートウィーブ）待機中".into(),
        }
    }
}

impl V230PanelsState {
    /// #109: Spatial Video / MV-HEVC ステレオ視差＆コンフォート最適化タブ（VFX Hub）
    pub fn ui_spatial_video_stereo_tab(
        &mut self,
        ui: &mut egui::Ui,
        session: &SharedEditorSession,
    ) -> bool {
        let mut changed = false;
        let (mut cfg, w, h) = match session.lock() {
            Ok(g) => g
                .project
                .active_scene()
                .map(|s| (s.spatial_video_stereo.clone(), s.width, s.height))
                .unwrap_or((Default::default(), 1920, 1080)),
            Err(_) => return false,
        };

        ui.heading("🥽 Spatial Video / MV-HEVC ステレオ視差＆コンフォート最適化 (#109)");
        ui.label("Apple Vision Pro 向け MV-HEVC (`vexu`/`hfov`/`stri`)・Side-by-Side・Over-Under・Anaglyph 出力と VR 酔い防止コンフォートゾーン（≤ 1.5°）自動クランプを制御します。");
        ui.separator();

        let mut dirty = false;
        dirty |= ui
            .checkbox(
                &mut cfg.enabled,
                "Spatial Stereo レンダリングパスを有効化（第 21 WGSL）",
            )
            .changed();
        dirty |= ui
            .checkbox(
                &mut cfg.auto_clamp_comfort_zone,
                "コンフォートゾーン超過時に IPD / ピクセル視差を自動安全クランプ",
            )
            .changed();
        dirty |= ui
            .checkbox(&mut cfg.show_disparity_hud, "視差セーフゾーン HUD を表示")
            .changed();

        ui.horizontal(|ui| {
            ui.label("出力レイアウト:");
            for layout in [
                StereoProjectionLayout::SideBySide,
                StereoProjectionLayout::OverUnder,
                StereoProjectionLayout::AnaglyphRedCyan,
                StereoProjectionLayout::MvHevcSpatial,
            ] {
                if ui
                    .selectable_label(cfg.layout == layout, layout.label())
                    .clicked()
                {
                    cfg.layout = layout;
                    dirty = true;
                }
            }
        });

        dirty |= ui
            .add(egui::Slider::new(&mut cfg.ipd_mm, 45.0..=80.0).text("IPD (mm)"))
            .changed();
        dirty |= ui
            .add(
                egui::Slider::new(&mut cfg.horizontal_fov_deg, 25.0..=130.0)
                    .text("水平視野角 HFOV (deg)"),
            )
            .changed();
        dirty |= ui
            .add(
                egui::Slider::new(&mut cfg.convergence_distance_m, 0.4..=20.0)
                    .text("収束面距離 (m)"),
            )
            .changed();
        dirty |= ui
            .add(egui::Slider::new(&mut cfg.near_subject_m, 0.25..=10.0).text("近景被写体距離 (m)"))
            .changed();
        dirty |= ui
            .add(
                egui::Slider::new(&mut cfg.disparity_strength_px, 0.0..=48.0)
                    .text("水平視差強度 (px)"),
            )
            .changed();

        if ui
            .button("🧪 コンフォートゾーン解析 ＆ MV-HEVC メタデータ生成 ＋ 全 24 WGSL 検証")
            .clicked()
        {
            let rep = analyze_spatial_video_comfort_zone(&cfg, w, h);
            let wgsl_21 = validate_wgsl(SPATIAL_STEREO_V230_WGSL).is_ok();
            let all_wgsl = validate_all_builtin_wgsl_shaders();
            self.spatial_status = format!(
                "Comfort={} | Near={:.2}° Far={:.2}° Range={:.2}° | SafeIPD={:.1}mm Shift={:.1}px | WGSL21={} ({}/{}) | SHA256={}…",
                if rep.comfort_zone_passed {
                    "PASS"
                } else {
                    "CLAMPED"
                },
                rep.near_disparity_deg,
                rep.far_disparity_deg,
                rep.total_disparity_range_deg,
                rep.recommended_ipd_mm,
                rep.clamped_disparity_px,
                wgsl_21,
                all_wgsl.iter().filter(|c| c.valid).count(),
                all_wgsl.len(),
                &rep.metadata_sha256[..12],
            );
            cfg.enabled = true;
            dirty = true;
        }

        ui.label(&self.spatial_status);

        if dirty
            && exec_gui(
                session,
                EditCommand::SetSpatialVideoStereo {
                    spatial_video_stereo: cfg,
                },
                Some("v230.spatial_stereo"),
            )
        {
            changed = true;
        }
        changed
    }

    /// #110: OpenColorIO v2 (.ocio) & ACES 2.0 Output Transform タブ（Color Hub）
    pub fn ui_aces20_ocio_v2_tab(
        &mut self,
        ui: &mut egui::Ui,
        session: &SharedEditorSession,
    ) -> bool {
        let mut changed = false;
        let mut cfg = match session.lock() {
            Ok(g) => g
                .project
                .active_scene()
                .map(|s| s.aces20_ocio.clone())
                .unwrap_or_default(),
            Err(_) => return false,
        };

        ui.heading("🎨 OpenColorIO v2 (.ocio) ＆ ACES 2.0 Output Transform (#110)");
        ui.label("Pure-Rust OCIO v2.3 コンフィグ往復生成と ACES 2.0 JMh 知覚色域圧縮＋ハイライトロールオフ DRT を適用します。");
        ui.separator();

        let mut dirty = false;
        dirty |= ui
            .checkbox(&mut cfg.enabled, "ACES 2.0 / OCIO v2 DRT パスを有効化")
            .changed();
        dirty |= ui
            .checkbox(&mut cfg.show_ocio_hud, "OCIO v2 ステータス HUD を表示")
            .changed();

        ui.horizontal_wrapped(|ui| {
            ui.label("出力デバイス:");
            for dev in [
                Aces20OutputDevice::SdrRec709_100nit,
                Aces20OutputDevice::HdrPq1000nit,
                Aces20OutputDevice::HdrPq4000nit,
                Aces20OutputDevice::DciP3D65_48nit,
                Aces20OutputDevice::Rec2020Hlg1000nit,
            ] {
                if ui
                    .selectable_label(cfg.output_device == dev, dev.label())
                    .clicked()
                {
                    cfg.output_device = dev;
                    dirty = true;
                }
            }
        });

        dirty |= ui
            .add(egui::Slider::new(&mut cfg.exposure_ev, -4.0..=4.0).text("露出補正 (EV)"))
            .changed();
        dirty |= ui
            .add(
                egui::Slider::new(&mut cfg.jmh_gamut_compress, 0.0..=1.0)
                    .text("JMh 知覚色域圧縮 (ネオン保護)"),
            )
            .changed();
        dirty |= ui
            .add(
                egui::Slider::new(&mut cfg.highlight_rolloff, 0.2..=1.0)
                    .text("ハイライトロールオフ"),
            )
            .changed();
        dirty |= ui
            .add(egui::Slider::new(&mut cfg.surround_gamma, 0.75..=1.15).text("周辺光ガンマ補正"))
            .changed();

        if ui
            .button("🧪 .ocio v2.3 エクスポート往復 ＆ ACES 2.0 DRT 検証")
            .clicked()
        {
            let rep = verify_ocio_v2_roundtrip(&cfg);
            self.ocio_preview = export_ocio_v2_config(&cfg);
            self.ocio_status = format!(
                "OCIO v{} | Roundtrip={} | MidGrey(0.18)={:.4} | Hi16x={:.4} | NeonMax={:.4} | SHA256={}…",
                rep.ocio_profile_version,
                rep.roundtrip_exact,
                rep.mid_grey_output,
                rep.highlight_16x_output,
                rep.neon_gamut_compressed_max,
                &rep.ocio_yaml_sha256[..12],
            );
            cfg.enabled = true;
            dirty = true;
        }

        ui.label(&self.ocio_status);
        if !self.ocio_preview.is_empty() {
            egui::ScrollArea::vertical()
                .max_height(120.0)
                .show(ui, |ui| {
                    ui.monospace(&self.ocio_preview);
                });
        }

        if dirty
            && exec_gui(
                session,
                EditCommand::SetAces20Ocio { aces20_ocio: cfg },
                Some("v230.aces20_ocio"),
            )
        {
            changed = true;
        }
        changed
    }

    /// #111: オフライン 4-Stem 音楽分離ミキサータブ（Audio Hub）
    pub fn ui_music_stem_mixer_tab(
        &mut self,
        ui: &mut egui::Ui,
        session: &SharedEditorSession,
    ) -> bool {
        let mut changed = false;
        let mut cfg = match session.lock() {
            Ok(g) => g
                .project
                .active_scene()
                .map(|s| s.music_stem_mixer.clone())
                .unwrap_or_default(),
            Err(_) => return false,
        };

        ui.heading("🎚 オフライン 4-Stem 音楽分離ミキサー（Vocals / Drums / Bass / Other）(#111)");
        ui.label("完全オフライン Pure-Rust で BGM を 4 ステム分離し、ボーカルカット・音ハメ強調・会話ダッキング用ベッドを即時再合成します。");
        ui.separator();

        let mut dirty = false;
        dirty |= ui
            .checkbox(&mut cfg.enabled, "4-Stem ミキサーを有効化")
            .changed();
        dirty |= ui
            .checkbox(&mut cfg.show_stem_hud, "4-Stem レベルメーター HUD を表示")
            .changed();

        ui.horizontal_wrapped(|ui| {
            ui.label("リミックスプリセット:");
            for preset in [
                StemRemixPreset::OriginalMix,
                StemRemixPreset::KaraokeVocalCut,
                StemRemixPreset::DrumAndBassBoost,
                StemRemixPreset::AmbientInstrumental,
                StemRemixPreset::DialogueDuckBed,
            ] {
                if ui
                    .selectable_label(cfg.preset == preset, preset.label())
                    .clicked()
                {
                    cfg.preset = preset;
                    let (v, d, b, o) = preset.stem_gains();
                    cfg.vocals_gain = v;
                    cfg.drums_gain = d;
                    cfg.bass_gain = b;
                    cfg.other_gain = o;
                    dirty = true;
                }
            }
        });

        dirty |= ui
            .add(egui::Slider::new(&mut cfg.vocals_gain, 0.0..=2.0).text("🎤 Vocals Gain"))
            .changed();
        dirty |= ui
            .add(egui::Slider::new(&mut cfg.drums_gain, 0.0..=2.0).text("🥁 Drums Gain"))
            .changed();
        dirty |= ui
            .add(egui::Slider::new(&mut cfg.bass_gain, 0.0..=2.0).text("🎸 Bass Gain"))
            .changed();
        dirty |= ui
            .add(egui::Slider::new(&mut cfg.other_gain, 0.0..=2.0).text("🎹 Other Gain"))
            .changed();
        dirty |= ui
            .add(egui::Slider::new(&mut cfg.target_bpm, 40.0..=240.0).text("ターゲット BPM"))
            .changed();

        if ui
            .button("🧪 4-Stem 分離＆リミッター保護リミックス実測")
            .clicked()
        {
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
            let out = separate_and_remix_4_stems(&probe, sr, &cfg);
            self.stem_status = format!(
                "RMS V={:.3} D={:.3} B={:.3} O={:.3} | Peak={:.2} dBFS | Limiter={} | SHA256={}…",
                out.report.vocals_rms,
                out.report.drums_rms,
                out.report.bass_rms,
                out.report.other_rms,
                out.report.remixed_peak_db,
                out.report.limiter_engaged,
                &out.report.remixed_pcm_sha256[..12],
            );
            cfg.enabled = true;
            dirty = true;
        }

        ui.label(&self.stem_status);

        if dirty
            && exec_gui(
                session,
                EditCommand::SetMusicStemMixer {
                    music_stem_mixer: cfg,
                },
                Some("v230.music_stem"),
            )
        {
            changed = true;
        }
        changed
    }

    /// #112: プロ映画ラボ（16mm/35mm/65mm フィルム物理シミュレータ）タブ（Color Hub）
    pub fn ui_film_print_lab_tab(
        &mut self,
        ui: &mut egui::Ui,
        session: &SharedEditorSession,
    ) -> bool {
        let mut changed = false;
        let mut cfg = match session.lock() {
            Ok(g) => g
                .project
                .active_scene()
                .map(|s| s.film_print_lab.clone())
                .unwrap_or_default(),
            Err(_) => return false,
        };

        ui.heading(
            "🎞 プロ映画ラボ：16mm/35mm/65mm フィルムグレイン・ハレーション・ゲートウィーブ (#112)",
        );
        ui.label("銀塩 3 層乳剤グレイン・赤層ハレーション拡散・フィルムゲート微振動（Gate Weave）・光学ビネットを決定論シミュレーションします。");
        ui.separator();

        let mut dirty = false;
        dirty |= ui
            .checkbox(&mut cfg.enabled, "フィルム物理ラボパスを有効化")
            .changed();
        dirty |= ui
            .checkbox(&mut cfg.show_lab_hud, "フィルムゲージ HUD を表示")
            .changed();

        ui.horizontal_wrapped(|ui| {
            ui.label("フィルムストック:");
            for stock in [
                FilmStockEmulation::Kodak5219_500T,
                FilmStockEmulation::Kodak5207_250D,
                FilmStockEmulation::FujiEterna500,
                FilmStockEmulation::IlfordHp5Mono,
                FilmStockEmulation::Imax65mm250D,
            ] {
                if ui
                    .selectable_label(cfg.stock == stock, stock.label())
                    .clicked()
                {
                    cfg.stock = stock;
                    dirty = true;
                }
            }
        });

        dirty |= ui
            .add(egui::Slider::new(&mut cfg.grain_amount, 0.0..=1.0).text("3 層乳剤グレイン強度"))
            .changed();
        dirty |= ui
            .add(
                egui::Slider::new(&mut cfg.halation_amount, 0.0..=1.0).text("赤層ハレーション強度"),
            )
            .changed();
        dirty |= ui
            .add(
                egui::Slider::new(&mut cfg.gate_weave_px, 0.0..=4.0)
                    .text("ゲートウィーブ振幅 (px)"),
            )
            .changed();
        dirty |= ui
            .add(egui::Slider::new(&mut cfg.optical_vignette, 0.0..=0.6).text("光学周辺減光"))
            .changed();

        if ui.button("🧪 フレーム物理メトリクス診断").clicked() {
            let m = compute_film_lab_frame_metrics(&cfg, 24);
            self.film_status = format!(
                "{} ({}mm) | Weave=({:+.3}, {:+.3})px | GrainRMS={:.4} | HalationRadius={:.2}px | SHA256={}…",
                m.stock_label,
                m.gauge_mm,
                m.gate_weave_dx_px,
                m.gate_weave_dy_px,
                m.effective_grain_rms,
                m.halation_red_spread_radius_px,
                &m.lab_profile_sha256[..12],
            );
            cfg.enabled = true;
            dirty = true;
        }

        ui.label(&self.film_status);

        if dirty
            && exec_gui(
                session,
                EditCommand::SetFilmPrintLab {
                    film_print_lab: cfg,
                },
                Some("v230.film_lab"),
            )
        {
            changed = true;
        }
        changed
    }
}

//! v12.0 #65〜#68 Cinema Color Science, HDR Mastering, Pro DAW & Typography 2.0 スタジオパネル
//!
//! 既存の 6 スタジオ Hub 内サブタブとしてトップバー肥大化ゼロ・機能ゼロ欠落で統合される:
//! - Color Hub:
//!   - `ui_hdr_mastering_tab` (#65 ST 2084 PQ / HLG HDR マスタリング・Nit Waveform・Dolby Vision XML)
//!   - `ui_pro_colorist_tab` (#66 トラッキング連動パワーウィンドウ・6×6 カラーワーパー・Kodak 2383 / Fuji 3513)
//! - Audio Hub:
//!   - `ui_pro_daw_tab` (#67 8-Band パラメトリック EQ・FFT スペクトラム・STFT Phase Vocoder・STEM/AAF 書き出し)
//! - VFX & Motion Hub:
//!   - `ui_typography_v2_tab` (#68 日本語縦書きルビ/縦中横/JIS 禁則・幾何学リピーター・3D 面取り押し出し文字)

use eframe::egui::{self, Color32, Pos2, Rect, RichText, Stroke, Ui, Vec2};
use std::f32::consts::TAU;
use ve_audio::{
    AudioGraph, apply_parametric_eq_8, apply_sidechain_compressor, compute_fft_spectrum_db,
    export_project_stems_and_aaf, process_phase_vocoder_pcm,
};
use ve_core::{
    ColorWarperGrid, ColorWarperPreset, CommandSource, EditCommand, EqFilterType, FilmPrintStock,
    HdrLuminanceReport, HdrStandard, ItemId, ItemKind, Mesh3DConfig, Mesh3DPreset,
    PowerWindowGrade, PowerWindowShape, RationalTime, RepeaterPattern, RgbaColor,
    ShapeRepeaterConfig, TextAnimator, TimelineItem, VectorFillMode, VectorShapeConfig,
    VerticalTypographyConfig, build_beveled_3d_text_mesh, build_ffmpeg_hdr_mastering_args,
    compute_eq_frequency_response_db, evaluate_shape_repeater_instances,
    export_dolby_vision_compatible_xml, layout_vertical_ruby_columns,
};
use ve_mcp::SharedEditorSession;
use ve_render::{
    HdrNitWaveformScope, RenderGraph, apply_hdr_mastering_pass, compute_hdr_nit_waveform,
};

/// v12.0 #65〜#68 統合スタジオパネル状態
pub struct V120PanelsState {
    // --- #65 HDR マスタリング ---
    last_hdr_report: Option<HdrLuminanceReport>,
    last_nit_waveform: Option<HdrNitWaveformScope>,
    hdr_status: String,

    // --- #66 プロ・カラリスト ---
    selected_pw_idx: usize,
    warper_hue_idx: usize,
    warper_sat_idx: usize,
    colorist_status: String,

    // --- #67 統合プロ DAW ---
    selected_eq_band: usize,
    fft_spectrum_db: Vec<f32>,
    daw_status: String,

    // --- #68 高度タイポグラフィ 2.0 ---
    vertical_text_input: String,
    vertical_font_size: f32,
    vertical_cfg: VerticalTypographyConfig,
    repeater_cfg: ShapeRepeaterConfig,
    bevel_3d_text: String,
    bevel_extrude_depth: f32,
    bevel_size: f32,
    bevel_segments: u32,
    typo_status: String,
}

impl Default for V120PanelsState {
    fn default() -> Self {
        Self {
            last_hdr_report: None,
            last_nit_waveform: None,
            hdr_status: "ST 2084 PQ (1000/4000nit) ・ ARIB STD-B67 HLG ・ SDR トリム同時プレビュー ・ Dolby Vision CMv4.0 XML".into(),
            selected_pw_idx: 0,
            warper_hue_idx: 3,
            warper_sat_idx: 3,
            colorist_status: "トラッキング連動パワーウィンドウ ・ 6×6 2D 色度メッシュカラーワーパー ・ Kodak 2383 / Fuji 3513".into(),
            selected_eq_band: 4,
            fft_spectrum_db: vec![-72.0; 48],
            daw_status: "Pure-Rust Radix-2 FFT 8-Band EQ ・ STFT Phase Vocoder ・ サイドチェイン ・ マルチトラック STEM/AAF".into(),
            vertical_text_input: "<rb>映画<rt>えいが</rt></rb>制作24時間、完結！".into(),
            vertical_font_size: 48.0,
            vertical_cfg: VerticalTypographyConfig {
                enabled: true,
                ..VerticalTypographyConfig::default()
            },
            repeater_cfg: ShapeRepeaterConfig {
                enabled: true,
                pattern: RepeaterPattern::Radial,
                copies: 8,
                radius_px: 96.0,
                ..ShapeRepeaterConfig::default()
            },
            bevel_3d_text: "CINEMA".into(),
            bevel_extrude_depth: 0.36,
            bevel_size: 0.08,
            bevel_segments: 3,
            typo_status: "日本語縦書き（ルビ・縦中横・90° 約物回転・JIS 禁則）＆ 幾何学リピーター ＆ 3D 面取り押し出しテキスト".into(),
        }
    }
}

impl V120PanelsState {
    // =========================================================================
    // #65: HDR マスタリング（PQ / HLG / MaxCLL / Nit Waveform / Dolby XML）
    // =========================================================================
    pub fn ui_hdr_mastering_tab(
        &mut self,
        ui: &mut Ui,
        session: &SharedEditorSession,
        render_graph: &mut RenderGraph,
    ) -> bool {
        let mut dirty = false;
        ui.heading("🌈 HDR マスタリング ＆ Nit Waveform (#65)");
        ui.label(
            RichText::new(
                "ST 2084 PQ (1000/4000nit)・ARIB STD-B67 HLG・SDR トリムパス同時確認・Dolby Vision CMv4.0 互換 XML 書き出し",
            )
            .weak(),
        );
        ui.add_space(4.0);

        let mut cfg = {
            let g = session.lock().unwrap();
            g.project
                .active_scene()
                .map(|s| s.hdr_mastering.clone())
                .unwrap_or_default()
        };
        let before = cfg.clone();

        ui.group(|ui| {
            ui.horizontal_wrapped(|ui| {
                ui.checkbox(&mut cfg.enabled, "HDR マスタリングを有効化");
                ui.checkbox(
                    &mut cfg.sdr_trim_preview,
                    "SDR トリムパス同時プレビュー (SDR モニター確認用)",
                );
            });
            ui.horizontal_wrapped(|ui| {
                ui.label("規格:");
                for &st in HdrStandard::ALL {
                    if ui
                        .selectable_label(cfg.standard == st, st.display_name())
                        .clicked()
                    {
                        cfg.standard = st;
                        cfg.mastering_peak_nits = st.default_peak_nits();
                        if st != HdrStandard::Off {
                            cfg.enabled = true;
                        }
                    }
                }
            });
            ui.horizontal(|ui| {
                ui.label("基準白 (Diffuse White):");
                ui.add(
                    egui::Slider::new(&mut cfg.reference_white_nits, 80.0..=400.0).suffix(" nit"),
                );
                ui.label("最大輝度:");
                ui.add(
                    egui::Slider::new(&mut cfg.mastering_peak_nits, 100.0..=4000.0).suffix(" nit"),
                );
            });
            ui.horizontal(|ui| {
                ui.label("ロールオフニー:");
                ui.add(
                    egui::Slider::new(&mut cfg.rolloff_knee_nits, 100.0..=3000.0).suffix(" nit"),
                );
                if cfg.sdr_trim_preview {
                    ui.label("SDR Trim Gain:");
                    ui.add(egui::Slider::new(&mut cfg.sdr_trim_gain, 0.4..=2.0));
                    ui.label("彩度:");
                    ui.add(egui::Slider::new(&mut cfg.sdr_trim_saturation, 0.5..=1.6));
                }
            });
        });

        if cfg != before {
            let mut g = session.lock().unwrap();
            let s = &mut *g;
            if s.bus
                .execute(
                    &mut s.project,
                    EditCommand::SetHdrMastering {
                        hdr_mastering: cfg.clone(),
                    },
                    CommandSource::Gui,
                    Some("v120_hdr_mastering"),
                )
                .is_ok()
            {
                dirty = true;
            }
        }

        ui.horizontal_wrapped(|ui| {
            if ui
                .button("📊 現在フレーム MaxCLL / MaxFALL ＆ Nit Waveform 計測")
                .clicked()
            {
                let (mut temp_proj, scene_id, eval_cfg) = {
                    let g = session.lock().unwrap();
                    let mut p = g.project.clone();
                    let sid = p.active_scene_id;
                    let mut c = cfg.clone();
                    if !c.enabled || c.standard == HdrStandard::Off {
                        c.enabled = true;
                        c.standard = HdrStandard::Hdr10Pq1000;
                    }
                    if let Some(sc) = p.active_scene_mut() {
                        sc.hdr_mastering.enabled = false;
                    }
                    (p, sid, c)
                };
                if let Some(mut frame) = render_graph.render_project_scene_scaled(
                    &temp_proj,
                    scene_id,
                    RationalTime::ZERO,
                    320,
                    180,
                    false,
                ) {
                    let wf = compute_hdr_nit_waveform(&frame, eval_cfg.reference_white_nits);
                    let rep = apply_hdr_mastering_pass(&mut frame, &eval_cfg);
                    self.hdr_status = format!(
                        "計測完了: MaxCLL = {} nit | MaxFALL = {} nit | >1000nit {:.2}% | 平均 {:.1} nit",
                        rep.max_cll_nits,
                        rep.max_fall_nits,
                        rep.pct_pixels_over_1000_nits,
                        wf.report.frame_avg_nits
                    );
                    self.last_hdr_report = Some(rep);
                    self.last_nit_waveform = Some(wf);
                }
                let _ = &mut temp_proj;
            }

            if ui
                .button("📄 Dolby Vision CMv4.0 互換 XML 書き出し")
                .clicked()
            {
                let rep = self.last_hdr_report.clone().unwrap_or(HdrLuminanceReport {
                    max_cll_nits: cfg.mastering_peak_nits.round() as u32,
                    max_fall_nits: (cfg.reference_white_nits * 1.4).round() as u32,
                    frame_peak_nits: cfg.mastering_peak_nits,
                    frame_avg_nits: cfg.reference_white_nits * 0.65,
                    pct_pixels_over_100_nits: 12.0,
                    pct_pixels_over_1000_nits: 0.5,
                    hdr_histogram_bins: [0; 16],
                });
                let maybe_out = {
                    let g = session.lock().unwrap();
                    g.project.active_scene().map(|sc| {
                        let xml =
                            export_dolby_vision_compatible_xml(&g.project.name, sc, &cfg, &rep);
                        let path = g
                            .folder
                            .as_ref()
                            .map(|f| f.exports_dir().join("dolby_vision_cmv4.xml"))
                            .unwrap_or_else(|| {
                                std::env::temp_dir().join("ve_dolby_vision_cmv4.xml")
                            });
                        let args = build_ffmpeg_hdr_mastering_args(&cfg, &rep);
                        (xml, path, args)
                    })
                };
                if let Some((xml, out_path, ff_args)) = maybe_out {
                    if let Some(parent) = out_path.parent() {
                        let _ = std::fs::create_dir_all(parent);
                    }
                    match std::fs::write(&out_path, xml) {
                        Ok(()) => {
                            self.hdr_status = format!(
                                "✅ XML 保存完了: {} | FFmpeg 引数 {} 個生成",
                                out_path.display(),
                                ff_args.len()
                            );
                        }
                        Err(e) => {
                            self.hdr_status = format!("❌ XML 書き出し失敗: {e}");
                        }
                    }
                }
            }
        });

        // Nit キャリブレーション済み HDR Waveform スコープ描画
        ui.add_space(4.0);
        self.paint_hdr_nit_waveform(ui);

        if let Some(ref rep) = self.last_hdr_report {
            let ff = build_ffmpeg_hdr_mastering_args(&cfg, rep);
            ui.collapsing(
                "🎬 FFmpeg HDR10 / HLG メタデータ引数プレビュー",
                |ui| {
                    ui.monospace(ff.join(" "));
                },
            );
        }

        ui.label(RichText::new(&self.hdr_status).weak());
        dirty
    }

    fn paint_hdr_nit_waveform(&self, ui: &mut Ui) {
        let desired = Vec2::new(ui.available_width().clamp(240.0, 680.0), 130.0);
        let (rect, _resp) = ui.allocate_exact_size(desired, egui::Sense::hover());
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 4.0, Color32::from_rgb(14, 16, 22));
        painter.rect_stroke(
            rect,
            4.0,
            Stroke::new(1.0, Color32::from_rgb(54, 62, 78)),
            egui::StrokeKind::Inside,
        );

        // Nit 目盛り線（100 / 203 / 1000 / 4000 nit、PQ 正規化高さ）
        for (nits, label, col) in [
            (100.0_f32, "100nit SDR", Color32::from_rgb(95, 130, 170)),
            (203.0_f32, "203nit Ref", Color32::from_rgb(110, 195, 140)),
            (1000.0_f32, "1000nit PQ", Color32::from_rgb(235, 185, 75)),
            (4000.0_f32, "4000nit Max", Color32::from_rgb(235, 95, 95)),
        ] {
            let pq = ve_core::linear_nits_to_pq_st2084(nits);
            let y = rect.bottom() - pq * rect.height();
            painter.line_segment(
                [Pos2::new(rect.left(), y), Pos2::new(rect.right(), y)],
                Stroke::new(1.0, col.linear_multiply(0.55)),
            );
            painter.text(
                Pos2::new(rect.left() + 4.0, y - 2.0),
                egui::Align2::LEFT_BOTTOM,
                label,
                egui::FontId::monospace(9.5),
                col,
            );
        }

        if let Some(ref wf) = self.last_nit_waveform {
            let max_c = wf.grid.iter().copied().max().unwrap_or(1).max(1) as f32;
            let cw = rect.width() / wf.cols.max(1) as f32;
            let ch = rect.height() / wf.bins.max(1) as f32;
            for b in 0..wf.bins {
                let y = rect.bottom() - (b as f32 + 1.0) * ch;
                for c in 0..wf.cols {
                    let v = wf.grid[b * wf.cols + c];
                    if v == 0 {
                        continue;
                    }
                    let norm = (v as f32 / max_c).sqrt().clamp(0.15, 1.0);
                    let pq_frac = b as f32 / wf.bins.max(1) as f32;
                    let col = if pq_frac > 0.75 {
                        Color32::from_rgba_unmultiplied(255, 130, 80, (norm * 235.0) as u8)
                    } else if pq_frac > 0.50 {
                        Color32::from_rgba_unmultiplied(245, 220, 95, (norm * 225.0) as u8)
                    } else {
                        Color32::from_rgba_unmultiplied(85, 225, 195, (norm * 210.0) as u8)
                    };
                    let cell = Rect::from_min_size(
                        Pos2::new(rect.left() + c as f32 * cw, y),
                        Vec2::new(cw.max(1.5), ch.max(1.5)),
                    );
                    painter.rect_filled(cell, 0.0, col);
                }
            }
        } else {
            painter.text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                "「MaxCLL / MaxFALL ＆ Nit Waveform 計測」を押して HDR 輝度分布を表示",
                egui::FontId::proportional(11.5),
                Color32::from_rgb(155, 165, 180),
            );
        }
    }

    // =========================================================================
    // #66: プロ・カラリスト（Power Windows / 6×6 Color Warper / Film Print）
    // =========================================================================
    pub fn ui_pro_colorist_tab(
        &mut self,
        ui: &mut Ui,
        session: &SharedEditorSession,
        selected_item: Option<ItemId>,
    ) -> bool {
        let mut dirty = false;
        ui.heading(
            "🎨 プロ・カラリスト（Power Windows ・ カラーワーパー ・ フィルムプリント）(#66)",
        );

        let (mut cfg, scene_items) = {
            let g = session.lock().unwrap();
            let c = g
                .project
                .active_scene()
                .map(|s| s.pro_colorist.clone())
                .unwrap_or_default();
            let mut items: Vec<(ItemId, String)> = Vec::new();
            if let Some(sc) = g.project.active_scene() {
                for (li, l) in sc.layers.iter().enumerate() {
                    for it in &l.items {
                        items.push((it.id, format!("L{} {}", li + 1, it.name)));
                    }
                }
            }
            (c, items)
        };
        let before = cfg.clone();

        ui.checkbox(&mut cfg.enabled, "プロ・カラリスト パイプラインを有効化");

        // --- 1. Kodak 2383 / Fuji 3513 銀塩フィルムプリント ---
        ui.group(|ui| {
            ui.strong(
                "🎞 銀塩フィルムプリント物理エミュレーション（H&D 特性曲線＋色素クロストーク）",
            );
            ui.horizontal_wrapped(|ui| {
                for &st in FilmPrintStock::ALL {
                    if ui
                        .selectable_label(cfg.film_print.stock == st, st.display_name())
                        .clicked()
                    {
                        cfg.film_print.stock = st;
                        if st != FilmPrintStock::Off {
                            cfg.enabled = true;
                        }
                    }
                }
            });
            ui.horizontal(|ui| {
                ui.label("適用強度:");
                ui.add(egui::Slider::new(&mut cfg.film_print.strength, 0.0..=1.0));
                ui.label("濃度コントラスト:");
                ui.add(egui::Slider::new(
                    &mut cfg.film_print.density_contrast,
                    0.5..=2.0,
                ));
                ui.label("暖色トリム:");
                ui.add(egui::Slider::new(&mut cfg.film_print.warmth, -0.5..=0.5));
            });
        });

        // --- 2. 6×6 2D 色度メッシュ カラーワーパー ---
        ui.group(|ui| {
            ui.horizontal_wrapped(|ui| {
                ui.strong("🕸 6×6 カラーワーパー（2D 色相×彩度メッシュ）");
                ui.checkbox(&mut cfg.color_warper.enabled, "有効");
                for &preset in ColorWarperPreset::ALL {
                    if ui.small_button(preset.display_name()).clicked() {
                        cfg.color_warper = ColorWarperGrid::from_preset(preset);
                        if preset != ColorWarperPreset::Neutral {
                            cfg.enabled = true;
                        }
                        self.colorist_status =
                            format!("カラーワーパー プリセット適用: {}", preset.display_name());
                    }
                }
            });

            ui.horizontal(|ui| {
                self.paint_color_warper_web(ui, &cfg.color_warper);
                ui.vertical(|ui| {
                    let hue_names = [
                        "Red 0°",
                        "Yellow 60°",
                        "Green 120°",
                        "Cyan 180°",
                        "Blue 240°",
                        "Magenta 300°",
                    ];
                    ui.horizontal(|ui| {
                        ui.label("色相セクター:");
                        for (idx, lbl) in hue_names.iter().enumerate() {
                            if ui
                                .selectable_label(self.warper_hue_idx == idx, *lbl)
                                .clicked()
                            {
                                self.warper_hue_idx = idx;
                            }
                        }
                    });
                    ui.horizontal(|ui| {
                        ui.label("彩度リング (0=低〜5=高):");
                        for si in 0..6 {
                            if ui
                                .selectable_label(self.warper_sat_idx == si, format!("S{si}"))
                                .clicked()
                            {
                                self.warper_sat_idx = si;
                            }
                        }
                    });
                    let h = self.warper_hue_idx.min(5);
                    let s = self.warper_sat_idx.min(5);
                    ui.add(
                        egui::Slider::new(
                            &mut cfg.color_warper.hue_offsets_deg[h][s],
                            -60.0..=60.0,
                        )
                        .text("色相シフト (°)"),
                    );
                    ui.add(
                        egui::Slider::new(&mut cfg.color_warper.sat_scales[h][s], 0.0..=2.0)
                            .text("彩度倍率"),
                    );
                });
            });
        });

        // --- 3. トラッキング連動パワーウィンドウ ---
        ui.group(|ui| {
            ui.horizontal_wrapped(|ui| {
                ui.strong(format!(
                    "🎯 トラッキング連動パワーウィンドウ ({} 個)",
                    cfg.power_windows.len()
                ));
                if ui.small_button("➕ 楕円スポット追加").clicked() {
                    cfg.enabled = true;
                    let pw = PowerWindowGrade {
                        track_source_item_id: selected_item,
                        ..PowerWindowGrade::default()
                    };
                    cfg.power_windows.push(pw);
                    self.selected_pw_idx = cfg.power_windows.len().saturating_sub(1);
                }
                if ui.small_button("➕ グラデーション追加").clicked() {
                    cfg.enabled = true;
                    let pw = PowerWindowGrade {
                        name: "Sky Grad ND".into(),
                        shape: PowerWindowShape::LinearGradient,
                        center: [0.5, 0.35],
                        softness: 0.22,
                        inside_exposure: -0.55,
                        outside_exposure: 0.1,
                        ..PowerWindowGrade::default()
                    };
                    cfg.power_windows.push(pw);
                    self.selected_pw_idx = cfg.power_windows.len().saturating_sub(1);
                }
            });

            if !cfg.power_windows.is_empty() {
                if self.selected_pw_idx >= cfg.power_windows.len() {
                    self.selected_pw_idx = cfg.power_windows.len() - 1;
                }
                let mut remove_idx: Option<usize> = None;
                ui.horizontal_wrapped(|ui| {
                    for (i, pw) in cfg.power_windows.iter().enumerate() {
                        if ui
                            .selectable_label(
                                self.selected_pw_idx == i,
                                format!("#{} {}", i + 1, pw.name),
                            )
                            .clicked()
                        {
                            self.selected_pw_idx = i;
                        }
                    }
                    if ui.small_button("🗑 削除").clicked() {
                        remove_idx = Some(self.selected_pw_idx);
                    }
                });
                if let Some(ri) = remove_idx {
                    cfg.power_windows.remove(ri);
                } else if let Some(pw) = cfg.power_windows.get_mut(self.selected_pw_idx) {
                    ui.horizontal_wrapped(|ui| {
                        ui.checkbox(&mut pw.enabled, "有効");
                        ui.checkbox(&mut pw.invert, "マスク反転");
                        for &sh in PowerWindowShape::ALL {
                            if ui
                                .selectable_label(pw.shape == sh, sh.display_name())
                                .clicked()
                            {
                                pw.shape = sh;
                            }
                        }
                    });
                    ui.horizontal(|ui| {
                        ui.label("追従アイテム:");
                        let cur_name = pw
                            .track_source_item_id
                            .and_then(|tid| scene_items.iter().find(|(id, _)| *id == tid))
                            .map(|(_, n)| n.as_str())
                            .unwrap_or("なし (固定)");
                        egui::ComboBox::from_id_salt("pw_track_src")
                            .selected_text(cur_name)
                            .show_ui(ui, |ui| {
                                if ui
                                    .selectable_label(
                                        pw.track_source_item_id.is_none(),
                                        "なし (固定)",
                                    )
                                    .clicked()
                                {
                                    pw.track_source_item_id = None;
                                }
                                for (id, name) in &scene_items {
                                    if ui
                                        .selectable_label(
                                            pw.track_source_item_id == Some(*id),
                                            name,
                                        )
                                        .clicked()
                                    {
                                        pw.track_source_item_id = Some(*id);
                                    }
                                }
                            });
                    });
                    ui.horizontal(|ui| {
                        ui.add(egui::Slider::new(&mut pw.center[0], 0.0..=1.0).text("中心 X"));
                        ui.add(egui::Slider::new(&mut pw.center[1], 0.0..=1.0).text("中心 Y"));
                        ui.add(egui::Slider::new(&mut pw.softness, 0.01..=0.5).text("フェザー"));
                    });
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::Slider::new(&mut pw.inside_exposure, -2.5..=2.5)
                                .text("内側露出 EV"),
                        );
                        ui.add(
                            egui::Slider::new(&mut pw.outside_exposure, -2.5..=2.5)
                                .text("外側露出 EV"),
                        );
                    });
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::Slider::new(&mut pw.inside_saturation, 0.0..=2.5)
                                .text("内側彩度"),
                        );
                        ui.add(
                            egui::Slider::new(&mut pw.outside_saturation, 0.0..=2.5)
                                .text("外側彩度"),
                        );
                        ui.add(
                            egui::Slider::new(&mut pw.inside_temp, -1.0..=1.0).text("内側色温度"),
                        );
                    });
                }
            }
        });

        if cfg != before {
            let mut g = session.lock().unwrap();
            let s = &mut *g;
            if s.bus
                .execute(
                    &mut s.project,
                    EditCommand::SetProColorist { pro_colorist: cfg },
                    CommandSource::Gui,
                    Some("v120_pro_colorist"),
                )
                .is_ok()
            {
                dirty = true;
            }
        }

        ui.label(RichText::new(&self.colorist_status).weak());
        dirty
    }

    fn paint_color_warper_web(&self, ui: &mut Ui, grid: &ColorWarperGrid) {
        let size = Vec2::splat(136.0);
        let (rect, _resp) = ui.allocate_exact_size(size, egui::Sense::hover());
        let painter = ui.painter_at(rect);
        let center = rect.center();
        let max_r = rect.width() * 0.44;
        painter.rect_filled(rect, 6.0, Color32::from_rgb(18, 20, 26));

        let sector_colors = [
            Color32::from_rgb(235, 85, 85),
            Color32::from_rgb(235, 205, 70),
            Color32::from_rgb(90, 215, 115),
            Color32::from_rgb(75, 210, 225),
            Color32::from_rgb(95, 130, 245),
            Color32::from_rgb(220, 95, 225),
        ];

        for ring in 1..=5 {
            let r = max_r * (ring as f32 / 5.0);
            painter.circle_stroke(center, r, Stroke::new(0.8, Color32::from_rgb(48, 54, 68)));
        }

        // 変形後の格子点をプロット
        for h in 0..6 {
            let base_deg = h as f32 * 60.0;
            for s in 1..6 {
                let dh = grid.hue_offsets_deg[h][s];
                let sm = grid.sat_scales[h][s];
                let ang = ((base_deg + dh).to_radians()) - std::f32::consts::FRAC_PI_2;
                let r = (max_r * (s as f32 / 5.0) * sm).clamp(4.0, max_r * 1.05);
                let pt = Pos2::new(center.x + ang.cos() * r, center.y + ang.sin() * r);
                let is_sel = h == self.warper_hue_idx && s == self.warper_sat_idx;
                painter.circle_filled(
                    pt,
                    if is_sel { 4.2 } else { 2.4 },
                    if is_sel {
                        Color32::WHITE
                    } else {
                        sector_colors[h]
                    },
                );
            }
        }
    }

    // =========================================================================
    // #67: 統合プロ DAW（8-Band EQ / FFT / Phase Vocoder / Sidechain / STEM+AAF）
    // =========================================================================
    pub fn ui_pro_daw_tab(&mut self, ui: &mut Ui, session: &SharedEditorSession) -> bool {
        let mut dirty = false;
        ui.heading("🎚 統合プロ DAW ミキサー（8-Band EQ ・ Phase Vocoder ・ STEM/AAF）(#67)");

        let (mut cfg, sr) = {
            let g = session.lock().unwrap();
            let c = g
                .project
                .active_scene()
                .map(|s| s.pro_daw.clone())
                .unwrap_or_default();
            (c, g.project.settings.audio_sample_rate.max(8000))
        };
        let before = cfg.clone();

        // --- 1. 8-Band パラメトリック EQ ＋ FFT スペクトラムアナライザ ---
        ui.group(|ui| {
            ui.horizontal_wrapped(|ui| {
                ui.checkbox(&mut cfg.eq8.enabled, "8-Band パラメトリック EQ を有効化");
                if ui.small_button("🔄 フラット").clicked() {
                    cfg.eq8 = ve_core::ParametricEq8Config {
                        enabled: true,
                        ..ve_core::ParametricEq8Config::default()
                    };
                }
                if ui.small_button("🎙 放送ボーカル").clicked() {
                    cfg.eq8.enabled = true;
                    cfg.eq8.bands[0].enabled = true;
                    cfg.eq8.bands[0].freq_hz = 80.0;
                    cfg.eq8.bands[2].gain_db = -2.5;
                    cfg.eq8.bands[5].freq_hz = 3200.0;
                    cfg.eq8.bands[5].gain_db = 3.5;
                    cfg.eq8.bands[7].gain_db = 2.0;
                }
                if ui.small_button("🎵 FFT＆Vocoder 試算").clicked() {
                    let n = (sr as usize / 4).max(1024);
                    let mut pcm = Vec::with_capacity(n * 2);
                    let mut key = Vec::with_capacity(n * 2);
                    for i in 0..n {
                        let t = i as f32 / sr as f32;
                        let s = (TAU * 220.0 * t).sin() * 0.3 + (TAU * 1200.0 * t).sin() * 0.2;
                        pcm.push(s);
                        pcm.push(s);
                        key.push(0.5);
                        key.push(0.5);
                    }
                    apply_parametric_eq_8(&mut pcm, 2, sr, &cfg.eq8);
                    let gr = apply_sidechain_compressor(&mut pcm, &key, 2, sr, &cfg.sidechain_comp);
                    let out = process_phase_vocoder_pcm(
                        &pcm,
                        2,
                        cfg.phase_vocoder.time_stretch_ratio,
                        cfg.phase_vocoder.pitch_shift_semitones,
                        cfg.phase_vocoder.preserve_formants,
                        cfg.phase_vocoder.fft_size,
                    );
                    self.fft_spectrum_db = compute_fft_spectrum_db(&out, 2, sr, 1024, 48)
                        .into_iter()
                        .map(|(_, db)| db)
                        .collect();
                    self.daw_status = format!(
                        "FFT 計測完了: 入力 {}f → 出力 {}f (Stretch {:.2}x / Pitch {:+.1}st / Sidechain GR {:.1}dB)",
                        n,
                        out.len() / 2,
                        cfg.phase_vocoder.time_stretch_ratio,
                        cfg.phase_vocoder.pitch_shift_semitones,
                        gr
                    );
                }
            });

            self.paint_eq_and_fft_canvas(ui, &cfg.eq8, sr);

            ui.horizontal_wrapped(|ui| {
                for (i, b) in cfg.eq8.bands.iter().enumerate() {
                    let lbl = format!("B{} {:.0}Hz", i + 1, b.freq_hz);
                    if ui
                        .selectable_label(self.selected_eq_band == i, lbl)
                        .clicked()
                    {
                        self.selected_eq_band = i;
                    }
                }
            });

            let bi = self.selected_eq_band.min(7);
            let band = &mut cfg.eq8.bands[bi];
            ui.horizontal_wrapped(|ui| {
                ui.checkbox(&mut band.enabled, format!("Band {} 有効", bi + 1));
                for &ft in EqFilterType::ALL {
                    if ui
                        .selectable_label(band.filter_type == ft, ft.label())
                        .clicked()
                    {
                        band.filter_type = ft;
                    }
                }
            });
            ui.horizontal(|ui| {
                ui.add(
                    egui::Slider::new(&mut band.freq_hz, 20.0..=20_000.0)
                        .logarithmic(true)
                        .suffix(" Hz")
                        .text("周波数"),
                );
                ui.add(egui::Slider::new(&mut band.gain_db, -24.0..=24.0).suffix(" dB").text("ゲイン"));
                ui.add(egui::Slider::new(&mut band.q, 0.2..=12.0).text("Q"));
            });
        });

        // --- 2. STFT Phase Vocoder ＆ サイドチェインコンプレッサー ---
        ui.group(|ui| {
            ui.horizontal_wrapped(|ui| {
                ui.checkbox(&mut cfg.phase_vocoder.enabled, "STFT Phase Vocoder 有効");
                ui.checkbox(
                    &mut cfg.phase_vocoder.preserve_formants,
                    "フォルマント保護（声質維持）",
                );
            });
            ui.horizontal(|ui| {
                ui.add(
                    egui::Slider::new(&mut cfg.phase_vocoder.time_stretch_ratio, 0.5..=2.0)
                        .suffix("x")
                        .text("タイムストレッチ"),
                );
                ui.add(
                    egui::Slider::new(&mut cfg.phase_vocoder.pitch_shift_semitones, -12.0..=12.0)
                        .suffix(" st")
                        .text("ピッチシフト"),
                );
            });
            ui.separator();
            ui.horizontal_wrapped(|ui| {
                ui.checkbox(
                    &mut cfg.sidechain_comp.enabled,
                    "サイドチェイン コンプレッサー有効",
                );
                ui.add(
                    egui::Slider::new(&mut cfg.sidechain_comp.threshold_db, -60.0..=0.0)
                        .suffix(" dB")
                        .text("閾値"),
                );
                ui.add(
                    egui::Slider::new(&mut cfg.sidechain_comp.ratio, 1.0..=20.0)
                        .suffix(":1")
                        .text("レシオ"),
                );
            });
        });

        if cfg != before {
            let mut g = session.lock().unwrap();
            let s = &mut *g;
            if s.bus
                .execute(
                    &mut s.project,
                    EditCommand::SetProDaw { pro_daw: cfg },
                    CommandSource::Gui,
                    Some("v120_pro_daw"),
                )
                .is_ok()
            {
                dirty = true;
            }
        }

        // --- 3. Pro Tools / Audition 互換 マルチトラック STEM WAV ＋ AAF マニフェスト書き出し ---
        if ui
            .button("📦 全トラック STEM WAV ＋ AAF (JSON/XML) マニフェスト一括書き出し")
            .clicked()
        {
            let res = {
                let g = session.lock().unwrap();
                let out_dir = g
                    .folder
                    .as_ref()
                    .map(|f| f.exports_dir().join("stems_aaf_v120"))
                    .unwrap_or_else(|| std::env::temp_dir().join("ve_stems_aaf_v120"));
                let ag = AudioGraph::new(sr);
                export_project_stems_and_aaf(&g.project, g.project.active_scene_id, &out_dir, &ag)
            };
            match res {
                Ok(r) => {
                    self.daw_status = format!(
                        "✅ STEM {} 本＋AAF JSON/XML 書き出し完了: {}",
                        r.stem_wav_paths.len(),
                        r.output_dir.display()
                    );
                }
                Err(e) => {
                    self.daw_status = format!("❌ STEM/AAF 書き出し失敗: {e}");
                }
            }
        }

        ui.label(RichText::new(&self.daw_status).weak());
        dirty
    }

    fn paint_eq_and_fft_canvas(
        &self,
        ui: &mut Ui,
        eq: &ve_core::ParametricEq8Config,
        sample_rate: u32,
    ) {
        let desired = Vec2::new(ui.available_width().clamp(260.0, 680.0), 132.0);
        let (rect, _resp) = ui.allocate_exact_size(desired, egui::Sense::hover());
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 4.0, Color32::from_rgb(14, 18, 24));

        let min_log = 20.0_f32.ln();
        let max_log = 20_000.0_f32.ln();
        let freq_to_x = |f: f32| -> f32 {
            let t =
                ((f.clamp(20.0, 20_000.0).ln() - min_log) / (max_log - min_log)).clamp(0.0, 1.0);
            rect.left() + t * rect.width()
        };
        let db_to_y = |db: f32| -> f32 {
            let t = ((db.clamp(-24.0, 24.0) + 24.0) / 48.0).clamp(0.0, 1.0);
            rect.bottom() - t * rect.height()
        };

        // 0 dB ライン & 周波数グリッド
        let y0 = db_to_y(0.0);
        painter.line_segment(
            [Pos2::new(rect.left(), y0), Pos2::new(rect.right(), y0)],
            Stroke::new(1.0, Color32::from_rgb(72, 82, 98)),
        );
        for &hz in &[50.0, 100.0, 250.0, 1000.0, 4000.0, 10_000.0] {
            let x = freq_to_x(hz);
            painter.line_segment(
                [Pos2::new(x, rect.top()), Pos2::new(x, rect.bottom())],
                Stroke::new(0.7, Color32::from_rgb(36, 44, 56)),
            );
        }

        // FFT スペクトラムバー
        if !self.fft_spectrum_db.is_empty() {
            let bw = rect.width() / self.fft_spectrum_db.len() as f32;
            for (i, &db) in self.fft_spectrum_db.iter().enumerate() {
                let norm = ((db + 84.0) / 84.0).clamp(0.0, 1.0);
                let h = norm * rect.height() * 0.85;
                let bar = Rect::from_min_size(
                    Pos2::new(rect.left() + i as f32 * bw, rect.bottom() - h),
                    Vec2::new((bw - 1.0).max(1.0), h),
                );
                painter.rect_filled(bar, 1.0, Color32::from_rgba_unmultiplied(65, 165, 245, 95));
            }
        }

        // 8-Band 合成周波数応答カーブ
        let freqs: Vec<f32> = (0..64)
            .map(|i| (min_log + (max_log - min_log) * (i as f32 / 63.0)).exp())
            .collect();
        let dbs = compute_eq_frequency_response_db(eq, sample_rate as f32, &freqs);
        let poly: Vec<Pos2> = freqs
            .iter()
            .zip(dbs.iter())
            .map(|(&f, &db)| Pos2::new(freq_to_x(f), db_to_y(db)))
            .collect();
        if poly.len() >= 2 {
            painter.add(egui::Shape::line(
                poly,
                Stroke::new(2.0, Color32::from_rgb(250, 200, 70)),
            ));
        }

        // 各バンドの制御点
        for (i, b) in eq.bands.iter().enumerate() {
            let pt = Pos2::new(freq_to_x(b.freq_hz), db_to_y(b.gain_db));
            let col = if i == self.selected_eq_band {
                Color32::WHITE
            } else if b.enabled {
                Color32::from_rgb(255, 165, 65)
            } else {
                Color32::from_rgb(90, 95, 110)
            };
            painter.circle_filled(pt, if i == self.selected_eq_band { 4.5 } else { 3.0 }, col);
        }
    }

    // =========================================================================
    // #68: 高度タイポグラフィ 2.0（縦書きルビ/縦中横/禁則・幾何学リピーター・3D ベベル）
    // =========================================================================
    pub fn ui_typography_v2_tab(
        &mut self,
        ui: &mut Ui,
        session: &SharedEditorSession,
        selected_item: Option<ItemId>,
    ) -> bool {
        let mut dirty = false;
        ui.heading("✒ 高度タイポグラフィ 2.0 ＆ モーショングラフィックス (#68)");

        // --- 1. 日本語縦書き完全組版（ルビ・縦中横・JIS 禁則・90° 約物回転） ---
        ui.group(|ui| {
            ui.strong("🇯🇵 日本語縦書き組版（<rb>漢字<rt>かんじ</rt></rb>・｜漢字《かんじ》・縦中横・JIS 禁則）");
            ui.text_edit_multiline(&mut self.vertical_text_input);
            ui.horizontal_wrapped(|ui| {
                ui.add(egui::Slider::new(&mut self.vertical_font_size, 18.0..=140.0).text("文字サイズ"));
                ui.checkbox(&mut self.vertical_cfg.tatechuyoko_enabled, "縦中横 (2桁数字)");
                ui.checkbox(&mut self.vertical_cfg.kinsoku_enabled, "JIS 禁則処理");
                ui.checkbox(&mut self.vertical_cfg.rotate_punctuation, "90° 約物回転");
            });
            ui.horizontal(|ui| {
                ui.add(
                    egui::Slider::new(&mut self.vertical_cfg.max_chars_per_column, 4..=32)
                        .text("1列最大文字数"),
                );
                ui.add(egui::Slider::new(&mut self.vertical_cfg.ruby_scale, 0.30..=0.65).text("ルビ比率"));
            });

            let (glyphs, tw, th) = layout_vertical_ruby_columns(
                &self.vertical_text_input,
                self.vertical_font_size,
                &self.vertical_cfg,
            );
            let ruby_cnt = glyphs.iter().filter(|g| g.is_ruby).count();
            let rot_cnt = glyphs.iter().filter(|g| g.rotate_90_cw).count();
            ui.weak(format!(
                "組版プレビュー: 総グリフ {} 個（ルビ {} 個 / 90°回転約物 {} 個）| 推定サイズ {:.0}×{:.0} px",
                glyphs.len(),
                ruby_cnt,
                rot_cnt,
                tw,
                th
            ));

            ui.horizontal_wrapped(|ui| {
                if ui.button("✍ 縦書きルビテキストをタイムラインへ配置").clicked() {
                    let mut g = session.lock().unwrap();
                    let (sw, sh) = g
                        .project
                        .active_scene()
                        .map(|s| (s.width as f32, s.height as f32))
                        .unwrap_or((1920.0, 1080.0));
                    let mut item = TimelineItem::new(
                        "縦書きルビタイトル",
                        RationalTime::ZERO,
                        RationalTime::from_seconds(5.0),
                        ItemKind::Text {
                            content: self.vertical_text_input.clone(),
                            font_family: "sans-serif".into(),
                            font_size: self.vertical_font_size,
                            color: RgbaColor::WHITE,
                            animator: TextAnimator::default(),
                        },
                    );
                    item.transform.x = sw * 0.72;
                    item.transform.y = sh * 0.5;
                    item.vertical_typography = self.vertical_cfg.clone();
                    item.vertical_typography.enabled = true;
                    let s = &mut *g;
                    if s.bus
                        .execute(
                            &mut s.project,
                            EditCommand::AddObject {
                                layer_index: 0,
                                item,
                            },
                            CommandSource::Gui,
                            None,
                        )
                        .is_ok()
                    {
                        self.typo_status = "✅ 縦書きルビテキストを配置しました".into();
                        dirty = true;
                    }
                }
                if let Some(sel_id) = selected_item
                    && ui.button("🔄 選択中アイテムへ縦書き設定を適用").clicked()
                {
                    let mut cfg_on = self.vertical_cfg.clone();
                    cfg_on.enabled = true;
                    let mut g = session.lock().unwrap();
                    let s = &mut *g;
                    if s.bus
                        .execute(
                            &mut s.project,
                            EditCommand::SetVerticalTypography {
                                item_id: sel_id,
                                vertical_typography: cfg_on,
                            },
                            CommandSource::Gui,
                            None,
                        )
                        .is_ok()
                    {
                        self.typo_status = "✅ 選択アイテムへ縦書き設定を適用しました".into();
                        dirty = true;
                    }
                }
            });
        });

        // --- 2. VectorShape プロシージャル幾何学リピーター ---
        ui.group(|ui| {
            ui.strong(
                "✳ VectorShape プロシージャル幾何学リピーター（Linear / Radial / Grid / Spiral）",
            );
            ui.horizontal_wrapped(|ui| {
                for &pat in RepeaterPattern::ALL {
                    if ui
                        .selectable_label(self.repeater_cfg.pattern == pat, pat.display_name())
                        .clicked()
                    {
                        self.repeater_cfg.pattern = pat;
                    }
                }
            });
            ui.horizontal(|ui| {
                ui.add(egui::Slider::new(&mut self.repeater_cfg.copies, 1..=32).text("コピー数"));
                ui.add(
                    egui::Slider::new(&mut self.repeater_cfg.radius_px, 12.0..=320.0)
                        .text("半径 px"),
                );
                ui.add(
                    egui::Slider::new(&mut self.repeater_cfg.delay_sec_per_copy, 0.0..=0.5)
                        .suffix("s")
                        .text("遅延アニメ"),
                );
            });
            ui.horizontal(|ui| {
                ui.add(
                    egui::Slider::new(&mut self.repeater_cfg.rotation_step_deg, -90.0..=90.0)
                        .suffix("°")
                        .text("回転増分"),
                );
                ui.add(
                    egui::Slider::new(&mut self.repeater_cfg.scale_decay, 0.7..=1.15)
                        .text("スケール減衰"),
                );
                ui.add(
                    egui::Slider::new(&mut self.repeater_cfg.opacity_decay, 0.6..=1.0)
                        .text("不透明度減衰"),
                );
            });
            let inst_cnt = evaluate_shape_repeater_instances(&self.repeater_cfg, 2.0).len();
            ui.horizontal_wrapped(|ui| {
                if ui
                    .button(format!(
                        "✳ 幾何学リピーター図形を配置 ({inst_cnt} インスタンス)"
                    ))
                    .clicked()
                {
                    let mut g = session.lock().unwrap();
                    let (sw, sh) = g
                        .project
                        .active_scene()
                        .map(|s| (s.width as f32, s.height as f32))
                        .unwrap_or((1920.0, 1080.0));
                    let mut item = TimelineItem::new(
                        "幾何学リピーター",
                        RationalTime::ZERO,
                        RationalTime::from_seconds(5.0),
                        ItemKind::VectorShape {
                            config: VectorShapeConfig {
                                width: 64.0,
                                height: 64.0,
                                fill: VectorFillMode::Solid(RgbaColor {
                                    r: 0.25,
                                    g: 0.85,
                                    b: 0.96,
                                    a: 1.0,
                                }),
                                ..VectorShapeConfig::default()
                            },
                        },
                    );
                    item.transform.x = sw * 0.5;
                    item.transform.y = sh * 0.5;
                    item.shape_repeater = self.repeater_cfg.clone();
                    item.shape_repeater.enabled = true;
                    let s = &mut *g;
                    if s.bus
                        .execute(
                            &mut s.project,
                            EditCommand::AddObject {
                                layer_index: 0,
                                item,
                            },
                            CommandSource::Gui,
                            None,
                        )
                        .is_ok()
                    {
                        self.typo_status = "✅ 幾何学リピーター図形を配置しました".into();
                        dirty = true;
                    }
                }
                if let Some(sel_id) = selected_item
                    && ui.button("🔄 選択シェイプへリピーター適用").clicked()
                {
                    let mut rep_on = self.repeater_cfg.clone();
                    rep_on.enabled = true;
                    let mut g = session.lock().unwrap();
                    let s = &mut *g;
                    if s.bus
                        .execute(
                            &mut s.project,
                            EditCommand::SetShapeRepeater {
                                item_id: sel_id,
                                shape_repeater: rep_on,
                            },
                            CommandSource::Gui,
                            None,
                        )
                        .is_ok()
                    {
                        self.typo_status = "✅ 選択アイテムへリピーターを適用しました".into();
                        dirty = true;
                    }
                }
            });
        });

        // --- 3. 3D 面取り（ベベル）押し出しテキスト ---
        ui.group(|ui| {
            ui.strong("🧊 3D ベベル（面取り）押し出しテキスト（Mesh3D PBR）");
            ui.horizontal(|ui| {
                ui.label("3D 文字列:");
                ui.text_edit_singleline(&mut self.bevel_3d_text);
            });
            ui.horizontal(|ui| {
                ui.add(
                    egui::Slider::new(&mut self.bevel_extrude_depth, 0.08..=1.5)
                        .text("押し出し深さ"),
                );
                ui.add(egui::Slider::new(&mut self.bevel_size, 0.0..=0.3).text("ベベル面取り"));
                ui.add(egui::Slider::new(&mut self.bevel_segments, 1..=4).text("分割数"));
            });
            let preview_mesh = build_beveled_3d_text_mesh(
                &self.bevel_3d_text,
                self.bevel_extrude_depth,
                self.bevel_size,
                self.bevel_segments,
            );
            ui.horizontal(|ui| {
                if ui.button("🧊 3D ベベル文字をタイムラインへ配置").clicked() {
                    let mut g = session.lock().unwrap();
                    let (sw, sh) = g
                        .project
                        .active_scene()
                        .map(|s| (s.width as f32, s.height as f32))
                        .unwrap_or((1920.0, 1080.0));
                    let mut item = TimelineItem::new(
                        format!("3Dベベル: {}", self.bevel_3d_text),
                        RationalTime::ZERO,
                        RationalTime::from_seconds(5.0),
                        ItemKind::Mesh3D {
                            config: Mesh3DConfig {
                                preset: Mesh3DPreset::ExtrudedText,
                                text_content: self.bevel_3d_text.clone(),
                                extrude_depth: self.bevel_extrude_depth,
                                bevel_size: self.bevel_size,
                                bevel_segments: self.bevel_segments,
                                width: 480.0,
                                height: 220.0,
                                ..Mesh3DConfig::default()
                            },
                        },
                    );
                    item.transform.x = sw * 0.5;
                    item.transform.y = sh * 0.5;
                    let s = &mut *g;
                    if s.bus
                        .execute(
                            &mut s.project,
                            EditCommand::AddObject {
                                layer_index: 0,
                                item,
                            },
                            CommandSource::Gui,
                            None,
                        )
                        .is_ok()
                    {
                        self.typo_status = format!(
                            "✅ 3D ベベル文字を配置しました（{} 頂点 / {} 三角形）",
                            preview_mesh.vertices.len(),
                            preview_mesh.indices.len() / 3
                        );
                        dirty = true;
                    }
                }
                ui.weak(format!(
                    "{} 頂点 / {} 三角形",
                    preview_mesh.vertices.len(),
                    preview_mesh.indices.len() / 3
                ));
            });
        });

        ui.label(RichText::new(&self.typo_status).weak());
        dirty
    }
}

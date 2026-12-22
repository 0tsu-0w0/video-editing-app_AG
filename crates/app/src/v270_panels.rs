//! v27.0「Finishing VFX, Pro Mastering, Auto Lip-Sync & Interactive Chapters」（#125〜#128）Studio Hub パネル
//!
//! - **#125** `ui_lens_distortion_tab`: Brown-Conrady レンズ歪み補正＆アナモルフィック光学（25th WGSL）
//! - **#126** `ui_mastering_dynamics_tab`: 3 バンド・マスタリングコンプ＆True-Peak リミッタ (ITU-R BS.1770-4)
//! - **#127** `ui_auto_lipsync_tab`: 自動リップシンク音素タイムライン＆Viseme キーフレーム (JA/EN)
//! - **#128** `ui_interactive_chapters_tab`: インタラクティブ動画チャプター一括オーサリング (4 形式)

use eframe::egui;
use ve_core::{
    AnamorphicDesqueeze, ChapterExportFormat, CommandSource, EditCommand, LensCalibrationPreset,
    LipSyncLanguage, MasteringTargetStandard, author_interactive_chapters,
    evaluate_lens_calibration_roundtrip, extract_viseme_timeline_from_scene,
    process_multiband_and_true_peak_limiter, synthesize_mastering_probe_signal,
};
use ve_mcp::SharedEditorSession;
use ve_render::{LENS_DISTORTION_V270_WGSL, validate_all_builtin_wgsl_shaders, validate_wgsl};

fn exec_gui(session: &SharedEditorSession, cmd: EditCommand, coalesce: Option<&str>) -> bool {
    let Ok(mut guard) = session.lock() else {
        return false;
    };
    let s = &mut *guard;
    s.bus
        .execute(&mut s.project, cmd, CommandSource::Gui, coalesce)
        .is_ok()
}

/// v27.0 #125〜#128 スタジオパネル状態
pub struct V270PanelsState {
    pub lens_status: String,
    pub mastering_status: String,
    pub lipsync_status: String,
    pub lipsync_preview: String,
    pub chapters_status: String,
    pub chapters_preview: String,
}

impl Default for V270PanelsState {
    fn default() -> Self {
        Self {
            lens_status: "Brown-Conrady レンズ歪み＆アナモルフィック光学（第 25 WGSL）待機中"
                .into(),
            mastering_status: "3 バンド・マスタリング＆4x True-Peak リミッタ (BS.1770-4) 待機中"
                .into(),
            lipsync_status: "JA/EN 自動リップシンク音素＆Viseme タイムライン 待機中".into(),
            lipsync_preview: String::new(),
            chapters_status: "YouTube / WebVTT / FFMETADATA1 / Podcast JSON v1.2 待機中".into(),
            chapters_preview: String::new(),
        }
    }
}

impl V270PanelsState {
    /// #125: Brown-Conrady レンズ歪み補正＆アナモルフィック光学（第 25 WGSL）タブ（VFX & Motion Hub）
    pub fn ui_lens_distortion_tab(
        &mut self,
        ui: &mut egui::Ui,
        session: &SharedEditorSession,
    ) -> bool {
        let mut changed = false;
        let (mut cfg, w, h) = match session.lock() {
            Ok(g) => g
                .project
                .active_scene()
                .map(|s| (s.lens_distortion.clone(), s.width, s.height))
                .unwrap_or_else(|| (Default::default(), 1280, 720)),
            Err(_) => return false,
        };

        ui.heading(
            "🔭 レンズ歪み補正 ＆ アナモルフィック光学キャリブレーション（第 25 WGSL）(#125)",
        );
        ui.label("Brown-Conrady 放射/接線歪み (k1/k2/k3/p1/p2)・アナモルフィックデスクイーズ・R/B 色収差補正と逆歪み (Redistort) を制御します。");
        ui.separator();

        let mut dirty = false;
        dirty |= ui
            .checkbox(
                &mut cfg.enabled,
                "レンズ歪み＆アナモルフィック補正パスを有効化（第 25 WGSL）",
            )
            .changed();
        dirty |= ui
            .checkbox(
                &mut cfg.inverse_redistort,
                "逆歪みモード (CG 合成用 Redistort)",
            )
            .changed();
        dirty |= ui
            .checkbox(
                &mut cfg.show_calibration_grid,
                "キャリブレーション格子オーバーレイを表示",
            )
            .changed();

        ui.horizontal_wrapped(|ui| {
            ui.label("レンズプリセット:");
            for preset in [
                LensCalibrationPreset::Wide24mm,
                LensCalibrationPreset::AnamorphicCinema,
                LensCalibrationPreset::ActionCamFisheye,
                LensCalibrationPreset::Telephoto85mm,
            ] {
                if ui
                    .selectable_label(cfg.preset == preset, preset.label())
                    .clicked()
                {
                    preset.apply_to(&mut cfg);
                    dirty = true;
                }
            }
        });

        ui.horizontal_wrapped(|ui| {
            ui.label("アナモルフィック比:");
            for desq in [
                AnamorphicDesqueeze::None1x,
                AnamorphicDesqueeze::Anamorphic133x,
                AnamorphicDesqueeze::Anamorphic150x,
                AnamorphicDesqueeze::Anamorphic180x,
                AnamorphicDesqueeze::Anamorphic200x,
            ] {
                if ui
                    .selectable_label(cfg.desqueeze == desq, desq.label())
                    .clicked()
                {
                    cfg.desqueeze = desq;
                    dirty = true;
                }
            }
        });

        dirty |= ui
            .add(egui::Slider::new(&mut cfg.k1, -0.6..=0.6).text("放射歪み k1 (樽型-/糸巻+)"))
            .changed();
        dirty |= ui
            .add(egui::Slider::new(&mut cfg.k2, -0.3..=0.3).text("放射歪み k2"))
            .changed();
        dirty |= ui
            .add(
                egui::Slider::new(&mut cfg.chromatic_aberration_rb, -0.02..=0.02)
                    .text("R/B 色収差補正"),
            )
            .changed();
        dirty |= ui
            .add(egui::Slider::new(&mut cfg.scale_compensation, 0.8..=1.35).text("スケール補正"))
            .changed();

        if dirty
            && exec_gui(
                session,
                EditCommand::SetLensDistortion {
                    lens_distortion: cfg.sanitized(),
                },
                Some("v270_lens_distortion"),
            )
        {
            changed = true;
        }

        if ui
            .button("🔍 9×9 サブピクセル往復精度 ＆ 全 25 WGSL Naga 検証")
            .clicked()
        {
            let rep = evaluate_lens_calibration_roundtrip(&cfg, w, h);
            let s25_ok = validate_wgsl(LENS_DISTORTION_V270_WGSL).is_ok();
            let all = validate_all_builtin_wgsl_shaders();
            let valid_n = all.iter().filter(|c| c.valid).count();
            self.lens_status = format!(
                "9×9 検証 {} | 最大変位 {:.1}px | 往復残差 {:.4}px | 実効比 {:.2}:1 | 第25 WGSL={} | 全WGSL {}/{}",
                if rep.roundtrip_subpixel_pass {
                    "PASS"
                } else {
                    "WARN"
                },
                rep.max_corner_displacement_px,
                rep.roundtrip_max_residual_px,
                rep.effective_aspect_ratio,
                if s25_ok { "PASS" } else { "ERR" },
                valid_n,
                all.len(),
            );
        }
        ui.label(&self.lens_status);
        changed
    }

    /// #126: 3 バンド・マスタリングコンプ＆True-Peak リミッタタブ（Audio Hub）
    pub fn ui_mastering_dynamics_tab(
        &mut self,
        ui: &mut egui::Ui,
        session: &SharedEditorSession,
    ) -> bool {
        let mut changed = false;
        let mut cfg = match session.lock() {
            Ok(g) => g
                .project
                .active_scene()
                .map(|s| s.mastering_dynamics.clone())
                .unwrap_or_default(),
            Err(_) => return false,
        };

        ui.heading("🎚 プロ・マスタリング 3バンドコンプ ＆ True-Peak リミッタ (#126)");
        ui.label("Linkwitz-Riley 3 バンド分割＋4x オーバーサンプリング True-Peak ブリックウォールリミッタ (ITU-R BS.1770-4)。");
        ui.separator();

        let mut dirty = false;
        dirty |= ui
            .checkbox(
                &mut cfg.enabled,
                "マスタリング・マルチバンド＆リミッタを有効化",
            )
            .changed();
        dirty |= ui
            .checkbox(
                &mut cfg.show_meter_hud,
                "プレビュー右上に GR & dBTP メーター HUD 表示",
            )
            .changed();

        ui.horizontal_wrapped(|ui| {
            ui.label("ターゲット規格:");
            for std_mode in [
                MasteringTargetStandard::BroadcastEbuR128,
                MasteringTargetStandard::YouTubeStreaming,
                MasteringTargetStandard::CinemaAtmos,
                MasteringTargetStandard::PodcastVoice,
                MasteringTargetStandard::ClubLoud,
            ] {
                if ui
                    .selectable_label(cfg.standard == std_mode, std_mode.label())
                    .clicked()
                {
                    cfg.standard = std_mode;
                    cfg.true_peak_ceiling_dbtp = std_mode.default_ceiling_dbtp();
                    dirty = true;
                }
            }
        });

        dirty |= ui
            .add(
                egui::Slider::new(&mut cfg.true_peak_ceiling_dbtp, -3.0..=-0.1)
                    .text("True-Peak 天井 (dBTP)"),
            )
            .changed();
        dirty |= ui
            .add(
                egui::Slider::new(&mut cfg.low_crossover_hz, 80.0..=500.0)
                    .text("Low/Mid クロスオーバー (Hz)"),
            )
            .changed();
        dirty |= ui
            .add(
                egui::Slider::new(&mut cfg.high_crossover_hz, 1600.0..=8000.0)
                    .text("Mid/High クロスオーバー (Hz)"),
            )
            .changed();

        ui.collapsing("Low / Mid / High 各バンド詳細", |ui| {
            dirty |= ui
                .add(
                    egui::Slider::new(&mut cfg.low_band.threshold_db, -36.0..=0.0)
                        .text("Low Threshold (dB)"),
                )
                .changed();
            dirty |= ui
                .add(
                    egui::Slider::new(&mut cfg.mid_band.threshold_db, -36.0..=0.0)
                        .text("Mid Threshold (dB)"),
                )
                .changed();
            dirty |= ui
                .add(
                    egui::Slider::new(&mut cfg.high_band.threshold_db, -36.0..=0.0)
                        .text("High Threshold (dB)"),
                )
                .changed();
        });

        if dirty
            && exec_gui(
                session,
                EditCommand::SetMasteringDynamics {
                    mastering_dynamics: cfg.sanitized(),
                },
                Some("v270_mastering_dynamics"),
            )
        {
            changed = true;
        }

        if ui
            .button("📊 4x True-Peak ＆ 3バンド GR マスタリング診断を実行")
            .clicked()
        {
            let probe = synthesize_mastering_probe_signal(48_000, 0.35);
            let (_, rep) = process_multiband_and_true_peak_limiter(&probe, 48_000, &cfg);
            self.mastering_status = format!(
                "{} | 入力 {:.1}→出力 {:.1} LUFS | True-Peak {:.2} dBTP (上限 {:.1}) | GR L:{:.1}/M:{:.1}/H:{:.1}/Lim:{:.1} dB",
                if rep.true_peak_compliant {
                    "✅ COMPLIANT"
                } else {
                    "⚠ OVER"
                },
                rep.input_lufs,
                rep.output_lufs,
                rep.output_true_peak_dbtp,
                rep.ceiling_dbtp,
                rep.low_max_gr_db,
                rep.mid_max_gr_db,
                rep.high_max_gr_db,
                rep.limiter_max_gr_db,
            );
        }
        ui.label(&self.mastering_status);
        changed
    }

    /// #127: 自動リップシンク音素タイムライン＆Viseme タブ（AI & Collab Hub）
    pub fn ui_auto_lipsync_tab(
        &mut self,
        ui: &mut egui::Ui,
        session: &SharedEditorSession,
    ) -> bool {
        let mut changed = false;
        let mut cfg = match session.lock() {
            Ok(g) => g
                .project
                .active_scene()
                .map(|s| s.auto_lipsync.clone())
                .unwrap_or_default(),
            Err(_) => return false,
        };

        ui.heading("👄 自動リップシンク音素タイムライン ＆ Viseme (JA/EN) (#127)");
        ui.label("シーン内の字幕（ひらがな・カタカナ・漢字・英語）から 7 クラス Viseme と共調音平滑化カーブを自動生成します。");
        ui.separator();

        let mut dirty = false;
        dirty |= ui
            .checkbox(&mut cfg.enabled, "自動リップシンク音素駆動を有効化")
            .changed();
        dirty |= ui
            .checkbox(
                &mut cfg.show_viseme_hud,
                "プレビュー左下にライブ Viseme 口形 HUD 表示",
            )
            .changed();

        ui.horizontal_wrapped(|ui| {
            ui.label("言語解析:");
            for lang in [
                LipSyncLanguage::Auto,
                LipSyncLanguage::Japanese,
                LipSyncLanguage::English,
            ] {
                if ui
                    .selectable_label(cfg.language == lang, lang.label())
                    .clicked()
                {
                    cfg.language = lang;
                    dirty = true;
                }
            }
        });

        ui.horizontal(|ui| {
            ui.label("ターゲット名:");
            if ui.text_edit_singleline(&mut cfg.target_item_name).changed() {
                dirty = true;
            }
        });
        dirty |= ui
            .add(egui::Slider::new(&mut cfg.jaw_gain, 0.2..=2.0).text("顎開口ゲイン"))
            .changed();
        dirty |= ui
            .add(egui::Slider::new(&mut cfg.coarticulation_blend, 0.0..=0.6).text("共調音平滑化"))
            .changed();

        if dirty
            && exec_gui(
                session,
                EditCommand::SetAutoLipSync {
                    auto_lipsync: cfg.sanitized(),
                },
                Some("v270_auto_lipsync"),
            )
        {
            changed = true;
        }

        if ui
            .button("🎙 シーン字幕から Viseme タイムラインを解析生成")
            .clicked()
            && let Ok(g) = session.lock()
            && let Some(scene) = g.project.active_scene()
        {
            let rep = extract_viseme_timeline_from_scene(scene, &cfg);
            let hist: String = rep
                .viseme_histogram
                .iter()
                .map(|(k, v)| format!("{k}:{v}"))
                .collect::<Vec<_>>()
                .join("  ");
            self.lipsync_status = format!(
                "字幕 {} 件 → Viseme {} キー (発話 {:.2}s) | 分布: {}",
                rep.source_subtitle_count, rep.total_visemes, rep.total_speaking_sec, hist
            );
            self.lipsync_preview = rep
                .samples
                .iter()
                .take(16)
                .map(|s| {
                    format!(
                        "{:5.2}s [{}] open={:.2} jaw={:4.1}° ({})",
                        s.time_sec,
                        s.viseme.code(),
                        s.mouth_open,
                        s.jaw_rotation_deg,
                        s.source_token
                    )
                })
                .collect::<Vec<_>>()
                .join("\n");
        }
        ui.label(&self.lipsync_status);
        if !self.lipsync_preview.is_empty() {
            egui::ScrollArea::vertical()
                .max_height(130.0)
                .show(ui, |ui| {
                    ui.monospace(&self.lipsync_preview);
                });
        }
        changed
    }

    /// #128: インタラクティブ動画チャプター一括オーサリングタブ（Deliver Hub）
    pub fn ui_interactive_chapters_tab(
        &mut self,
        ui: &mut egui::Ui,
        session: &SharedEditorSession,
    ) -> bool {
        let mut changed = false;
        let mut cfg = match session.lock() {
            Ok(g) => g
                .project
                .active_scene()
                .map(|s| s.interactive_chapters.clone())
                .unwrap_or_default(),
            Err(_) => return false,
        };

        ui.heading("📑 インタラクティブ動画チャプター一括オーサリング (#128)");
        ui.label("タイムラインマーカーから YouTube・WebVTT (.vtt)・FFmpeg FFMETADATA1・Podcast JSON v1.2 を一括生成＆往復検証します。");
        ui.separator();

        let mut dirty = false;
        dirty |= ui
            .checkbox(&mut cfg.enabled, "チャプターオーサリングを有効化")
            .changed();
        dirty |= ui
            .checkbox(
                &mut cfg.auto_from_markers,
                "タイムラインマーカーから自動抽出",
            )
            .changed();
        dirty |= ui
            .checkbox(
                &mut cfg.include_cta_links,
                "Podcast JSON へ CTA リンクを含める",
            )
            .changed();
        dirty |= ui
            .checkbox(
                &mut cfg.show_chapter_hud,
                "プレビュー下部にチャプター進行バー HUD 表示",
            )
            .changed();

        ui.horizontal_wrapped(|ui| {
            ui.label("プレビュー形式:");
            for fmt in [
                ChapterExportFormat::AllFormats,
                ChapterExportFormat::YouTubeDescription,
                ChapterExportFormat::WebVtt,
                ChapterExportFormat::FfmpegMetadata,
                ChapterExportFormat::PodcastJsonV12,
            ] {
                if ui
                    .selectable_label(cfg.format == fmt, fmt.label())
                    .clicked()
                {
                    cfg.format = fmt;
                    dirty = true;
                }
            }
        });

        if dirty
            && exec_gui(
                session,
                EditCommand::SetInteractiveChapters {
                    interactive_chapters: cfg.sanitized(),
                },
                Some("v270_interactive_chapters"),
            )
        {
            changed = true;
        }

        if ui
            .button("📦 4 フォーマット一括生成 ＆ WebVTT 往復検証")
            .clicked()
            && let Ok(g) = session.lock()
            && let Some(scene) = g.project.active_scene()
        {
            let rep = author_interactive_chapters(scene, &cfg);
            self.chapters_status = format!(
                "{} チャプター生成 (総尺 {:.1}s) | WebVTT 往復検証: {} ({} 件一致)",
                rep.chapter_count,
                rep.total_duration_sec,
                if rep.webvtt_roundtrip_ok {
                    "✅ PASS"
                } else {
                    "⚠ MISMATCH"
                },
                rep.webvtt_roundtrip_count
            );
            self.chapters_preview = match cfg.format {
                ChapterExportFormat::YouTubeDescription => rep.youtube_description,
                ChapterExportFormat::WebVtt => rep.webvtt_chapters,
                ChapterExportFormat::FfmpegMetadata => rep.ffmetadata1,
                ChapterExportFormat::PodcastJsonV12 => rep.podcast_json_v12,
                ChapterExportFormat::AllFormats => format!(
                    "--- YouTube ---\n{}\n--- WebVTT ---\n{}\n--- FFMETADATA1 ---\n{}\n--- Podcast JSON v1.2 ---\n{}",
                    rep.youtube_description,
                    rep.webvtt_chapters,
                    rep.ffmetadata1,
                    rep.podcast_json_v12
                ),
            };
        }
        ui.label(&self.chapters_status);
        if !self.chapters_preview.is_empty() {
            egui::ScrollArea::vertical()
                .max_height(180.0)
                .show(ui, |ui| {
                    ui.monospace(&self.chapters_preview);
                });
        }
        changed
    }
}

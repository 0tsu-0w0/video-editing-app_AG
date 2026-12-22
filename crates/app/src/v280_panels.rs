//! v28.0「Cinema Denoise, 3D Projection, Speech Enhancer & Supplemental IMF」（#129〜#132）Studio Hub パネル
//!
//! - **#129** `ui_temporal_denoise_tab`: 時間軸 NLM/ウェーブレットデノイズ＆フィルムデグレイン（26th WGSL）
//! - **#130** `ui_camera_projection_tab`: 3D カメラプロジェクション＆マットペインティング多層パララックス合成
//! - **#131** `ui_speech_enhancer_tab`: 対話・ナレーション自動ノイズ除去＆デエッサー／デリバーブ
//! - **#132** `ui_supplemental_imf_tab`: IMF/CPL 差分パッケージング（Supplemental IMP / ST 2067-2）

use eframe::egui;
use ve_core::{
    CommandSource, DenoiseProfile, EditCommand, ImfApplicationProfile, ProjectionSurfaceKind,
    SpeechEnhancePreset, build_supplemental_imp_manifest, evaluate_camera_projection_parallax,
    evaluate_temporal_denoise_report, process_spectral_speech_enhancer,
    synthesize_speech_probe_signal,
};
use ve_mcp::SharedEditorSession;
use ve_render::{TEMPORAL_DENOISE_V280_WGSL, validate_all_builtin_wgsl_shaders, validate_wgsl};

fn exec_gui(session: &SharedEditorSession, cmd: EditCommand, coalesce: Option<&str>) -> bool {
    let Ok(mut guard) = session.lock() else {
        return false;
    };
    let s = &mut *guard;
    s.bus
        .execute(&mut s.project, cmd, CommandSource::Gui, coalesce)
        .is_ok()
}

/// v28.0 #129〜#132 スタジオパネル状態
pub struct V280PanelsState {
    pub denoise_status: String,
    pub projection_status: String,
    pub speech_status: String,
    pub imf_status: String,
    pub imf_xml_preview: String,
}

impl Default for V280PanelsState {
    fn default() -> Self {
        Self {
            denoise_status: "時間軸 NLM/ウェーブレットデノイズ（第 26 WGSL）待機中".into(),
            projection_status: "3D カメラプロジェクション＆多層パララックス 待機中".into(),
            speech_status: "対話ノイズ除去＆デエッサー／デリバーブ 待機中".into(),
            imf_status: "SMPTE ST 2067-2 Supplemental IMP 差分パッケージ 待機中".into(),
            imf_xml_preview: String::new(),
        }
    }
}

impl V280PanelsState {
    /// #129: 時間軸デノイズ＆フィルムデグレイン（第 26 WGSL）タブ（VFX & Motion Hub）
    pub fn ui_temporal_denoise_tab(
        &mut self,
        ui: &mut egui::Ui,
        session: &SharedEditorSession,
    ) -> bool {
        let mut changed = false;
        let (mut cfg, w, h) = match session.lock() {
            Ok(g) => g
                .project
                .active_scene()
                .map(|s| (s.temporal_denoise.clone(), s.width, s.height))
                .unwrap_or_else(|| (Default::default(), 1280, 720)),
            Err(_) => return false,
        };

        ui.heading(
            "🧼 時間軸 NLM/ウェーブレットデノイズ ＆ フィルムデグレイン（第 26 WGSL）(#129)",
        );
        ui.label("輝度/色差の独立ノイズ除去・エッジ保存バイラテラル・高周波ディテール復元・35mm デグレインを制御します。");
        ui.separator();

        let mut dirty = false;
        dirty |= ui
            .checkbox(
                &mut cfg.enabled,
                "時間軸デノイズ＆デグレインパスを有効化（第 26 WGSL）",
            )
            .changed();
        dirty |= ui
            .checkbox(
                &mut cfg.show_split_hud,
                "プレビュー中央スプリット比較ライン表示",
            )
            .changed();

        ui.horizontal_wrapped(|ui| {
            ui.label("プロファイル:");
            for prof in [
                DenoiseProfile::Iso800Clean,
                DenoiseProfile::LowLightIso6400,
                DenoiseProfile::FilmDegrain35mm,
                DenoiseProfile::AnimationClean,
            ] {
                if ui
                    .selectable_label(cfg.profile == prof, prof.label())
                    .clicked()
                {
                    prof.apply_to(&mut cfg);
                    dirty = true;
                }
            }
        });

        dirty |= ui
            .add(egui::Slider::new(&mut cfg.luma_strength, 0.0..=1.0).text("輝度デノイズ強度"))
            .changed();
        dirty |= ui
            .add(egui::Slider::new(&mut cfg.chroma_strength, 0.0..=1.0).text("色差デノイズ強度"))
            .changed();
        dirty |= ui
            .add(egui::Slider::new(&mut cfg.temporal_radius, 1..=6).text("時間軸参照半径 (frames)"))
            .changed();
        dirty |= ui
            .add(egui::Slider::new(&mut cfg.edge_preserve_sigma, 0.02..=0.5).text("エッジ保存 σ"))
            .changed();
        dirty |= ui
            .add(egui::Slider::new(&mut cfg.detail_recovery, 0.0..=1.0).text("ディテール復元"))
            .changed();
        dirty |= ui
            .add(egui::Slider::new(&mut cfg.degrain_amount, 0.0..=1.0).text("フィルムデグレイン量"))
            .changed();

        if dirty
            && exec_gui(
                session,
                EditCommand::SetTemporalDenoise {
                    temporal_denoise: cfg.sanitized(),
                },
                Some("v280_temporal_denoise"),
            )
        {
            changed = true;
        }

        if ui
            .button("🔍 MAD ノイズ推定ベンチ ＆ 全 26 WGSL Naga 検証")
            .clicked()
        {
            let rep = evaluate_temporal_denoise_report(&cfg, w, h);
            let s26_ok = validate_wgsl(TEMPORAL_DENOISE_V280_WGSL).is_ok();
            let all = validate_all_builtin_wgsl_shaders();
            let valid_n = all.iter().filter(|c| c.valid).count();
            self.denoise_status = format!(
                "ノイズ削減 {:.1}% (σ {:.4}→{:.4}) | PSNR +{:.1}dB | {} タップ | 第26 WGSL={} | 全WGSL {}/{}",
                rep.noise_reduction_pct,
                rep.input_noise_sigma,
                rep.output_noise_sigma,
                rep.estimated_psnr_gain_db,
                rep.temporal_taps,
                if s26_ok { "PASS" } else { "ERR" },
                valid_n,
                all.len(),
            );
        }
        ui.label(&self.denoise_status);
        changed
    }

    /// #130: 3D カメラプロジェクション＆マットペインティング多層パララックスタブ（VFX & Motion Hub）
    pub fn ui_camera_projection_tab(
        &mut self,
        ui: &mut egui::Ui,
        session: &SharedEditorSession,
    ) -> bool {
        let mut changed = false;
        let (mut cfg, w, h) = match session.lock() {
            Ok(g) => g
                .project
                .active_scene()
                .map(|s| (s.camera_projection.clone(), s.width, s.height))
                .unwrap_or_else(|| (Default::default(), 1280, 720)),
            Err(_) => return false,
        };

        ui.heading("🎥 3D カメラプロジェクション ＆ マットペインティング・パララックス (#130)");
        ui.label("2D 静止画・マット背景へ仮想 3D カメラ投影（平面・曲面サイクロラマ・部屋角・多層 2.5D）と視差ドリーを与えます。");
        ui.separator();

        let mut dirty = false;
        dirty |= ui
            .checkbox(
                &mut cfg.enabled,
                "3D カメラプロジェクション＆視差合成を有効化",
            )
            .changed();
        dirty |= ui
            .checkbox(
                &mut cfg.show_frustum_hud,
                "プレビュー四隅に視野錐台ガイド表示",
            )
            .changed();

        ui.horizontal_wrapped(|ui| {
            ui.label("投影ジオメトリ:");
            for surf in [
                ProjectionSurfaceKind::MultiPlaneLayers,
                ProjectionSurfaceKind::FlatBackdrop,
                ProjectionSurfaceKind::CurvedCyclorama,
                ProjectionSurfaceKind::BoxRoomCorner,
            ] {
                if ui
                    .selectable_label(cfg.surface == surf, surf.label())
                    .clicked()
                {
                    cfg.surface = surf;
                    dirty = true;
                }
            }
        });

        dirty |= ui
            .add(egui::Slider::new(&mut cfg.fov_deg, 20.0..=110.0).text("水平視野角 FOV (°)"))
            .changed();
        dirty |= ui
            .add(egui::Slider::new(&mut cfg.camera_pan_deg, -35.0..=35.0).text("カメラパン (°)"))
            .changed();
        dirty |= ui
            .add(egui::Slider::new(&mut cfg.camera_tilt_deg, -25.0..=25.0).text("カメラチルト (°)"))
            .changed();
        dirty |= ui
            .add(egui::Slider::new(&mut cfg.camera_dolly, -0.5..=0.5).text("ドリー前後"))
            .changed();
        dirty |= ui
            .add(
                egui::Slider::new(&mut cfg.parallax_depth_layers, 2..=8).text("深度レイヤー分割数"),
            )
            .changed();
        dirty |= ui
            .add(egui::Slider::new(&mut cfg.depth_falloff, 0.0..=2.0).text("視差強度"))
            .changed();

        if dirty
            && exec_gui(
                session,
                EditCommand::SetCameraProjection {
                    camera_projection: cfg.sanitized(),
                },
                Some("v280_camera_projection"),
            )
        {
            changed = true;
        }

        if ui
            .button("📐 視野錐台 ＆ 推奨オーバースキャン診断")
            .clicked()
        {
            let rep = evaluate_camera_projection_parallax(&cfg, w, h);
            self.projection_status = format!(
                "{} | 35mm換算 {:.1}mm | 近景最大視差 {:.1}px | 推奨オーバースキャン {:.1}% | 錐台={}",
                rep.surface_label,
                rep.focal_length_35mm_eq,
                rep.max_foreground_shift_px,
                rep.recommended_overscan_pct,
                if rep.frustum_valid { "OK" } else { "ERR" },
            );
        }
        ui.label(&self.projection_status);
        changed
    }

    /// #131: 対話・ナレーション自動ノイズ除去＆デエッサー／デリバーブタブ（Audio Hub）
    pub fn ui_speech_enhancer_tab(
        &mut self,
        ui: &mut egui::Ui,
        session: &SharedEditorSession,
    ) -> bool {
        let mut changed = false;
        let mut cfg = match session.lock() {
            Ok(g) => g
                .project
                .active_scene()
                .map(|s| s.speech_enhancer.clone())
                .unwrap_or_default(),
            Err(_) => return false,
        };

        ui.heading("🎙 対話・ナレーション自動ノイズ除去 ＆ デエッサー／デリバーブ (#131)");
        ui.label("空調ランブル除去・環境ノイズフロア減衰・歯擦音 (5〜9kHz) デエッサー・室内残響テール抑圧を一括適用します。");
        ui.separator();

        let mut dirty = false;
        dirty |= ui
            .checkbox(&mut cfg.enabled, "Spectral Speech Enhancer を有効化")
            .changed();
        dirty |= ui
            .checkbox(
                &mut cfg.show_speech_hud,
                "プレビュー左上に SNR/De-Ess/De-Reverb HUD 表示",
            )
            .changed();

        ui.horizontal_wrapped(|ui| {
            ui.label("プリセット:");
            for preset in [
                SpeechEnhancePreset::PodcastStudio,
                SpeechEnhancePreset::InterviewLocation,
                SpeechEnhancePreset::BroadcastVoiceover,
                SpeechEnhancePreset::AggressiveRescue,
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

        dirty |= ui
            .add(
                egui::Slider::new(&mut cfg.noise_reduction_db, 0.0..=36.0)
                    .text("環境ノイズ除去 (dB)"),
            )
            .changed();
        dirty |= ui
            .add(
                egui::Slider::new(&mut cfg.deesser_freq_hz, 4000.0..=10000.0)
                    .text("デエッサー周波数 (Hz)"),
            )
            .changed();
        dirty |= ui
            .add(
                egui::Slider::new(&mut cfg.deesser_reduction_db, 0.0..=15.0)
                    .text("歯擦音最大減衰 (dB)"),
            )
            .changed();
        dirty |= ui
            .add(egui::Slider::new(&mut cfg.dereverb_amount, 0.0..=1.0).text("デリバーブ残響抑圧"))
            .changed();
        dirty |= ui
            .add(egui::Slider::new(&mut cfg.highpass_hz, 20.0..=250.0).text("ハイパス (Hz)"))
            .changed();

        if dirty
            && exec_gui(
                session,
                EditCommand::SetSpeechEnhancer {
                    speech_enhancer: cfg.sanitized(),
                },
                Some("v280_speech_enhancer"),
            )
        {
            changed = true;
        }

        if ui
            .button("📊 対話 SNR 改善・歯擦音 GR 計測を実行")
            .clicked()
        {
            let probe = synthesize_speech_probe_signal(48_000, 0.35);
            let (_, rep) = process_spectral_speech_enhancer(&probe, 48_000, &cfg);
            self.speech_status = format!(
                "ノイズフロア {:.1}→{:.1} dB (SNR +{:.1} dB) | De-Esser GR {:.1} dB | De-Reverb {:.0}%",
                rep.input_noise_floor_db,
                rep.output_noise_floor_db,
                rep.snr_improvement_db,
                rep.deesser_max_gr_db,
                rep.dereverb_tail_reduction_pct,
            );
        }
        ui.label(&self.speech_status);
        changed
    }

    /// #132: IMF/CPL 差分パッケージング（Supplemental IMP）タブ（Deliver Hub）
    pub fn ui_supplemental_imf_tab(
        &mut self,
        ui: &mut egui::Ui,
        session: &SharedEditorSession,
    ) -> bool {
        let mut changed = false;
        let mut cfg = match session.lock() {
            Ok(g) => g
                .project
                .active_scene()
                .map(|s| s.supplemental_imf.clone())
                .unwrap_or_default(),
            Err(_) => return false,
        };

        ui.heading("📦 IMF/CPL 差分パッケージング（Supplemental IMP / ST 2067-2）(#132)");
        ui.label("元の OV パッケージを参照したまま吹替音声・多言語字幕・差し替えリールの最小差分 IMP（CPL/ASSETMAP/PKL）を生成します。");
        ui.separator();

        let mut dirty = false;
        dirty |= ui
            .checkbox(
                &mut cfg.enabled,
                "Supplemental IMP 差分パッケージングを有効化",
            )
            .changed();
        dirty |= ui
            .checkbox(
                &mut cfg.show_imf_hud,
                "プレビュー右下に差分削減率バッジ HUD 表示",
            )
            .changed();

        ui.horizontal_wrapped(|ui| {
            ui.label("IMF プロファイル:");
            for prof in [
                ImfApplicationProfile::App2E4kHdr,
                ImfApplicationProfile::App2HdSdr,
                ImfApplicationProfile::App4Archival,
                ImfApplicationProfile::App5Aces,
            ] {
                if ui
                    .selectable_label(cfg.profile == prof, prof.label())
                    .clicked()
                {
                    cfg.profile = prof;
                    dirty = true;
                }
            }
        });

        ui.horizontal(|ui| {
            ui.label("パッケージ ID:");
            dirty |= ui.text_edit_singleline(&mut cfg.package_id).changed();
            ui.label("言語ロケール:");
            dirty |= ui
                .text_edit_singleline(&mut cfg.supplemental_locale)
                .changed();
        });
        dirty |= ui
            .checkbox(
                &mut cfg.include_audio_track_delta,
                "吹替音声トラック差分 (MXF) を含める",
            )
            .changed();
        dirty |= ui
            .checkbox(
                &mut cfg.include_subtitle_track_delta,
                "IMSC1.1 字幕トラック差分 (MXF) を含める",
            )
            .changed();
        dirty |= ui
            .checkbox(
                &mut cfg.include_video_patch_reel,
                "映像パッチリール (J2K MXF) を含める",
            )
            .changed();

        if dirty
            && exec_gui(
                session,
                EditCommand::SetSupplementalImf {
                    supplemental_imf: cfg.sanitized(),
                },
                Some("v280_supplemental_imf"),
            )
        {
            changed = true;
        }

        if ui
            .button("📦 Supplemental CPL / ASSETMAP / PKL 生成 ＆ SHA-256 往復検証")
            .clicked()
            && let Ok(g) = session.lock()
            && let Some(scene) = g.project.active_scene()
        {
            let rep = build_supplemental_imp_manifest(scene, &cfg);
            self.imf_status = format!(
                "{} | 差分 {} アセット ({:.1} MiB / OV {:.1} MiB → {:.1}% 削減) | 往復検証: {} | CPL SHA256: {}..",
                rep.package_id,
                rep.delta_asset_count,
                rep.estimated_delta_mib,
                rep.estimated_full_ov_mib,
                rep.bandwidth_saved_pct,
                if rep.roundtrip_valid {
                    "✅ PASS"
                } else {
                    "⚠ ERR"
                },
                &rep.cpl_sha256[..12],
            );
            self.imf_xml_preview = format!(
                "{}\n{}\n{}",
                rep.supplemental_cpl_xml, rep.assetmap_xml, rep.pkl_xml
            );
        }
        ui.label(&self.imf_status);
        if !self.imf_xml_preview.is_empty() {
            egui::ScrollArea::vertical()
                .max_height(180.0)
                .show(ui, |ui| {
                    ui.monospace(&self.imf_xml_preview);
                });
        }
        changed
    }
}

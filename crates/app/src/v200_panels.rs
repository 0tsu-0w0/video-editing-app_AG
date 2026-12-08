//! v20.0 #97〜#100 Neural Relighting, 4DGS Volumetric Editing, Spatial Audio 2.0 & QA Autopilot スタジオパネル
//!
//! - **#97** `ui_neural_relight_tab`: 固有画像分解（Albedo/Shading/Specular）＆ AI ポートレート再ライティング（第 18 WGSL）
//! - **#98** `ui_volumetric_4dgs_tab`: 3DGS/4DGS ボリューメトリック彫刻・SH 色補正 ＆ 時間変形再生
//! - **#99** `ui_acoustic_ray_room_tab`: 物理音響レイトレーシング室内残響（3D 鏡像 IR ＆ 動的ドップラー）
//! - **#100** `ui_qa_autopilot_tab`: マルチシーン一括 QA オートパイロット（PSE 光過敏/黒味/音割れ/リップシンク自動修正）

use eframe::egui;
use ve_core::{
    AcousticRayRoomConfig, CommandSource, EditCommand, FourDgsDeformMode, FrameRate,
    NeuralRelightConfig, QaAutopilotConfig, RelightPreset, RoomMaterialPreset, SplatSculptOpKind,
    SplatSculptStroke, Volumetric4DgsConfig, build_qa_autopilot_autofix_command,
    evaluate_4dgs_splats_at_time, lamps_for_relight_preset, run_multiscene_qa_autopilot,
    synthesize_room_raytraced_stereo_ir,
};
use ve_mcp::SharedEditorSession;
use ve_render::validate_all_builtin_wgsl_shaders;

fn exec_gui(session: &SharedEditorSession, cmd: EditCommand) -> bool {
    let Ok(mut guard) = session.lock() else {
        return false;
    };
    let s = &mut *guard;
    s.bus
        .execute(&mut s.project, cmd, CommandSource::Gui, None)
        .is_ok()
}

/// v20.0 #97〜#100 Neural Relighting / 4DGS / Acoustic Ray Room / QA Autopilot パネル状態
pub struct V200PanelsState {
    // #97 Neural Relighting
    pub relight_draft: NeuralRelightConfig,
    pub relight_status: String,

    // #98 4DGS Sculpting
    pub dgs_draft: Volumetric4DgsConfig,
    pub dgs_stroke_kind: SplatSculptOpKind,
    pub dgs_stroke_radius: f32,
    pub dgs_status: String,

    // #99 Acoustic Ray Room
    pub room_draft: AcousticRayRoomConfig,
    pub room_status: String,

    // #100 QA Autopilot
    pub qa_draft: QaAutopilotConfig,
    pub qa_sim_flash: bool,
    pub qa_audio_peak_dbtp: f32,
    pub qa_lipsync_ms: f32,
    pub qa_status: String,

    initialized: bool,
}

impl Default for V200PanelsState {
    fn default() -> Self {
        Self {
            relight_draft: NeuralRelightConfig::default(),
            relight_status: String::new(),
            dgs_draft: Volumetric4DgsConfig::default(),
            dgs_stroke_kind: SplatSculptOpKind::PushInflate,
            dgs_stroke_radius: 0.5,
            dgs_status: String::new(),
            room_draft: AcousticRayRoomConfig::default(),
            room_status: String::new(),
            qa_draft: QaAutopilotConfig::default(),
            qa_sim_flash: false,
            qa_audio_peak_dbtp: -1.5,
            qa_lipsync_ms: 10.0,
            qa_status: String::new(),
            initialized: false,
        }
    }
}

impl V200PanelsState {
    fn sync_from_scene_once(&mut self, session: &SharedEditorSession) {
        if self.initialized {
            return;
        }
        if let Ok(guard) = session.lock()
            && let Some(scene) = guard.project.active_scene()
        {
            self.relight_draft = scene.neural_relight.clone();
            self.dgs_draft = scene.volumetric_4dgs.clone();
            self.room_draft = scene.acoustic_ray_room.clone();
            self.qa_draft = scene.qa_autopilot.clone();
        }
        self.initialized = true;
    }

    /// #97: 固有画像分解（Albedo/Shading/Specular）＆ AI ポートレート再ライティング
    pub fn ui_neural_relight_tab(
        &mut self,
        ui: &mut egui::Ui,
        session: &SharedEditorSession,
    ) -> bool {
        self.sync_from_scene_once(session);
        let mut dirty = false;

        ui.heading("💡 固有画像分解（Albedo/Shading/Specular）＆ AI 再ライティング (#97)");
        ui.label(
            "単一フレームをアルベド・陰影・鏡面反射へ決定論分解し、第 18 本目 WGSL シェーダー＆仮想 3 点照明で後から再ライティングします。",
        );
        ui.separator();

        ui.horizontal(|ui| {
            ui.checkbox(&mut self.relight_draft.enabled, "再ライティング有効");
            ui.checkbox(
                &mut self.relight_draft.show_intrinsic_split_hud,
                "3 分割固有層プレビュー（Albedo | Shading | Relit）",
            );
        });

        ui.horizontal(|ui| {
            ui.label("照明プリセット:");
            egui::ComboBox::from_id_salt("v200_relight_preset")
                .selected_text(self.relight_draft.preset.label())
                .show_ui(ui, |ui| {
                    for p in [
                        RelightPreset::RembrandtStudio,
                        RelightPreset::CyberpunkDualRim,
                        RelightPreset::GoldenHourWarm,
                        RelightPreset::MoonlitNoir,
                    ] {
                        if ui
                            .selectable_value(&mut self.relight_draft.preset, p, p.label())
                            .clicked()
                        {
                            self.relight_draft.lamps = lamps_for_relight_preset(p);
                        }
                    }
                });
        });

        ui.horizontal(|ui| {
            ui.label("アルベド保持:");
            ui.add(egui::Slider::new(
                &mut self.relight_draft.albedo_preserve,
                0.0..=1.0,
            ));
            ui.label("スペキュラ強調:");
            ui.add(egui::Slider::new(
                &mut self.relight_draft.specular_boost,
                0.0..=2.0,
            ));
            ui.label("環境フィル:");
            ui.add(egui::Slider::new(
                &mut self.relight_draft.ambient_fill,
                0.0..=1.0,
            ));
        });

        if ui
            .button("💡 第 18 WGSL 検証 ＆ 再ライティング適用（1-Undo）")
            .clicked()
        {
            self.relight_draft.enabled = true;
            let wgsl = validate_all_builtin_wgsl_shaders();
            let ok = wgsl.iter().all(|w| w.valid);
            if exec_gui(
                session,
                EditCommand::SetNeuralRelight {
                    neural_relight: self.relight_draft.clone(),
                },
            ) {
                dirty = true;
                self.relight_status = format!(
                    "適用完了: {} ({} ランプ) | 全 {} WGSL: {}",
                    self.relight_draft.preset.label(),
                    self.relight_draft.lamps.len(),
                    wgsl.len(),
                    if ok { "PASS" } else { "NG" }
                );
            }
        }

        if !self.relight_status.is_empty() {
            ui.colored_label(egui::Color32::LIGHT_GREEN, &self.relight_status);
        }
        dirty
    }

    /// #98: 3DGS/4DGS ボリューメトリック彫刻・SH 色補正 ＆ 時間変形再生
    pub fn ui_volumetric_4dgs_tab(
        &mut self,
        ui: &mut egui::Ui,
        session: &SharedEditorSession,
    ) -> bool {
        self.sync_from_scene_once(session);
        let mut dirty = false;

        ui.heading("🧊 3DGS/4DGS ボリューメトリック彫刻・SH 色補正 ＆ 4D 再生 (#98)");
        ui.label(
            "ガウススプラット点群へ非破壊彫刻ブラシ（膨張/摘み/平滑/着色/球体クロップ）と時間変形モードを適用してリアルタイム再生します。",
        );
        ui.separator();

        ui.horizontal(|ui| {
            ui.checkbox(&mut self.dgs_draft.enabled, "4DGS ボリューム再生有効");
            ui.checkbox(&mut self.dgs_draft.show_4dgs_hud, "4DGS HUD 表示");
            egui::ComboBox::from_id_salt("v200_4dgs_mode")
                .selected_text(self.dgs_draft.deform_mode.label())
                .show_ui(ui, |ui| {
                    for m in [
                        FourDgsDeformMode::HarmonicBreath,
                        FourDgsDeformMode::TurntableOrbit,
                        FourDgsDeformMode::WaveRipple,
                        FourDgsDeformMode::KeyframeMorph,
                    ] {
                        ui.selectable_value(&mut self.dgs_draft.deform_mode, m, m.label());
                    }
                });
        });

        ui.horizontal(|ui| {
            ui.label("スプラット数:");
            ui.add(egui::DragValue::new(&mut self.dgs_draft.splat_count).range(16..=1024));
            ui.label("露出 EV:");
            ui.add(egui::Slider::new(
                &mut self.dgs_draft.sh_exposure_ev,
                -3.0..=3.0,
            ));
            ui.label("彩度:");
            ui.add(egui::Slider::new(
                &mut self.dgs_draft.sh_saturation,
                0.0..=2.5,
            ));
        });

        ui.horizontal(|ui| {
            egui::ComboBox::from_id_salt("v200_sculpt_op")
                .selected_text(self.dgs_stroke_kind.label())
                .show_ui(ui, |ui| {
                    for op in [
                        SplatSculptOpKind::PushInflate,
                        SplatSculptOpKind::PinchCarve,
                        SplatSculptOpKind::SmoothRelax,
                        SplatSculptOpKind::ColorTint,
                        SplatSculptOpKind::CropSphere,
                    ] {
                        ui.selectable_value(&mut self.dgs_stroke_kind, op, op.label());
                    }
                });
            ui.label("半径:");
            ui.add(egui::Slider::new(&mut self.dgs_stroke_radius, 0.1..=1.5));
            if ui.button("➕ 彫刻ストローク追加").clicked() {
                let id = self
                    .dgs_draft
                    .strokes
                    .iter()
                    .map(|s| s.id)
                    .max()
                    .unwrap_or(0)
                    + 1;
                self.dgs_draft.strokes.push(SplatSculptStroke {
                    id,
                    kind: self.dgs_stroke_kind,
                    center: [0.0, 0.0, 0.0],
                    radius: self.dgs_stroke_radius,
                    strength: 0.625,
                    tint_rgb: [0.95, 0.55, 0.25],
                });
            }
        });

        if ui
            .button("🧊 4DGS 彫刻＆時間変形をシーンへ適用（1-Undo）")
            .clicked()
        {
            self.dgs_draft.enabled = true;
            let eval = evaluate_4dgs_splats_at_time(&self.dgs_draft, 0.5);
            if exec_gui(
                session,
                EditCommand::SetVolumetric4Dgs {
                    volumetric_4dgs: self.dgs_draft.clone(),
                },
            ) {
                dirty = true;
                self.dgs_status = format!(
                    "4DGS 適用完了: 有効スプラット {} 点 | ストローク {} 件 | モード: {}",
                    eval.len(),
                    self.dgs_draft.strokes.len(),
                    self.dgs_draft.deform_mode.label()
                );
            }
        }

        if !self.dgs_status.is_empty() {
            ui.colored_label(egui::Color32::LIGHT_GREEN, &self.dgs_status);
        }
        dirty
    }

    /// #99: 物理音響レイトレーシング室内残響（3D 鏡像 IR ＆ 動的ドップラー）
    pub fn ui_acoustic_ray_room_tab(
        &mut self,
        ui: &mut egui::Ui,
        session: &SharedEditorSession,
    ) -> bool {
        self.sync_from_scene_once(session);
        let mut dirty = false;

        ui.heading("🏛 物理音響レイトレーシング室内残響（3D 鏡像 IR ＆ 動的ドップラー）(#99)");
        ui.label(
            "3D 部屋の寸法・壁面吸音率・音源速度から Pure-Rust 鏡像法ステレオ IR（ITD/ILD・Sabine RT60）と物理ドップラー変調を決定論生成します。",
        );
        ui.separator();

        ui.horizontal(|ui| {
            ui.checkbox(&mut self.room_draft.enabled, "物理音響 IR 残響有効");
            ui.checkbox(&mut self.room_draft.doppler_enabled, "動的ドップラー有効");
            ui.checkbox(
                &mut self.room_draft.show_acoustic_hud,
                "部屋マップ HUD 表示",
            );
        });

        ui.horizontal(|ui| {
            ui.label("マテリアル:");
            egui::ComboBox::from_id_salt("v200_room_mat")
                .selected_text(self.room_draft.material.label())
                .show_ui(ui, |ui| {
                    for m in [
                        RoomMaterialPreset::ConcertHallWood,
                        RoomMaterialPreset::ConcreteWarehouse,
                        RoomMaterialPreset::RecordingBoothDry,
                        RoomMaterialPreset::CathedralStone,
                    ] {
                        if ui
                            .selectable_value(&mut self.room_draft.material, m, m.label())
                            .clicked()
                        {
                            self.room_draft.absorption_coeff = m.default_absorption();
                        }
                    }
                });
            ui.label("反射次数:");
            ui.add(egui::DragValue::new(&mut self.room_draft.max_reflection_order).range(1..=3));
            ui.label("Wet Mix:");
            ui.add(egui::Slider::new(&mut self.room_draft.wet_mix, 0.0..=1.0));
        });

        ui.horizontal(|ui| {
            ui.label("音源速度 Vx (m/s):");
            ui.add(egui::Slider::new(
                &mut self.room_draft.source_vel_mps[0],
                -40.0..=40.0,
            ));
            ui.label("吸音率 α:");
            ui.add(egui::Slider::new(
                &mut self.room_draft.absorption_coeff,
                0.04..=0.95,
            ));
        });

        if ui
            .button("🏛 3D 鏡像 IR 合成 ＆ ドップラー設定適用（1-Undo）")
            .clicked()
        {
            self.room_draft.enabled = true;
            let (_l, _r, rep) = synthesize_room_raytraced_stereo_ir(&self.room_draft);
            if exec_gui(
                session,
                EditCommand::SetAcousticRayRoom {
                    acoustic_ray_room: self.room_draft.clone(),
                },
            ) {
                dirty = true;
                self.room_status = format!(
                    "IR 合成完了 | RT60 {:.2}s | 直接遅延 {:.1}ms | 反射タップ {} | Doppler {:.3}x",
                    rep.rt60_sabine_sec,
                    rep.direct_delay_ms,
                    rep.reflection_tap_count,
                    rep.doppler_pitch_ratio
                );
            }
        }

        if !self.room_status.is_empty() {
            ui.colored_label(egui::Color32::LIGHT_GREEN, &self.room_status);
        }
        dirty
    }

    /// #100: マルチシーン一括 QA オートパイロット（PSE 光過敏/黒味/音割れ/リップシンク自動修正）
    pub fn ui_qa_autopilot_tab(
        &mut self,
        ui: &mut egui::Ui,
        session: &SharedEditorSession,
    ) -> bool {
        self.sync_from_scene_once(session);
        let mut dirty = false;

        ui.heading("🩺 マルチシーン一括 QA オートパイロット（PSE/黒味/音割れ/同期修正）(#100)");
        ui.label(
            "ITU-R BT.1702 光過敏性フラッシュ・連続黒フレーム・True Peak 超過・EBU R37 リップシンクずれ・低コントラスト字幕を一括監査し、1-Undo で修正マーカー＆ラウドネス保護を適用します。",
        );
        ui.separator();

        ui.horizontal(|ui| {
            ui.checkbox(&mut self.qa_draft.enabled, "QA オートパイロット有効");
            ui.checkbox(&mut self.qa_draft.show_qa_hud, "QA スコア HUD 表示");
            ui.checkbox(&mut self.qa_sim_flash, "光過敏フラッシュ違反テスト");
        });

        ui.horizontal(|ui| {
            ui.label("テスト True Peak (dBTP):");
            ui.add(egui::Slider::new(&mut self.qa_audio_peak_dbtp, -6.0..=2.0));
            ui.label("テスト リップシンクズレ (ms):");
            ui.add(egui::Slider::new(&mut self.qa_lipsync_ms, -100.0..=100.0));
        });

        if ui
            .button("🩺 全シーン QA スキャン ＆ 1-Undo 自動修正適用")
            .clicked()
        {
            let luma_seq: Vec<f32> = if self.qa_sim_flash {
                (0..30)
                    .map(|i| if i % 2 == 0 { 0.95 } else { 0.05 })
                    .collect()
            } else {
                (0..30).map(|i| 0.35 + (i as f32 * 0.01)).collect()
            };
            let (report, fps) = session
                .lock()
                .map(|g| {
                    let r = run_multiscene_qa_autopilot(
                        &g.project,
                        &self.qa_draft,
                        &luma_seq,
                        self.qa_audio_peak_dbtp,
                        self.qa_lipsync_ms,
                    );
                    (r, g.project.settings.fps)
                })
                .unwrap_or_else(|_| {
                    (
                        ve_core::QaAutopilotReport {
                            scenes_scanned: 1,
                            critical_count: 0,
                            warning_count: 0,
                            overall_score: 100.0,
                            pse_bt1702_pass: true,
                            true_peak_pass: true,
                            lipsync_pass: true,
                            findings: Vec::new(),
                        },
                        FrameRate::FPS_30,
                    )
                });

            self.qa_draft.enabled = true;
            self.qa_draft.last_pass_score = report.overall_score;
            self.qa_draft.last_issue_count = report.findings.len() as u32;

            let batch = EditCommand::Batch {
                label: "QA Autopilot Scan & Fix".into(),
                commands: vec![
                    EditCommand::SetQaAutopilot {
                        qa_autopilot: self.qa_draft.clone(),
                    },
                    build_qa_autopilot_autofix_command(&report, fps),
                ],
            };
            if exec_gui(session, batch) {
                dirty = true;
                self.qa_status = format!(
                    "監査完了: スコア {:.1}/100 | {} シーン | Critical {} / Warning {} | PSE:{} Peak:{} Sync:{}",
                    report.overall_score,
                    report.scenes_scanned,
                    report.critical_count,
                    report.warning_count,
                    if report.pse_bt1702_pass { "OK" } else { "NG" },
                    if report.true_peak_pass { "OK" } else { "NG" },
                    if report.lipsync_pass { "OK" } else { "NG" },
                );
            }
        }

        if !self.qa_status.is_empty() {
            ui.colored_label(egui::Color32::LIGHT_GREEN, &self.qa_status);
        }
        dirty
    }
}

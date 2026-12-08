//! v19.0 #93〜#96 Neural Optical Flow, Virtual Production ICVFX, Procedural Foley & ZK Provenance スタジオパネル
//!
//! - **#93** `ui_optical_flow_v2_tab`: マルチスケール Optical Flow 2.0 ＆ 120/240fps フレーム補間・モーションブラー
//! - **#94** `ui_icvfx_led_wall_tab`: バーチャルプロダクション ICVFX（LED ウォール視差錐台・モアレ低減・Genlock 診断）
//! - **#95** `ui_procedural_foley_tab`: 決定論プロシージャル Foley ＆ 映像イベント同期効果音ジェネレータ（48kHz）
//! - **#96** `ui_zk_provenance_tab`: ゼロ知識 C2PA 風来歴証明（SHA-256 マークル木・選択的開示検証）

use eframe::egui;
use ve_core::{
    CommandSource, EditCommand, FrameRate, LedWallGeometry, OpticalFlowV2Config,
    ProceduralFoleyConfig, ProvenanceEditStep, VirtualProdIcvfxConfig, ZkProvenanceConfig,
    analyze_optical_flow_retime, build_foley_markers_command, build_zk_provenance_merkle_proof,
    commit_provenance_step, compute_icvfx_frustum_projection, estimate_bidirectional_optical_flow,
    export_c2pa_compatible_manifest_json, plan_foley_cues_for_duration,
    synthesize_procedural_foley_stereo_pcm, verify_zk_provenance_proof,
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

/// v19.0 #93〜#96 Neural Optical Flow & ICVFX Foundry パネル状態
pub struct V190PanelsState {
    // #93 Optical Flow 2.0
    pub flow_draft: OpticalFlowV2Config,
    pub flow_status: String,

    // #94 ICVFX LED Wall
    pub icvfx_draft: VirtualProdIcvfxConfig,
    pub icvfx_status: String,

    // #95 Procedural Foley
    pub foley_draft: ProceduralFoleyConfig,
    pub foley_duration_sec: f64,
    pub foley_status: String,

    // #96 ZK C2PA Provenance
    pub zk_draft: ZkProvenanceConfig,
    pub zk_new_op: String,
    pub zk_new_role: String,
    pub zk_new_secret: String,
    pub zk_disclose_idx: usize,
    pub zk_manifest_preview: String,
    pub zk_status: String,

    initialized: bool,
}

impl Default for V190PanelsState {
    fn default() -> Self {
        Self {
            flow_draft: OpticalFlowV2Config::default(),
            flow_status: String::new(),
            icvfx_draft: VirtualProdIcvfxConfig::default(),
            icvfx_status: String::new(),
            foley_draft: ProceduralFoleyConfig::default(),
            foley_duration_sec: 4.0,
            foley_status: String::new(),
            zk_draft: ZkProvenanceConfig::default(),
            zk_new_op: "vfx.icvfx_grade".into(),
            zk_new_role: "Colorist".into(),
            zk_new_secret: "studio_lut=2383;camera_id=REDACTED".into(),
            zk_disclose_idx: 0,
            zk_manifest_preview: String::new(),
            zk_status: String::new(),
            initialized: false,
        }
    }
}

impl V190PanelsState {
    fn sync_from_scene_once(&mut self, session: &SharedEditorSession) {
        if self.initialized {
            return;
        }
        if let Ok(guard) = session.lock()
            && let Some(scene) = guard.project.active_scene()
        {
            self.flow_draft = scene.optical_flow_v2.clone();
            self.icvfx_draft = scene.virtual_prod_icvfx.clone();
            self.foley_draft = scene.procedural_foley.clone();
            self.zk_draft = scene.zk_provenance.clone();
        }
        self.initialized = true;
    }

    /// #93: マルチスケール Optical Flow 2.0 ＆ 120/240fps フレーム補間・モーションブラー
    pub fn ui_optical_flow_v2_tab(
        &mut self,
        ui: &mut egui::Ui,
        session: &SharedEditorSession,
    ) -> bool {
        self.sync_from_scene_once(session);
        let mut dirty = false;

        ui.heading("🌊 Optical Flow 2.0 ＆ 120/240fps フレーム補間・モーションブラー (#93)");
        ui.label(
            "マルチスケール双方向 Horn-Schunck フロー推定（オクルージョン検出付き）と第 17 本目 WGSL シェーダーで滑らかなスローモーション＆シャッター角ブラーをオフライン生成します。",
        );
        ui.separator();

        ui.horizontal(|ui| {
            ui.checkbox(&mut self.flow_draft.enabled, "Optical Flow 2.0 有効");
            ui.checkbox(
                &mut self.flow_draft.show_flow_vectors_hud,
                "動きベクトル HUD 表示",
            );
        });

        ui.horizontal(|ui| {
            ui.label("目標 FPS:");
            ui.add(egui::Slider::new(&mut self.flow_draft.target_fps, 24.0..=240.0).suffix(" fps"));
            ui.label("リタイム倍率:");
            ui.add(egui::Slider::new(&mut self.flow_draft.retime_factor, 0.25..=2.0).suffix("x"));
        });

        ui.horizontal(|ui| {
            ui.label("ピラミッド階層:");
            ui.add(egui::DragValue::new(&mut self.flow_draft.pyramid_levels).range(1..=4));
            ui.label("シャッター角:");
            ui.add(
                egui::Slider::new(&mut self.flow_draft.shutter_angle_deg, 0.0..=360.0).suffix("°"),
            );
            ui.label("オクルージョン閾値:");
            ui.add(egui::Slider::new(
                &mut self.flow_draft.occlusion_threshold,
                0.2..=8.0,
            ));
        });

        ui.horizontal(|ui| {
            if ui
                .button("🌊 双方向フロー解析＆第 17 WGSL 検証＋シーン適用（1-Undo）")
                .clicked()
            {
                let (w, h) = (32usize, 20usize);
                let mut l0 = vec![0.0f32; w * h];
                let mut l1 = vec![0.0f32; w * h];
                for y in 0..h {
                    for x in 0..w {
                        l0[y * w + x] =
                            (-(((x as f32 - 12.0).powi(2) + (y as f32 - 10.0).powi(2)) / 14.0))
                                .exp();
                        l1[y * w + x] =
                            (-(((x as f32 - 15.0).powi(2) + (y as f32 - 10.0).powi(2)) / 14.0))
                                .exp();
                    }
                }
                let flow = estimate_bidirectional_optical_flow(
                    &l0,
                    &l1,
                    w,
                    h,
                    self.flow_draft.pyramid_levels,
                    self.flow_draft.smoothness_alpha,
                    self.flow_draft.occlusion_threshold,
                );
                let src_fps = session
                    .lock()
                    .ok()
                    .and_then(|g| g.project.active_scene().map(|s| s.fps.as_f64() as f32))
                    .unwrap_or(30.0);
                let rep = analyze_optical_flow_retime(&self.flow_draft, src_fps, &flow);
                let wgsl = validate_all_builtin_wgsl_shaders();
                let all_ok = wgsl.iter().all(|s| s.valid);
                self.flow_draft.enabled = true;
                if exec_gui(
                    session,
                    EditCommand::SetOpticalFlowV2 {
                        optical_flow_v2: self.flow_draft.clone(),
                    },
                ) {
                    dirty = true;
                    self.flow_status = format!(
                        "適用完了 | 補間倍率 {:.2}x | 平均移動 {:.2}px | オクルージョン {:.1}% | 全 {} WGSL: {}",
                        rep.frame_multiplier,
                        rep.mean_motion_px,
                        rep.occlusion_percent,
                        wgsl.len(),
                        if all_ok { "PASS" } else { "NG" }
                    );
                }
            }
        });

        if !self.flow_status.is_empty() {
            ui.colored_label(egui::Color32::LIGHT_GREEN, &self.flow_status);
        }
        dirty
    }

    /// #94: バーチャルプロダクション ICVFX（LED ウォール視差錐台・モアレ低減）
    pub fn ui_icvfx_led_wall_tab(
        &mut self,
        ui: &mut egui::Ui,
        session: &SharedEditorSession,
    ) -> bool {
        self.sync_from_scene_once(session);
        let mut dirty = false;

        ui.heading("🎥 バーチャルプロダクション ICVFX（LED ウォール視差錐台・モアレ低減）(#94)");
        ui.label(
            "仮想 LED ボリューム形状と 6DoF カメラトラッキングからインナー錐台 UV 投影・ナイキストモアレ危険度・Genlock 同期位相をリアルタイム診断します。",
        );
        ui.separator();

        ui.horizontal(|ui| {
            ui.checkbox(&mut self.icvfx_draft.enabled, "ICVFX LED ウォール合成有効");
            ui.checkbox(&mut self.icvfx_draft.show_frustum_hud, "錐台枠 HUD 表示");
            egui::ComboBox::from_id_salt("v190_icvfx_geom")
                .selected_text(self.icvfx_draft.geometry.label())
                .show_ui(ui, |ui| {
                    for g in [
                        LedWallGeometry::CurvedArc,
                        LedWallGeometry::FlatStudio,
                        LedWallGeometry::Wrap270Dome,
                        LedWallGeometry::CeilingAndWall,
                    ] {
                        ui.selectable_value(&mut self.icvfx_draft.geometry, g, g.label());
                    }
                });
        });

        ui.horizontal(|ui| {
            ui.label("半径(m):");
            ui.add(egui::Slider::new(
                &mut self.icvfx_draft.wall_radius_m,
                2.0..=20.0,
            ));
            ui.label("ピッチ(mm):");
            ui.add(egui::Slider::new(
                &mut self.icvfx_draft.pixel_pitch_mm,
                1.2..=6.0,
            ));
            ui.label("モアレLPF:");
            ui.add(egui::Slider::new(
                &mut self.icvfx_draft.moire_lowpass_strength,
                0.0..=1.0,
            ));
        });

        ui.horizontal(|ui| {
            ui.label("カメラ Yaw:");
            ui.add(egui::Slider::new(
                &mut self.icvfx_draft.camera_yaw_deg,
                -45.0..=45.0,
            ));
            ui.label("FOV:");
            ui.add(egui::Slider::new(
                &mut self.icvfx_draft.camera_fov_deg,
                20.0..=90.0,
            ));
            ui.label("Genlock FPS:");
            ui.add(egui::DragValue::new(&mut self.icvfx_draft.genlock_fps).range(23.976..=60.0));
        });

        let rep = compute_icvfx_frustum_projection(&self.icvfx_draft);
        ui.label(format!(
            "診断: LED 解像度 {}x{} | 距離 {:.2}m | モアレ危険度 {:.0}% | Genlock: {}",
            rep.led_resolution_px[0],
            rep.led_resolution_px[1],
            rep.camera_to_wall_m,
            rep.nyquist_moire_risk * 100.0,
            if rep.genlock_sync_ok {
                "LOCKED"
            } else {
                "UNLOCKED"
            }
        ));

        if ui
            .button("🎥 ICVFX 視差錐台＆モアレ低減をシーンへ適用（1-Undo）")
            .clicked()
        {
            self.icvfx_draft.enabled = true;
            if exec_gui(
                session,
                EditCommand::SetVirtualProdIcvfx {
                    virtual_prod_icvfx: self.icvfx_draft.clone(),
                },
            ) {
                dirty = true;
                self.icvfx_status = format!(
                    "ICVFX 適用完了: UV [{:.2},{:.2}]..[{:.2},{:.2}] | 推奨 LPF {:.2}",
                    rep.inner_frustum_uv_rect[0],
                    rep.inner_frustum_uv_rect[1],
                    rep.inner_frustum_uv_rect[2],
                    rep.inner_frustum_uv_rect[3],
                    rep.recommended_lowpass
                );
            }
        }

        if !self.icvfx_status.is_empty() {
            ui.colored_label(egui::Color32::LIGHT_GREEN, &self.icvfx_status);
        }
        dirty
    }

    /// #95: 決定論プロシージャル Foley ＆ 映像イベント同期効果音ジェネレータ
    pub fn ui_procedural_foley_tab(
        &mut self,
        ui: &mut egui::Ui,
        session: &SharedEditorSession,
    ) -> bool {
        self.sync_from_scene_once(session);
        let mut dirty = false;

        ui.heading("🔊 決定論プロシージャル Foley ＆ 映像同期効果音ジェネレータ (#95)");
        ui.label(
            "Pure-Rust 物理モデリング合成（足音・ウッシュ・シネマティックインパクト・環境雨音・ライザー）で 48kHz ステレオ PCM とタイムラインマーカーを完全オフライン生成します。",
        );
        ui.separator();

        ui.horizontal(|ui| {
            ui.checkbox(&mut self.foley_draft.enabled, "プロシージャル Foley 有効");
            ui.checkbox(&mut self.foley_draft.show_foley_hud, "同期波形 HUD 表示");
            ui.label("尺(秒):");
            ui.add(egui::Slider::new(&mut self.foley_duration_sec, 1.0..=20.0));
        });

        ui.horizontal(|ui| {
            ui.label("マスターゲイン(dB):");
            ui.add(egui::Slider::new(
                &mut self.foley_draft.master_gain_db,
                -24.0..=3.0,
            ));
            ui.label("室内リバーブ:");
            ui.add(egui::Slider::new(
                &mut self.foley_draft.room_reverb_mix,
                0.0..=0.75,
            ));
            ui.label("シード:");
            ui.add(egui::DragValue::new(&mut self.foley_draft.seed));
        });

        if ui
            .button("🔊 Foley キュー生成＆48kHz 合成＋マーカー配置（1-Undo）")
            .clicked()
        {
            self.foley_draft.enabled = true;
            let count =
                plan_foley_cues_for_duration(&mut self.foley_draft, self.foley_duration_sec);
            let (_l, _r, sum) = synthesize_procedural_foley_stereo_pcm(
                &self.foley_draft,
                self.foley_duration_sec.min(4.0),
            );
            let fps = session
                .lock()
                .map(|g| g.project.settings.fps)
                .unwrap_or(FrameRate::FPS_30);
            let batch = EditCommand::Batch {
                label: "Apply Procedural Foley".into(),
                commands: vec![
                    EditCommand::SetProceduralFoley {
                        procedural_foley: self.foley_draft.clone(),
                    },
                    build_foley_markers_command(&self.foley_draft, fps),
                ],
            };
            if exec_gui(session, batch) {
                dirty = true;
                self.foley_status = format!(
                    "合成完了: {} キュー | {} Hz ({} samples/ch) | Peak {:.1} dBFS / RMS {:.1} dBFS",
                    count, sum.sample_rate, sum.pcm_samples_per_ch, sum.peak_dbfs, sum.rms_dbfs
                );
            }
        }

        if !self.foley_status.is_empty() {
            ui.colored_label(egui::Color32::LIGHT_GREEN, &self.foley_status);
        }
        dirty
    }

    /// #96: ゼロ知識 C2PA 風来歴証明（SHA-256 マークル木コミットメント＆選択的開示検証）
    pub fn ui_zk_provenance_tab(
        &mut self,
        ui: &mut egui::Ui,
        session: &SharedEditorSession,
    ) -> bool {
        self.sync_from_scene_once(session);
        let mut dirty = false;

        ui.heading("🔐 ゼロ知識 C2PA 風来歴証明（マークル木コミットメント＆選択的開示）(#96)");
        ui.label(
            "編集ステップの秘匿パラメータをソルト付き SHA-256 コミットメント＋マークル木に封入し、機密情報を開示せずに来歴の真正性と非改ざんをオフライン証明します。",
        );
        ui.separator();

        ui.horizontal(|ui| {
            ui.checkbox(&mut self.zk_draft.enabled, "ZK 来歴証明バッジ有効");
            ui.checkbox(
                &mut self.zk_draft.show_provenance_badge,
                "プレビューにクレスト表示",
            );
        });

        ui.horizontal(|ui| {
            ui.label("制作者:");
            ui.text_edit_singleline(&mut self.zk_draft.creator_name);
            ui.label("組織:");
            ui.text_edit_singleline(&mut self.zk_draft.organization);
        });

        ui.horizontal(|ui| {
            ui.label("追加ステップ操作:");
            ui.text_edit_singleline(&mut self.zk_new_op);
            ui.label("秘匿パラメータ:");
            ui.add(
                egui::TextEdit::singleline(&mut self.zk_new_secret)
                    .password(true)
                    .desired_width(180.0),
            );
            if ui.button("➕ ステップ封入").clicked() && !self.zk_new_op.trim().is_empty() {
                let ts = "2026-12-07T01:00:00Z";
                let commitment = commit_provenance_step(
                    self.zk_new_op.trim(),
                    &self.zk_new_role,
                    ts,
                    &self.zk_new_secret,
                    &self.zk_draft.salt_hex,
                );
                self.zk_draft.steps.push(ProvenanceEditStep {
                    step_index: self.zk_draft.steps.len() as u32,
                    operation: self.zk_new_op.trim().to_string(),
                    actor_role: self.zk_new_role.clone(),
                    timestamp_utc: ts.to_string(),
                    param_commitment_hex: commitment,
                });
            }
        });

        ui.horizontal(|ui| {
            let max_idx = self.zk_draft.steps.len().saturating_sub(1);
            ui.label(format!("選択開示ステップ (0..={}):", max_idx));
            ui.add(egui::DragValue::new(&mut self.zk_disclose_idx).range(0..=max_idx));
            if ui
                .button("🔐 マークル包含証明生成＆検証＋適用（1-Undo）")
                .clicked()
            {
                let proof = build_zk_provenance_merkle_proof(&self.zk_draft, self.zk_disclose_idx);
                let ok = verify_zk_provenance_proof(&proof, &proof.merkle_root_hex);
                self.zk_draft.enabled = true;
                self.zk_draft.last_merkle_root_hex = proof.merkle_root_hex.clone();
                self.zk_draft.last_verified_ok = ok;
                self.zk_manifest_preview =
                    export_c2pa_compatible_manifest_json(&self.zk_draft, &proof);
                if exec_gui(
                    session,
                    EditCommand::SetZkProvenance {
                        zk_provenance: self.zk_draft.clone(),
                    },
                ) {
                    dirty = true;
                    self.zk_status = format!(
                        "証明完了 ({}) | 全 {} ステップ | Merkle Root: {}...",
                        if ok { "VERIFIED" } else { "FAILED" },
                        self.zk_draft.steps.len(),
                        &proof.merkle_root_hex[..16.min(proof.merkle_root_hex.len())]
                    );
                }
            }
        });

        if !self.zk_status.is_empty() {
            ui.colored_label(egui::Color32::LIGHT_GREEN, &self.zk_status);
        }
        if !self.zk_manifest_preview.is_empty() {
            egui::ScrollArea::vertical()
                .max_height(130.0)
                .show(ui, |ui| {
                    ui.monospace(&self.zk_manifest_preview);
                });
        }
        dirty
    }
}

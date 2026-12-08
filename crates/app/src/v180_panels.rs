//! v18.0 #89〜#92 Next-Gen Autonomous Cinema & Post-Quantum Long-Term Archive スタジオパネル
//!
//! - **#89** `ui_autonomous_director_tab`: 自律マルチカム監督 AI ＆ 感情曲線ペーシング最適化
//! - **#90** `ui_procedural_world_tab`: プロシージャル 3D 世界・気象・群衆ジェネレータ
//! - **#91** `ui_smpte_dcp_imf_tab`: SMPTE DCP ＆ IMF 劇場・配信マスタリングパッケージャー（XYZ D65 12-bit・第 16 WGSL）
//! - **#92** `ui_pq_parity_archive_tab`: 耐量子署名（WOTS+）＆ 自己修復パリティ（GF(2^8) RS）50 年長期アーカイブ

use eframe::egui;
use ve_core::{
    AutonomousDirectorConfig, CinemaMasteringPackageConfig, CommandSource, EditCommand,
    EmotionPacingArc, FrameRate, MasteringPackageFormat, PqArchiveConfig, PqSignatureScheme,
    ProceduralWorldConfig, WeatherCondition, WorldBiomePreset, audit_dcp_imf_compliance,
    build_50_year_repro_manifest_json, build_autonomous_director_markers_command,
    encode_gf256_rs_parity_archive, encode_project_fastbin, generate_smpte_assetmap_xml,
    generate_smpte_cpl_xml, generate_smpte_pkl_xml, parse_world_prompt_to_config,
    pq_wots_keygen_and_sign, pq_wots_verify, recover_gf256_rs_parity_archive, sha256_hex,
    simulate_crowd_boids_at_time, synthesize_emotion_curve_and_cues,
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

/// v18.0 #89〜#92 Autonomous Cinema & Post-Quantum Archive パネル状態
pub struct V180PanelsState {
    // #89 Autonomous Director
    pub director_draft: AutonomousDirectorConfig,
    pub director_duration_sec: f64,
    pub director_status: String,
    // #90 Procedural 3D World
    pub world_draft: ProceduralWorldConfig,
    pub world_prompt_input: String,
    pub world_status: String,
    // #91 SMPTE DCP / IMF
    pub mastering_draft: CinemaMasteringPackageConfig,
    pub cpl_preview: String,
    pub mastering_status: String,
    // #92 PQ Archive
    pub pq_draft: PqArchiveConfig,
    pub pq_seed_input: String,
    pub pq_manifest_preview: String,
    pub pq_status: String,
    synced_once: bool,
}

impl Default for V180PanelsState {
    fn default() -> Self {
        Self {
            director_draft: AutonomousDirectorConfig::default(),
            director_duration_sec: 24.0,
            director_status:
                "感情曲線（Valence / Arousal / Pacing BPM）からマルチカム＆B-roll を自律演出".into(),
            world_draft: ProceduralWorldConfig::default(),
            world_prompt_input: "サイバーパンク都市の激しい雨と雷、大群衆".into(),
            world_status: "オフライン日英プロンプト → fBm 地形・雨雪雷・Craig Reynolds Boids 群衆"
                .into(),
            mastering_draft: CinemaMasteringPackageConfig::default(),
            cpl_preview: String::new(),
            mastering_status: "SMPTE ST 429 DCP / ST 2067 IMF（CIE XYZ D65 12-bit ＆ 全 16 WGSL）"
                .into(),
            pq_draft: PqArchiveConfig::default(),
            pq_seed_input: "ve-studio-50yr-pq-seed-2026".into(),
            pq_manifest_preview: String::new(),
            pq_status:
                "耐量子 WOTS+ (SHA-256) ハッシュ署名 ＆ GF(2^8) Reed-Solomon 自己修復パリティ"
                    .into(),
            synced_once: false,
        }
    }
}

impl V180PanelsState {
    fn ensure_synced(&mut self, session: &SharedEditorSession) {
        if self.synced_once {
            return;
        }
        if let Ok(guard) = session.lock()
            && let Some(scene) = guard.project.active_scene()
        {
            self.director_draft = scene.autonomous_director.clone();
            self.world_draft = scene.procedural_world.clone();
            self.mastering_draft = scene.cinema_mastering.clone();
            self.pq_draft = scene.pq_archive.clone();
            self.synced_once = true;
        }
    }

    /// #89: 自律マルチカム監督 AI ＆ 感情曲線ペーシング最適化
    pub fn ui_autonomous_director_tab(
        &mut self,
        ui: &mut egui::Ui,
        session: &SharedEditorSession,
    ) -> bool {
        self.ensure_synced(session);
        let mut dirty = false;

        ui.heading("🎬 自律マルチカム監督 AI ＆ 感情曲線ペーシング最適化 (#89)");
        ui.label(
            "話者切替・感情覚醒度（Arousal）・BPM ペーシングから最適マルチカム構成＆B-roll インサートを自律生成し、1-Undo マーカー配置します。",
        );
        ui.separator();

        ui.horizontal(|ui| {
            ui.checkbox(&mut self.director_draft.enabled, "自律監督 AI を有効化");
            ui.checkbox(
                &mut self.director_draft.show_director_hud,
                "感情曲線 HUD 表示",
            );
            ui.checkbox(
                &mut self.director_draft.auto_insert_broll,
                "ピーク時 B-Roll 自動挿入",
            );
        });

        ui.horizontal(|ui| {
            ui.label("感情アーク:");
            egui::ComboBox::from_id_salt("v180_dir_arc")
                .selected_text(self.director_draft.arc_preset.display_name())
                .show_ui(ui, |ui| {
                    for &arc in EmotionPacingArc::ALL {
                        ui.selectable_value(
                            &mut self.director_draft.arc_preset,
                            arc,
                            arc.display_name(),
                        );
                    }
                });
            ui.label("カメラ台数:");
            ui.add(egui::DragValue::new(&mut self.director_draft.camera_count).range(2..=9));
            ui.label("対象尺(秒):");
            ui.add(egui::DragValue::new(&mut self.director_duration_sec).range(4.0..=600.0));
        });

        ui.horizontal(|ui| {
            if ui.button("🧠 感情曲線＆キューシート生成＋マーカー配置（1-Undo）").clicked() {
                self.director_draft.enabled = true;
                let rep = synthesize_emotion_curve_and_cues(
                    &mut self.director_draft,
                    self.director_duration_sec,
                    2026,
                );
                let fps = session
                    .lock()
                    .map(|g| g.project.settings.fps)
                    .unwrap_or(FrameRate::FPS_30);
                let batch = EditCommand::Batch {
                    label: "Autonomous Director Cues".into(),
                    commands: vec![
                        EditCommand::SetAutonomousDirector {
                            autonomous_director: self.director_draft.clone(),
                        },
                        build_autonomous_director_markers_command(&self.director_draft, fps),
                    ],
                };
                if exec_gui(session, batch) {
                    self.director_status = format!(
                        "生成完了: {} キュー（B-Roll {} 件）| 平均ショット {:.2}s | 予測維持スコア {:.1}",
                        rep.total_cues,
                        rep.broll_insert_count,
                        rep.avg_shot_duration_sec,
                        rep.predicted_engagement_score
                    );
                    dirty = true;
                }
            }
        });

        ui.colored_label(egui::Color32::LIGHT_GREEN, &self.director_status);
        ui.separator();
        for cue in self.director_draft.cue_sheet.iter().take(6) {
            ui.label(format!(
                "• {:.1}s–{:.1}s {} [arousal {:.2}] — {}",
                cue.start_sec, cue.end_sec, cue.camera_label, cue.emotion_score, cue.reason
            ));
        }
        dirty
    }

    /// #90: プロシージャル 3D 世界・気象・群衆ジェネレータ
    pub fn ui_procedural_world_tab(
        &mut self,
        ui: &mut egui::Ui,
        session: &SharedEditorSession,
    ) -> bool {
        self.ensure_synced(session);
        let mut dirty = false;

        ui.heading("🌍 プロシージャル 3D 世界・気象・群衆ジェネレータ (#90)");
        ui.label(
            "日英プロンプトまたは手動設定から、fBm 地形・都市シルエット・雨雪雷・Craig Reynolds Boids 群衆をオフライン決定論生成します。",
        );
        ui.separator();

        ui.horizontal(|ui| {
            ui.label("プロンプト:");
            ui.add(egui::TextEdit::singleline(&mut self.world_prompt_input).desired_width(280.0));
            if ui.button("✨ プロンプト解析＆適用").clicked() {
                self.world_draft =
                    parse_world_prompt_to_config(&self.world_prompt_input, &self.world_draft);
                let boids = simulate_crowd_boids_at_time(&self.world_draft, 1.5);
                if exec_gui(
                    session,
                    EditCommand::SetProceduralWorld {
                        procedural_world: self.world_draft.clone(),
                    },
                ) {
                    self.world_status = format!(
                        "生成完了: {} / {} / Boids {} 体",
                        self.world_draft.biome.display_name(),
                        self.world_draft.weather.display_name(),
                        boids.len()
                    );
                    dirty = true;
                }
            }
        });

        ui.horizontal(|ui| {
            ui.checkbox(
                &mut self.world_draft.enabled,
                "プロシージャル世界背景を有効化",
            );
            egui::ComboBox::from_id_salt("v180_world_biome")
                .selected_text(self.world_draft.biome.display_name())
                .show_ui(ui, |ui| {
                    for &b in WorldBiomePreset::ALL {
                        ui.selectable_value(&mut self.world_draft.biome, b, b.display_name());
                    }
                });
            egui::ComboBox::from_id_salt("v180_world_weather")
                .selected_text(self.world_draft.weather.display_name())
                .show_ui(ui, |ui| {
                    for &w in WeatherCondition::ALL {
                        ui.selectable_value(&mut self.world_draft.weather, w, w.display_name());
                    }
                });
        });

        ui.horizontal(|ui| {
            ui.label("群衆 Boids 数:");
            ui.add(egui::Slider::new(
                &mut self.world_draft.crowd_boids_count,
                0..=96,
            ));
            ui.label("気象強度:");
            ui.add(egui::Slider::new(
                &mut self.world_draft.weather_intensity,
                0.0..=1.0,
            ));
            if ui.button("💾 3D 世界設定を適用（1-Undo）").clicked()
                && exec_gui(
                    session,
                    EditCommand::SetProceduralWorld {
                        procedural_world: self.world_draft.clone(),
                    },
                )
            {
                self.world_status = format!(
                    "適用完了: {:?} / {:?} / Boids={}",
                    self.world_draft.biome,
                    self.world_draft.weather,
                    self.world_draft.crowd_boids_count
                );
                dirty = true;
            }
        });

        ui.colored_label(egui::Color32::LIGHT_GREEN, &self.world_status);
        dirty
    }

    /// #91: SMPTE DCP ＆ IMF 劇場・配信マスタリングパッケージャー
    pub fn ui_smpte_dcp_imf_tab(
        &mut self,
        ui: &mut egui::Ui,
        session: &SharedEditorSession,
    ) -> bool {
        self.ensure_synced(session);
        let mut dirty = false;

        ui.heading("🎞 SMPTE DCP ＆ IMF 劇場・配信マスタリングパッケージャー (#91)");
        ui.label(
            "CIE XYZ D65 12-bit (2.6γ) 変換・第 16 WGSL シェーダー `DCP_XYZ_D65_12BIT_V180_WGSL`・SMPTE CPL/PKL/ASSETMAP XML 生成＆準拠監査を行います。",
        );
        ui.separator();

        ui.horizontal(|ui| {
            ui.checkbox(
                &mut self.mastering_draft.enabled,
                "DCP/IMF マスタリングプレビューを有効化",
            );
            ui.checkbox(
                &mut self.mastering_draft.xyz_d65_12bit_enabled,
                "XYZ D65 12-bit 検証",
            );
            ui.checkbox(
                &mut self.mastering_draft.show_dcp_scope_hud,
                "2.39:1 DCI Scope ガイド",
            );
        });

        ui.horizontal(|ui| {
            ui.label("規格:");
            egui::ComboBox::from_id_salt("v180_dcp_fmt")
                .selected_text(self.mastering_draft.format.display_name())
                .show_ui(ui, |ui| {
                    for &f in MasteringPackageFormat::ALL {
                        ui.selectable_value(&mut self.mastering_draft.format, f, f.display_name());
                    }
                });
            ui.label("目標ビットレート(Mbps):");
            ui.add(egui::Slider::new(
                &mut self.mastering_draft.target_bitrate_mbps,
                50.0..=500.0,
            ));
        });

        ui.horizontal(|ui| {
            if ui.button("💾 マスタリング設定を適用（1-Undo）").clicked()
                && exec_gui(
                    session,
                    EditCommand::SetCinemaMastering {
                        cinema_mastering: self.mastering_draft.clone(),
                    },
                )
            {
                self.mastering_status =
                    format!("適用完了: {}", self.mastering_draft.format.display_name());
                dirty = true;
            }
            if ui
                .button("🧪 CPL/PKL/ASSETMAP 生成 ＆ 準拠監査 ＋ 全 16 WGSL 検証")
                .clicked()
            {
                let cpl = generate_smpte_cpl_xml(&self.mastering_draft);
                let pkl = generate_smpte_pkl_xml(&self.mastering_draft, &cpl);
                let am = generate_smpte_assetmap_xml(&self.mastering_draft);
                let audit = audit_dcp_imf_compliance(&self.mastering_draft, 2048, 1080, 24.0);
                let wgsl = validate_all_builtin_wgsl_shaders();
                self.cpl_preview = cpl;
                self.mastering_status = format!(
                    "準拠監査 passed={} | XYZ12={} | CPL/PKL/AM=({}/{}/{}B) | 全 {} WGSL valid={}",
                    audit.passed,
                    audit.xyz_d65_12bit_verified,
                    self.cpl_preview.len(),
                    pkl.len(),
                    am.len(),
                    wgsl.len(),
                    wgsl.iter().all(|w| w.valid)
                );
            }
        });

        ui.colored_label(egui::Color32::LIGHT_GREEN, &self.mastering_status);
        if !self.cpl_preview.is_empty() {
            ui.collapsing("SMPTE CPL XML プレビュー", |ui| {
                ui.monospace(&self.cpl_preview);
            });
        }
        dirty
    }

    /// #92: 耐量子署名 ＆ 自己修復パリティ付き長期保存アーカイブ
    pub fn ui_pq_parity_archive_tab(
        &mut self,
        ui: &mut egui::Ui,
        session: &SharedEditorSession,
    ) -> bool {
        self.ensure_synced(session);
        let mut dirty = false;

        ui.heading("🛡 耐量子署名（WOTS+）＆ 自己修復パリティ（GF(2^8) RS）50 年アーカイブ (#92)");
        ui.label(
            "ハッシュベース耐量子署名（Winternitz OTS+ SHA-256）と GF(2^8) Reed-Solomon 自己修復パリティを付与し、複数シャード欠損からの完全復元を保証します。",
        );
        ui.separator();

        ui.horizontal(|ui| {
            ui.checkbox(
                &mut self.pq_draft.enabled,
                "耐量子長期アーカイブシールを有効化",
            );
            egui::ComboBox::from_id_salt("v180_pq_scheme")
                .selected_text(self.pq_draft.scheme.display_name())
                .show_ui(ui, |ui| {
                    for &s in PqSignatureScheme::ALL {
                        ui.selectable_value(&mut self.pq_draft.scheme, s, s.display_name());
                    }
                });
        });

        ui.horizontal(|ui| {
            ui.label("保存年数:");
            ui.add(egui::DragValue::new(&mut self.pq_draft.retention_years).range(5..=200));
            ui.label("データシャード:");
            ui.add(egui::DragValue::new(&mut self.pq_draft.data_shards).range(2..=16));
            ui.label("パリティシャード:");
            ui.add(egui::DragValue::new(&mut self.pq_draft.parity_shards).range(1..=8));
        });

        ui.horizontal(|ui| {
            ui.label("鍵シード:");
            ui.add(
                egui::TextEdit::singleline(&mut self.pq_seed_input)
                    .password(true)
                    .desired_width(200.0),
            );
            if ui.button("🛡 耐量子署名 ＆ RS 自己修復テスト実行（1-Undo）").clicked() {
                let (proj_name, proj_hash) = session
                    .lock()
                    .map(|g| {
                        let bytes = encode_project_fastbin(&g.project).unwrap_or_default();
                        (g.project.name.clone(), sha256_hex(&bytes))
                    })
                    .unwrap_or_else(|_| ("Project".into(), sha256_hex(b"fallback")));
                let manifest = build_50_year_repro_manifest_json(
                    &proj_name,
                    &self.pq_draft,
                    &[("project.json".to_string(), proj_hash)],
                );
                let (kp, sig) =
                    pq_wots_keygen_and_sign(self.pq_seed_input.as_bytes(), manifest.as_bytes());
                let sig_ok = pq_wots_verify(&kp.public_key_hex, manifest.as_bytes(), &sig);
                let k = self.pq_draft.data_shards as usize;
                let m = self.pq_draft.parity_shards as usize;
                let bundle = encode_gf256_rs_parity_archive(manifest.as_bytes(), k, m);
                let drop_n = m.min(k);
                let surviving: Vec<usize> = (drop_n..(k + m)).take(k).collect();
                let heal_ok = recover_gf256_rs_parity_archive(&bundle, &surviving)
                    .map(|rec| rec == manifest.as_bytes())
                    .unwrap_or(false);

                self.pq_draft.enabled = true;
                self.pq_draft.last_public_key_hex = kp.public_key_hex;
                self.pq_draft.last_manifest_sha256 = sig.manifest_sha256_hex;
                self.pq_draft.last_verified_ok = sig_ok && heal_ok;
                self.pq_manifest_preview = manifest;

                if exec_gui(
                    session,
                    EditCommand::SetPqArchive {
                        pq_archive: self.pq_draft.clone(),
                    },
                ) {
                    self.pq_status = format!(
                        "WOTS+ 署名検証={} | RS({}+{}) {} 本消失自己修復={} | {}年保存マニフェスト生成済",
                        sig_ok, k, m, drop_n, heal_ok, self.pq_draft.retention_years
                    );
                    dirty = true;
                }
            }
        });

        ui.colored_label(egui::Color32::LIGHT_GREEN, &self.pq_status);
        if !self.pq_manifest_preview.is_empty() {
            ui.collapsing("50 年再現環境マニフェスト JSON", |ui| {
                ui.monospace(&self.pq_manifest_preview);
            });
        }
        dirty
    }
}

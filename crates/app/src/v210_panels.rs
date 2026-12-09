//! v21.0「Collaborative Live Production Cloud-Free OS & Hardware Ecosystem 2.0」（#101〜#104）Studio Hub パネル
//!
//! - **#101** `ui_lan_render_fabric_tab`: 分散型 LAN マルチマシン GPU レンダーファブリック
//! - **#102** `ui_ar_live_studio_tab`: リアルタイム AR ライブスタジオ（クロマキー不要＋3D 仮想セット・第 19 WGSL）
//! - **#103** `ui_stage_dmx_ltc_tab`: 双方向 OSC / MIDI / DMX512 舞台照明 ＆ SMPTE LTC タイムコード同期
//! - **#104** `ui_pro_qc_scopes_tab`: プロフェッショナル QC スコープ群（CIE 1931 / 3D LUT / 位相相関 / 4x True Peak）

use eframe::egui;
use ve_core::{
    CommandSource, EditCommand, GamutStandard, LanFabricNodeStatus, VirtualSetTheme,
    analyze_pro_qc_scopes, estimate_keyless_foreground_matte, generate_dmx_artnet_and_osc_frame,
    schedule_lan_render_tiles, synthesize_smpte_ltc_pcm,
};
use ve_mcp::SharedEditorSession;
use ve_render::{AR_LIVE_STUDIO_V210_WGSL, validate_all_builtin_wgsl_shaders, validate_wgsl};

fn exec_gui(session: &SharedEditorSession, cmd: EditCommand, coalesce: Option<&str>) -> bool {
    let Ok(mut guard) = session.lock() else {
        return false;
    };
    let s = &mut *guard;
    s.bus
        .execute(&mut s.project, cmd, CommandSource::Gui, coalesce)
        .is_ok()
}

/// v21.0 #101〜#104 スタジオパネル状態
pub struct V210PanelsState {
    pub fabric_frame_w: u32,
    pub fabric_frame_h: u32,
    pub fabric_sim_failover: bool,
    pub fabric_status: String,

    pub ar_status: String,

    pub dmx_preview_time_sec: f64,
    pub dmx_status: String,

    pub qc_invert_phase_test: bool,
    pub qc_status: String,
}

impl Default for V210PanelsState {
    fn default() -> Self {
        Self {
            fabric_frame_w: 3840,
            fabric_frame_h: 2160,
            fabric_sim_failover: false,
            fabric_status: "LAN GPU タイル分割・耐障害再割当・SHA-256 結合検証待機中".into(),
            ar_status: "第 19 本目 WGSL (AR_LIVE_STUDIO_V210_WGSL) ＆ 3D 仮想セット待機中".into(),
            dmx_preview_time_sec: 5.0,
            dmx_status: "Art-Net DMX512 (530B) / OSC / MIDI CC / SMPTE LTC 48kHz 待機中".into(),
            qc_invert_phase_test: false,
            qc_status: "CIE 1931 ガモット・3D LUT・位相相関・4x True Peak (dBTP) 待機中".into(),
        }
    }
}

impl V210PanelsState {
    /// #101: 分散型 LAN マルチマシン GPU レンダーファブリック タブ
    pub fn ui_lan_render_fabric_tab(
        &mut self,
        ui: &mut egui::Ui,
        session: &SharedEditorSession,
    ) -> bool {
        let mut cfg = session
            .lock()
            .ok()
            .and_then(|s| {
                s.project
                    .active_scene()
                    .map(|sc| sc.lan_render_fabric.clone())
            })
            .unwrap_or_default();

        ui.heading("🌐 分散型 LAN マルチマシン GPU レンダーファブリック (#101)");
        ui.label("LAN 内 GPU ノードのハートビート＆性能スコアに応じて 4K/8K フレームをタイル分割し、離脱時は自動再割当＆SHA-256 検証します。");
        ui.separator();

        let mut dirty = false;
        dirty |= ui
            .checkbox(&mut cfg.enabled, "LAN レンダーファブリックを有効化")
            .changed();
        dirty |= ui
            .checkbox(&mut cfg.hud_overlay, "プレビュー上にタイル分割 HUD を表示")
            .changed();
        dirty |= ui
            .checkbox(
                &mut cfg.verify_sha256,
                "タイル結合 SHA-256 整合検証を有効化",
            )
            .changed();

        ui.horizontal(|ui| {
            ui.label("タイル列数:");
            dirty |= ui
                .add(egui::Slider::new(&mut cfg.tile_cols, 1..=8))
                .changed();
            ui.label("タイル行数:");
            dirty |= ui
                .add(egui::Slider::new(&mut cfg.tile_rows, 1..=8))
                .changed();
        });

        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.fabric_frame_w, 1920, "1080p");
            if self.fabric_frame_w == 1920 {
                self.fabric_frame_h = 1080;
            }
            ui.selectable_value(&mut self.fabric_frame_w, 3840, "4K UHD");
            if self.fabric_frame_w == 3840 {
                self.fabric_frame_h = 2160;
            }
            ui.selectable_value(&mut self.fabric_frame_w, 7680, "8K UHD");
            if self.fabric_frame_w == 7680 {
                self.fabric_frame_h = 4320;
            }
            ui.checkbox(
                &mut self.fabric_sim_failover,
                "ノード離脱フェイルオーバー試験",
            );
        });

        if ui
            .button("🚀 タイル分割計画 ＆ 耐障害再割当 ＋ SHA-256 結合検証を実行")
            .clicked()
        {
            let mut sim_cfg = cfg.clone();
            if self.fabric_sim_failover && sim_cfg.nodes.len() >= 2 {
                sim_cfg.nodes[1].status = LanFabricNodeStatus::Offline;
                sim_cfg.nodes[1].last_heartbeat_ms = 0;
            }
            let plan = schedule_lan_render_tiles(
                &sim_cfg,
                self.fabric_frame_w,
                self.fabric_frame_h,
                2_000,
                1,
            );
            self.fabric_status = format!(
                "{}x{} / 全 {} タイル / 稼働 {} ノード（離脱 {}・再割当 {}）/ 推定 {:.2}x / SHA-256={}",
                plan.frame_width,
                plan.frame_height,
                plan.total_tiles,
                plan.active_nodes,
                plan.offline_nodes,
                plan.reassigned_tiles,
                plan.estimated_speedup,
                if plan.sha256_verified { "OK" } else { "NG" }
            );
            cfg.enabled = true;
            dirty = true;
        }

        let mut changed = false;
        if dirty {
            cfg.sanitize();
            changed = exec_gui(
                session,
                EditCommand::SetLanRenderFabric {
                    lan_render_fabric: cfg,
                },
                Some("v210_lan_fabric"),
            );
        }

        ui.separator();
        ui.label(egui::RichText::new(&self.fabric_status).monospace());
        changed
    }

    /// #102: リアルタイム AR ライブスタジオ タブ
    pub fn ui_ar_live_studio_tab(
        &mut self,
        ui: &mut egui::Ui,
        session: &SharedEditorSession,
    ) -> bool {
        let mut cfg = session
            .lock()
            .ok()
            .and_then(|s| s.project.active_scene().map(|sc| sc.ar_live_studio.clone()))
            .unwrap_or_default();

        ui.heading("🎬 リアルタイム AR ライブスタジオ（クロマキー不要＋3D 仮想セット）(#102)");
        ui.label("クロマキー不要の決定論前景分離・スピル抑制・仮想カメラ連動 3D セット合成および第 19 本目 WGSL シェーダーを制御します。");
        ui.separator();

        let mut dirty = false;
        dirty |= ui
            .checkbox(&mut cfg.enabled, "AR ライブスタジオ合成を有効化")
            .changed();
        dirty |= ui
            .checkbox(
                &mut cfg.virtual_monitor_enabled,
                "仮想スタジオモニター埋め込み",
            )
            .changed();
        dirty |= ui
            .checkbox(&mut cfg.show_matte_pip, "前景マット PiP プレビューを表示")
            .changed();

        ui.horizontal(|ui| {
            ui.label("3D セットテーマ:");
            egui::ComboBox::from_id_salt("v210_ar_theme")
                .selected_text(format!("{:?}", cfg.theme))
                .show_ui(ui, |ui| {
                    for (t, lbl) in [
                        (VirtualSetTheme::NewsBroadcastDesk, "ニュース報道デスク"),
                        (
                            VirtualSetTheme::CyberEsportsArena,
                            "サイバー eSports アリーナ",
                        ),
                        (VirtualSetTheme::MinimalistLoft, "ミニマリスト・ロフト"),
                        (VirtualSetTheme::SciFiCommandBridge, "SF コマンドブリッジ"),
                    ] {
                        if ui.selectable_value(&mut cfg.theme, t, lbl).changed() {
                            dirty = true;
                        }
                    }
                });
        });

        dirty |= ui
            .add(egui::Slider::new(&mut cfg.matte_threshold, 0.05..=0.95).text("前景マット閾値"))
            .changed();
        dirty |= ui
            .add(egui::Slider::new(&mut cfg.edge_feather, 0.0..=1.0).text("エッジフェザー"))
            .changed();
        dirty |= ui
            .add(egui::Slider::new(&mut cfg.spill_suppression, 0.0..=1.0).text("スピル抑制"))
            .changed();
        dirty |= ui
            .add(egui::Slider::new(&mut cfg.camera_yaw_deg, -45.0..=45.0).text("仮想カメラ Yaw°"))
            .changed();
        dirty |= ui
            .add(
                egui::Slider::new(&mut cfg.camera_pitch_deg, -25.0..=25.0)
                    .text("仮想カメラ Pitch°"),
            )
            .changed();

        if ui
            .button("🧪 前景マット診断 ＆ 全 24 WGSL Naga 静的検証")
            .clicked()
        {
            let (w, h) = (32usize, 18usize);
            let mut luma = vec![0.10f32; w * h];
            let mut sat = vec![0.06f32; w * h];
            for y in 4..15 {
                for x in 10..22 {
                    luma[y * w + x] = 0.82;
                    sat[y * w + x] = 0.48;
                }
            }
            let (_, rep) = estimate_keyless_foreground_matte(&luma, &sat, w, h, &cfg);
            let v210_ok = validate_wgsl(AR_LIVE_STUDIO_V210_WGSL).is_ok();
            let all = validate_all_builtin_wgsl_shaders();
            self.ar_status = format!(
                "前景比 {:.1}% / 信頼度 {:.2} / 第19 WGSL={} / 全 {} 本 WGSL 検証={}",
                rep.foreground_ratio * 100.0,
                rep.matte_confidence,
                if v210_ok { "PASS" } else { "FAIL" },
                all.len(),
                if all.iter().all(|c| c.valid) {
                    "ALL OK"
                } else {
                    "ERR"
                }
            );
            cfg.enabled = true;
            dirty = true;
        }

        let mut changed = false;
        if dirty {
            cfg.sanitize();
            changed = exec_gui(
                session,
                EditCommand::SetArLiveStudio {
                    ar_live_studio: cfg,
                },
                Some("v210_ar_studio"),
            );
        }

        ui.separator();
        ui.label(egui::RichText::new(&self.ar_status).monospace());
        changed
    }

    /// #103: 双方向 OSC / MIDI / DMX512 舞台照明 ＆ SMPTE LTC 同期タブ
    pub fn ui_stage_dmx_ltc_tab(
        &mut self,
        ui: &mut egui::Ui,
        session: &SharedEditorSession,
    ) -> bool {
        let mut cfg = session
            .lock()
            .ok()
            .and_then(|s| {
                s.project
                    .active_scene()
                    .map(|sc| sc.stage_lighting_sync.clone())
            })
            .unwrap_or_default();

        ui.heading("🎛 双方向 OSC / MIDI / DMX512 舞台照明 ＆ SMPTE LTC 同期 (#103)");
        ui.label("タイムラインのビート・映像色から Art-Net DMX512 パケット・OSC・MIDI CC・SMPTE 12M LTC 音声波形を生成します。");
        ui.separator();

        let mut dirty = false;
        dirty |= ui
            .checkbox(&mut cfg.enabled, "舞台照明 / タイムコード同期を有効化")
            .changed();
        dirty |= ui
            .checkbox(
                &mut cfg.color_reactive,
                "タイムライン代表色に RGB 照明を追従",
            )
            .changed();
        dirty |= ui
            .checkbox(&mut cfg.show_dmx_hud, "DMX512 ＆ LTC 波形 HUD を表示")
            .changed();

        dirty |= ui
            .add(egui::Slider::new(&mut cfg.beat_bpm, 40.0..=240.0).text("BPM"))
            .changed();
        dirty |= ui
            .add(egui::Slider::new(&mut cfg.ltc_level_db, -24.0..=-3.0).text("LTC 出力 dBFS"))
            .changed();
        ui.add(egui::Slider::new(&mut self.dmx_preview_time_sec, 0.0..=120.0).text("試験時刻 (s)"));

        if ui
            .button("📡 Art-Net DMX512 パケット ＋ OSC/MIDI ＋ SMPTE LTC 波形を生成検証")
            .clicked()
        {
            let dmx = generate_dmx_artnet_and_osc_frame(
                &cfg,
                self.dmx_preview_time_sec,
                [0.9, 0.45, 0.25],
                1,
            );
            let (_, ltc) = synthesize_smpte_ltc_pcm(&cfg, self.dmx_preview_time_sec, 48_000, 2);
            self.dmx_status = format!(
                "TC {} / Art-Net {}B / OSC {}件 / MIDI CC {}件 / LTC {} samples (sync={})",
                dmx.smpte_tc,
                dmx.artnet_packet_bytes.len(),
                dmx.osc_messages.len(),
                dmx.midi_cc_events.len(),
                ltc.num_samples,
                if ltc.sync_word_valid { "OK" } else { "NG" }
            );
            cfg.enabled = true;
            dirty = true;
        }

        let mut changed = false;
        if dirty {
            cfg.sanitize();
            changed = exec_gui(
                session,
                EditCommand::SetStageLightingSync {
                    stage_lighting_sync: cfg,
                },
                Some("v210_stage_dmx"),
            );
        }

        ui.separator();
        ui.label(egui::RichText::new(&self.dmx_status).monospace());
        changed
    }

    /// #104: プロフェッショナル QC スコープ群タブ
    pub fn ui_pro_qc_scopes_tab(
        &mut self,
        ui: &mut egui::Ui,
        session: &SharedEditorSession,
    ) -> bool {
        let mut cfg = session
            .lock()
            .ok()
            .and_then(|s| s.project.active_scene().map(|sc| sc.pro_qc_scopes.clone()))
            .unwrap_or_default();

        ui.heading(
            "🔬 プロフェッショナル QC スコープ群（CIE 1931 / 3D LUT / 位相 / 4x True Peak）(#104)",
        );
        ui.label("Rec.709 / DCI-P3 / Rec.2020 ガモット境界付き CIE 1931 xy 色度図、3D LUT 格子変形、L/R 位相相関、4x True Peak を統合計測します。");
        ui.separator();

        let mut dirty = false;
        dirty |= ui
            .checkbox(&mut cfg.enabled, "Pro QC スコープ HUD を有効化")
            .changed();
        ui.horizontal(|ui| {
            dirty |= ui
                .checkbox(&mut cfg.show_cie1931_diagram, "CIE 1931 色度図")
                .changed();
            dirty |= ui
                .checkbox(&mut cfg.show_lut_cube_slice, "3D LUT スライス")
                .changed();
            dirty |= ui
                .checkbox(&mut cfg.show_audio_phase_lissajous, "位相相関")
                .changed();
            dirty |= ui
                .checkbox(&mut cfg.show_true_peak_meter, "4x True Peak")
                .changed();
        });

        ui.horizontal(|ui| {
            ui.label("基準ガモット:");
            egui::ComboBox::from_id_salt("v210_qc_gamut")
                .selected_text(format!("{:?}", cfg.target_gamut))
                .show_ui(ui, |ui| {
                    for (g, lbl) in [
                        (GamutStandard::Rec709, "Rec.709 (HD)"),
                        (GamutStandard::DciP3, "DCI-P3 (Cinema)"),
                        (GamutStandard::Rec2020, "Rec.2020 (HDR UHD)"),
                    ] {
                        if ui.selectable_value(&mut cfg.target_gamut, g, lbl).changed() {
                            dirty = true;
                        }
                    }
                });
        });

        dirty |= ui
            .add(
                egui::Slider::new(&mut cfg.true_peak_limit_dbtp, -6.0..=0.0)
                    .text("True Peak 上限 (dBTP)"),
            )
            .changed();
        dirty |= ui
            .add(egui::Slider::new(&mut cfg.lut_warmth_shift, -0.5..=0.5).text("LUT 暖色シフト"))
            .changed();
        dirty |= ui
            .add(egui::Slider::new(&mut cfg.lut_contrast_gain, 0.5..=2.0).text("LUT コントラスト"))
            .changed();
        ui.checkbox(
            &mut self.qc_invert_phase_test,
            "逆相アラート試験（R ch 反転）",
        );

        if ui
            .button("🔬 CIE 1931 ガモット・3D LUT・位相相関・4x True Peak 一括計測")
            .clicked()
        {
            let pixels = vec![[0.80, 0.25, 0.15], [0.20, 0.72, 0.28], [0.14, 0.22, 0.86]];
            let mut left = Vec::with_capacity(128);
            let mut right = Vec::with_capacity(128);
            for i in 0..128 {
                let s = ((i as f32) * 0.22).sin() * 0.52;
                left.push(s);
                right.push(if self.qc_invert_phase_test { -s } else { s });
            }
            let rep = analyze_pro_qc_scopes(&pixels, &left, &right, &cfg);
            self.qc_status = format!(
                "{:?} / 色域外 {:.1}% / LUT ΔE {:.1} / 位相 {:.2} ({}) / 4x TP {:.2} dBTP ({})",
                rep.target_gamut,
                rep.out_of_gamut_ratio * 100.0,
                rep.lut_max_delta_e,
                rep.audio_phase_correlation,
                if rep.mono_compatible {
                    "MONO OK"
                } else {
                    "OUT-OF-PHASE"
                },
                rep.true_peak_4x_dbtp,
                if rep.true_peak_pass { "PASS" } else { "CLIP" }
            );
            cfg.enabled = true;
            dirty = true;
        }

        let mut changed = false;
        if dirty {
            cfg.sanitize();
            changed = exec_gui(
                session,
                EditCommand::SetProQcScopes { pro_qc_scopes: cfg },
                Some("v210_pro_qc"),
            );
        }

        ui.separator();
        ui.label(egui::RichText::new(&self.qc_status).monospace());
        changed
    }
}

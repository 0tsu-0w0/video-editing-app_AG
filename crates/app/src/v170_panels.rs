//! v17.0 #85〜#88 Pro Broadcast, Live Motion & Cloud-Free Mesh スタジオパネル
//!
//! - **#85** `ui_broadcast_lan_bus_tab`: NDI / SMPTE ST 2110 互換 LAN 低遅延ビデオ＆オーディオバス（PTP 同期・SDP マニフェスト・第 15 WGSL 検証・UDP ループバック）
//! - **#86** `ui_live_multilingual_captions_tab`: ライブ字幕リアルタイム翻訳 ＆ 多言語同時焼込配信（オフライン用語集・逐次取込・WebVTT 書き出し）
//! - **#87** `ui_p2p_e2ee_mesh_voice_tab`: P2P E2EE アセット差分同期 ＆ ライブカーソル音声通話（ChaCha20+HMAC-SHA256 検証・μ-law VAD）
//! - **#88** `ui_hardware_color_panel_tab`: Euphonix / Tangent 互換ハードウェアカラーパネルマッピング（3-Way トラックボール操作シミュレーション・Tangent XML・EuCon LED 返送）

use eframe::egui;
use ve_core::{
    BroadcastBusConfig, BroadcastPixelFormat, BroadcastTransportProtocol, ColorPanelControlKind,
    ColorPanelMappingConfig, ColorPanelPage, ColorPanelProtocol, ColorPanelSurfaceEvent,
    CommandSource, EditCommand, GlossaryTerm, LiveCaptionLanguage, LiveMultilingualCaptionConfig,
    P2pMeshCollabConfig, build_color_panel_grade_command, compute_broadcast_bus_telemetry,
    decode_eucon_led_feedback_packet, decode_lan_voice_frame_mulaw, decrypt_e2ee_chunk,
    derive_mesh_session_key, diff_missing_asset_chunks, encode_eucon_led_feedback_packet,
    encode_lan_voice_frame_mulaw, encode_tangent_hub_xml_map, encrypt_e2ee_chunk,
    evaluate_voice_vad_db, export_live_stream_webvtt, generate_st2110_sdp_manifest,
    ingest_live_audio_chunk_caption, split_asset_to_sync_chunks, verify_broadcast_udp_loopback,
};
use ve_mcp::SharedEditorSession;
use ve_render::{
    LinearImage, LinearPremul, pack_linear_frame_to_st2110_uyvy422,
    validate_all_builtin_wgsl_shaders,
};

fn exec_gui(session: &SharedEditorSession, cmd: EditCommand) -> bool {
    let Ok(mut guard) = session.lock() else {
        return false;
    };
    let s = &mut *guard;
    s.bus
        .execute(&mut s.project, cmd, CommandSource::Gui, None)
        .is_ok()
}

/// v17.0 #85〜#88 Pro Broadcast & Cloud-Free Mesh パネル状態
pub struct V170PanelsState {
    // #85 Broadcast LAN Bus
    pub bus_draft: BroadcastBusConfig,
    pub bus_status: String,
    pub sdp_preview: String,
    // #86 Live Multilingual Captions
    pub caption_draft: LiveMultilingualCaptionConfig,
    pub caption_input_text: String,
    pub caption_speaker: String,
    pub glossary_src: String,
    pub glossary_dst: String,
    pub glossary_lang: LiveCaptionLanguage,
    pub webvtt_preview: String,
    pub caption_status: String,
    // #87 P2P E2EE Mesh & Voice
    pub mesh_draft: P2pMeshCollabConfig,
    pub mesh_passphrase_input: String,
    pub mesh_status: String,
    // #88 Hardware Color Panel
    pub panel_draft: ColorPanelMappingConfig,
    pub panel_dx: f32,
    pub panel_dy: f32,
    pub panel_ring: f32,
    pub panel_xml_preview: String,
    pub panel_status: String,
    synced_once: bool,
}

impl Default for V170PanelsState {
    fn default() -> Self {
        Self {
            bus_draft: BroadcastBusConfig::default(),
            bus_status:
                "NDI / SMPTE ST 2110-20/30 LAN バス（PTP IEEE 1588-2008 ＆ 第 15 WGSL UYVY パック）"
                    .into(),
            sdp_preview: String::new(),
            caption_draft: LiveMultilingualCaptionConfig::default(),
            caption_input_text: "こんにちは、ライブ配信を開始します".into(),
            caption_speaker: "Host".into(),
            glossary_src: "タイムライン".into(),
            glossary_dst: "Timeline".into(),
            glossary_lang: LiveCaptionLanguage::En,
            webvtt_preview: String::new(),
            caption_status: "オフライン用語集＋放送辞書で多言語同時焼込＆WebVTT 配信".into(),
            mesh_draft: P2pMeshCollabConfig::default(),
            mesh_passphrase_input: "studio-offline-e2ee-key".into(),
            mesh_status: "ChaCha20+HMAC-SHA256 E2EE 差分チャンク同期＆G.711 μ-law LAN 通話".into(),
            panel_draft: ColorPanelMappingConfig::default(),
            panel_dx: 0.25,
            panel_dy: 0.0,
            panel_ring: 0.15,
            panel_xml_preview: String::new(),
            panel_status: "Euphonix EuCon / Tangent Hub 3-Way トラックボール双方向マッピング"
                .into(),
            synced_once: false,
        }
    }
}

impl V170PanelsState {
    fn ensure_synced(&mut self, session: &SharedEditorSession) {
        if self.synced_once {
            return;
        }
        if let Ok(guard) = session.lock()
            && let Some(scene) = guard.project.active_scene()
        {
            self.bus_draft = scene.broadcast_bus.clone();
            self.caption_draft = scene.live_multilingual_captions.clone();
            self.mesh_draft = scene.p2p_mesh_collab.clone();
            self.panel_draft = scene.color_panel_mapping.clone();
            self.synced_once = true;
        }
    }

    /// #85: NDI / SMPTE ST 2110 互換 LAN 低遅延ビデオ＆オーディオバス
    pub fn ui_broadcast_lan_bus_tab(
        &mut self,
        ui: &mut egui::Ui,
        session: &SharedEditorSession,
    ) -> bool {
        self.ensure_synced(session);
        let mut dirty = false;

        ui.heading("📡 NDI / SMPTE ST 2110 互換 LAN 低遅延ビデオ＆オーディオバス (#85)");
        ui.label(
            "PTP IEEE 1588-2008 ゲンロック同期・CRC-32 フレームパケット・RFC 4566 SDP マニフェストおよび第 15 WGSL（BROADCAST_YUV_PACK_V170_WGSL）を制御します。",
        );
        ui.separator();

        ui.horizontal(|ui| {
            ui.checkbox(&mut self.bus_draft.enabled, "放送 LAN バスを有効化");
            ui.checkbox(
                &mut self.bus_draft.show_broadcast_hud,
                "セーフガイド・タリー・PTP HUD 表示",
            );
            ui.checkbox(&mut self.bus_draft.ptp_clock.locked, "PTP ゲンロック同期");
        });

        ui.horizontal(|ui| {
            ui.label("伝送プロトコル:");
            egui::ComboBox::from_id_salt("v170_bus_proto")
                .selected_text(self.bus_draft.protocol.display_name())
                .show_ui(ui, |ui| {
                    for &p in BroadcastTransportProtocol::ALL {
                        ui.selectable_value(&mut self.bus_draft.protocol, p, p.display_name());
                    }
                });
            ui.label("ピクセル形式:");
            egui::ComboBox::from_id_salt("v170_bus_pixfmt")
                .selected_text(format!("{:?}", self.bus_draft.pixel_format))
                .show_ui(ui, |ui| {
                    for &pf in BroadcastPixelFormat::ALL {
                        ui.selectable_value(
                            &mut self.bus_draft.pixel_format,
                            pf,
                            format!("{pf:?}"),
                        );
                    }
                });
        });

        ui.horizontal(|ui| {
            ui.label("許容ジッター(ms):");
            ui.add(egui::Slider::new(
                &mut self.bus_draft.max_jitter_ms,
                0.5..=25.0,
            ));
            ui.label("PTP Domain:");
            ui.add(egui::DragValue::new(&mut self.bus_draft.ptp_clock.domain).range(0..=127));
        });

        ui.horizontal(|ui| {
            if ui.button("💾 放送バス設定を適用（1-Undo）").clicked()
                && exec_gui(
                    session,
                    EditCommand::SetBroadcastBus {
                        broadcast_bus: self.bus_draft.clone(),
                    },
                )
            {
                self.bus_status = format!(
                    "適用完了: {} / {:?} / PTP Lock={}",
                    self.bus_draft.protocol.display_name(),
                    self.bus_draft.pixel_format,
                    self.bus_draft.ptp_clock.locked
                );
                dirty = true;
            }

            if ui
                .button("🧪 UDP ループバック CRC-32 ＋ SDP ＋ 全 17 WGSL 検証")
                .clicked()
            {
                let sample = LinearImage::new(
                    16,
                    16,
                    LinearPremul {
                        r: 0.4,
                        g: 0.3,
                        b: 0.2,
                        a: 1.0,
                    },
                );
                let uyvy = pack_linear_frame_to_st2110_uyvy422(&sample);
                let tel = compute_broadcast_bus_telemetry(&self.bus_draft, 1.0);
                self.sdp_preview = generate_st2110_sdp_manifest(&self.bus_draft);
                let wgsl = validate_all_builtin_wgsl_shaders();
                let wgsl_ok = wgsl.iter().all(|w| w.valid);
                match verify_broadcast_udp_loopback(&self.bus_draft, 1.0, &uyvy[..64]) {
                    Ok(hdr) => {
                        self.bus_status = format!(
                            "UDP 検証 OK (CRC32={:#010x}) | 帯域 {:.2} Gbps / 遅延 {:.2} ms | 全 {} WGSL 検証={}",
                            hdr.payload_crc32,
                            tel.video_bitrate_gbps,
                            tel.estimated_latency_ms,
                            wgsl.len(),
                            wgsl_ok
                        );
                    }
                    Err(e) => {
                        self.bus_status = format!("UDP 検証エラー: {e}");
                    }
                }
            }
        });

        ui.colored_label(egui::Color32::LIGHT_GREEN, &self.bus_status);
        if !self.sdp_preview.is_empty() {
            ui.collapsing("RFC 4566 SMPTE ST 2110 SDP マニフェスト", |ui| {
                ui.monospace(&self.sdp_preview);
            });
        }
        dirty
    }

    /// #86: ライブ字幕リアルタイム翻訳 ＆ 多言語同時焼込配信
    pub fn ui_live_multilingual_captions_tab(
        &mut self,
        ui: &mut egui::Ui,
        session: &SharedEditorSession,
    ) -> bool {
        self.ensure_synced(session);
        let mut dirty = false;

        ui.heading("🌐 ライブ字幕リアルタイム翻訳 ＆ 多言語同時焼込配信 (#86)");
        ui.label(
            "音声チャンク字幕を取り込み、オフライン用語集＋放送辞書で多言語同時焼込＆配信先別 WebVTT を出力します。",
        );
        ui.separator();

        ui.horizontal(|ui| {
            ui.checkbox(
                &mut self.caption_draft.enabled,
                "多言語ライブ字幕焼込を有効化",
            );
            ui.checkbox(&mut self.caption_draft.auto_translate, "オフライン自動翻訳");
            ui.checkbox(
                &mut self.caption_draft.split_preview_all_streams,
                "全言語同時プレビュー焼込",
            );
        });

        ui.horizontal(|ui| {
            ui.label("発話者:");
            ui.add(egui::TextEdit::singleline(&mut self.caption_speaker).desired_width(80.0));
            ui.label("ライブ字幕入力:");
            ui.add(egui::TextEdit::singleline(&mut self.caption_input_text).desired_width(240.0));
            if ui.button("➕ 逐次取込＆多言語翻訳").clicked() {
                let start_sec = session
                    .lock()
                    .map(|g| g.playhead.as_seconds())
                    .unwrap_or(0.0);
                let seg = ingest_live_audio_chunk_caption(
                    &mut self.caption_draft,
                    start_sec,
                    start_sec + 4.0,
                    self.caption_speaker.clone(),
                    self.caption_input_text.clone(),
                );
                self.caption_draft.enabled = true;
                self.webvtt_preview = export_live_stream_webvtt(&self.caption_draft, 1);
                self.caption_status = format!(
                    "セグメント #{} 取込完了（EN: {}）",
                    seg.id,
                    seg.translations.get("en").cloned().unwrap_or_default()
                );
                if exec_gui(
                    session,
                    EditCommand::SetLiveMultilingualCaptions {
                        live_multilingual_captions: self.caption_draft.clone(),
                    },
                ) {
                    dirty = true;
                }
            }
        });

        ui.horizontal(|ui| {
            ui.label("用語集追加:");
            ui.add(egui::TextEdit::singleline(&mut self.glossary_src).desired_width(110.0));
            ui.label("→");
            ui.add(egui::TextEdit::singleline(&mut self.glossary_dst).desired_width(110.0));
            egui::ComboBox::from_id_salt("v170_gloss_lang")
                .selected_text(self.glossary_lang.display_name())
                .show_ui(ui, |ui| {
                    for &l in LiveCaptionLanguage::ALL {
                        ui.selectable_value(&mut self.glossary_lang, l, l.display_name());
                    }
                });
            if ui.button("用語登録").clicked() && !self.glossary_src.trim().is_empty() {
                self.caption_draft.glossary.push(GlossaryTerm {
                    source: self.glossary_src.trim().to_string(),
                    target_lang: self.glossary_lang,
                    translation: self.glossary_dst.trim().to_string(),
                });
                self.caption_status = format!(
                    "用語集登録: {} -> {} ({})",
                    self.glossary_src,
                    self.glossary_dst,
                    self.glossary_lang.code()
                );
            }
        });

        ui.horizontal(|ui| {
            if ui.button("💾 多言語字幕設定を適用（1-Undo）").clicked()
                && exec_gui(
                    session,
                    EditCommand::SetLiveMultilingualCaptions {
                        live_multilingual_captions: self.caption_draft.clone(),
                    },
                )
            {
                self.caption_status = format!(
                    "適用完了: {} ストリーム / {} セグメント",
                    self.caption_draft.targets.len(),
                    self.caption_draft.segments.len()
                );
                dirty = true;
            }
            if ui.button("📄 Global EN WebVTT プレビュー生成").clicked() {
                self.webvtt_preview = export_live_stream_webvtt(&self.caption_draft, 1);
            }
        });

        ui.colored_label(egui::Color32::LIGHT_GREEN, &self.caption_status);
        if !self.webvtt_preview.is_empty() {
            ui.collapsing("WebVTT 出力プレビュー", |ui| {
                ui.monospace(&self.webvtt_preview);
            });
        }
        dirty
    }

    /// #87: P2P E2EE アセット同期 ＆ ライブカーソル音声通話
    pub fn ui_p2p_e2ee_mesh_voice_tab(
        &mut self,
        ui: &mut egui::Ui,
        session: &SharedEditorSession,
    ) -> bool {
        self.ensure_synced(session);
        let mut dirty = false;

        ui.heading("🔐 P2P E2EE アセット差分同期 ＆ ライブカーソル音声通話 (#87)");
        ui.label(
            "クラウド不要の LAN メッシュ協働：ChaCha20+HMAC-SHA256 E2EE 差分チャンク転送・共同編集者カーソル表示・G.711 μ-law 音声通話を統合します。",
        );
        ui.separator();

        ui.horizontal(|ui| {
            ui.checkbox(&mut self.mesh_draft.enabled, "P2P メッシュ協働を有効化");
            ui.checkbox(&mut self.mesh_draft.e2ee_enabled, "E2EE 暗号化必須");
            ui.checkbox(&mut self.mesh_draft.voice_call_enabled, "LAN ボイス通話");
            ui.checkbox(
                &mut self.mesh_draft.show_peer_cursors,
                "プレビュー上にピアカーソル表示",
            );
        });

        ui.horizontal(|ui| {
            ui.label("Room ID:");
            ui.add(egui::TextEdit::singleline(&mut self.mesh_draft.room_id).desired_width(160.0));
            ui.label("セッション鍵パスフレーズ:");
            ui.add(
                egui::TextEdit::singleline(&mut self.mesh_passphrase_input)
                    .password(true)
                    .desired_width(160.0),
            );
        });

        ui.horizontal(|ui| {
            if ui.button("💾 P2P メッシュ設定を適用（1-Undo）").clicked()
                && exec_gui(
                    session,
                    EditCommand::SetP2pMeshCollab {
                        p2p_mesh_collab: self.mesh_draft.clone(),
                    },
                )
            {
                self.mesh_status = format!(
                    "適用完了: Room={} / Peers={} / E2EE={}",
                    self.mesh_draft.room_id,
                    self.mesh_draft.peers.len(),
                    self.mesh_draft.e2ee_enabled
                );
                dirty = true;
            }

            if ui
                .button("🔐 E2EE 差分チャンク同期 ＋ μ-law ボイス VAD 検証")
                .clicked()
            {
                let key =
                    derive_mesh_session_key(&self.mesh_draft.room_id, &self.mesh_passphrase_input);
                let nonce = [0x17u8; 12];
                let sample: Vec<u8> = (0..4096)
                    .map(|i| ((i * 29 + (i >> 8) * 17) & 0xFF) as u8)
                    .collect();
                let chunks = split_asset_to_sync_chunks("assets/shared_proxy.bin", &sample, 2048);
                let remote: Vec<_> = chunks.iter().map(|(m, _)| m.clone()).collect();
                let missing = diff_missing_asset_chunks(&self.mesh_draft.synced_chunks, &remote);
                let mut ok = true;
                for (meta, payload) in &chunks {
                    let ct = encrypt_e2ee_chunk(&key, &nonce, payload);
                    if decrypt_e2ee_chunk(&key, &nonce, &ct).ok().as_deref() != Some(payload) {
                        ok = false;
                    }
                    if !self
                        .mesh_draft
                        .synced_chunks
                        .iter()
                        .any(|c| c.sha256_hex == meta.sha256_hex)
                    {
                        self.mesh_draft.synced_chunks.push(meta.clone());
                    }
                }
                let pcm: Vec<f32> = (0..160).map(|i| ((i as f32) * 0.2).sin() * 0.4).collect();
                let mulaw = encode_lan_voice_frame_mulaw(&pcm);
                let vad = evaluate_voice_vad_db(&decode_lan_voice_frame_mulaw(&mulaw));
                self.mesh_status = format!(
                    "E2EE 往復={} | 差分同期 {} チャンク（計 {}）| μ-law {}B / VAD {:.1} dBFS",
                    ok,
                    missing.len(),
                    self.mesh_draft.synced_chunks.len(),
                    mulaw.len(),
                    vad
                );
            }
        });

        ui.colored_label(egui::Color32::LIGHT_GREEN, &self.mesh_status);
        ui.separator();
        ui.label(format!(
            "接続ピア一覧 ({} 名):",
            self.mesh_draft.peers.len()
        ));
        for peer in &self.mesh_draft.peers {
            ui.label(format!(
                "• {} [{:?}] cursor=({:.2},{:.2}) RTT={:.1}ms voice={} ({:.1} dB)",
                peer.display_name,
                peer.role,
                peer.cursor_norm[0],
                peer.cursor_norm[1],
                peer.rtt_ms,
                if peer.voice_active { "ON" } else { "idle" },
                peer.voice_level_db
            ));
        }
        dirty
    }

    /// #88: Euphonix / Tangent 互換ハードウェアカラーパネルマッピング
    pub fn ui_hardware_color_panel_tab(
        &mut self,
        ui: &mut egui::Ui,
        session: &SharedEditorSession,
    ) -> bool {
        self.ensure_synced(session);
        let mut dirty = false;

        ui.heading("🎛 Euphonix / Tangent 互換ハードウェアカラーパネルマッピング (#88)");
        ui.label(
            "3-Way トラックボール・リング・ダイヤル操作を 1-Undo `SceneColorGrade` へ双方向マッピングし、Tangent Hub XML と EuCon OLED/LED パケットを生成します。",
        );
        ui.separator();

        ui.horizontal(|ui| {
            ui.checkbox(&mut self.panel_draft.enabled, "カラーパネル連携を有効化");
            ui.checkbox(
                &mut self.panel_draft.led_feedback_enabled,
                "LED / プレビュー 3-Way HUD 返送",
            );
        });

        ui.horizontal(|ui| {
            ui.label("プロトコル:");
            egui::ComboBox::from_id_salt("v170_panel_proto")
                .selected_text(self.panel_draft.protocol.display_name())
                .show_ui(ui, |ui| {
                    for &p in ColorPanelProtocol::ALL {
                        ui.selectable_value(&mut self.panel_draft.protocol, p, p.display_name());
                    }
                });
            ui.label("アクティブページ:");
            egui::ComboBox::from_id_salt("v170_panel_page")
                .selected_text(self.panel_draft.active_page.display_name())
                .show_ui(ui, |ui| {
                    for &pg in ColorPanelPage::ALL {
                        ui.selectable_value(
                            &mut self.panel_draft.active_page,
                            pg,
                            pg.display_name(),
                        );
                    }
                });
        });

        ui.horizontal(|ui| {
            ui.label("トラックボール ΔX:");
            ui.add(egui::Slider::new(&mut self.panel_dx, -1.0..=1.0));
            ui.label("ΔY:");
            ui.add(egui::Slider::new(&mut self.panel_dy, -1.0..=1.0));
            ui.label("リング:");
            ui.add(egui::Slider::new(&mut self.panel_ring, -1.0..=1.0));
        });

        ui.horizontal(|ui| {
            for (label, ctrl) in [
                ("🔵 Lift 適用", ColorPanelControlKind::TrackballLift),
                ("🟢 Gamma 適用", ColorPanelControlKind::TrackballGamma),
                ("🟠 Gain 適用", ColorPanelControlKind::TrackballGain),
                ("☀ 露出ダイヤル", ColorPanelControlKind::DialExposure),
            ] {
                if ui.button(label).clicked()
                    && let Ok(mut guard) = session.lock()
                    && let Some(cur_grade) =
                        guard.project.active_scene().map(|s| s.color_grade.clone())
                {
                    self.panel_draft.enabled = true;
                    let ev = ColorPanelSurfaceEvent {
                        control: ctrl,
                        delta_x: self.panel_dx,
                        delta_y: self.panel_dy,
                        ring_delta: self.panel_ring,
                        pressed: false,
                    };
                    let (grade_cmd, fb) =
                        build_color_panel_grade_command(&mut self.panel_draft, &cur_grade, ev);
                    let batch = EditCommand::Batch {
                        label: format!("Color Panel {label}"),
                        commands: vec![
                            grade_cmd,
                            EditCommand::SetColorPanelMapping {
                                color_panel_mapping: self.panel_draft.clone(),
                            },
                        ],
                    };
                    let s = &mut *guard;
                    if s.bus
                        .execute(&mut s.project, batch, CommandSource::Gui, None)
                        .is_ok()
                    {
                        let new_grade = s
                            .project
                            .active_scene()
                            .map(|sc| sc.color_grade.clone())
                            .unwrap_or_default();
                        let pkt = encode_eucon_led_feedback_packet(&self.panel_draft, &new_grade);
                        let eucon_ok = decode_eucon_led_feedback_packet(&pkt).is_ok();
                        self.panel_status = format!(
                            "{} | EuCon LED 返送 {}B (valid={})",
                            fb.status_line,
                            pkt.len(),
                            eucon_ok
                        );
                        dirty = true;
                    }
                }
            }
        });

        ui.horizontal(|ui| {
            if ui.button("💾 カラーパネル設定を保存（1-Undo）").clicked()
                && exec_gui(
                    session,
                    EditCommand::SetColorPanelMapping {
                        color_panel_mapping: self.panel_draft.clone(),
                    },
                )
            {
                self.panel_status = format!(
                    "保存完了: {} ({})",
                    self.panel_draft.protocol.display_name(),
                    self.panel_draft.active_page.display_name()
                );
                dirty = true;
            }
            if ui.button("📄 Tangent Hub XML マップ生成").clicked() {
                self.panel_xml_preview = encode_tangent_hub_xml_map(&self.panel_draft);
                self.panel_status = format!(
                    "Tangent Hub XML 生成完了 ({} bytes / {} バインディング)",
                    self.panel_xml_preview.len(),
                    self.panel_draft.bindings.len()
                );
            }
        });

        ui.colored_label(egui::Color32::LIGHT_GREEN, &self.panel_status);
        if !self.panel_xml_preview.is_empty() {
            ui.collapsing("Tangent Hub XML マッピング定義", |ui| {
                ui.monospace(&self.panel_xml_preview);
            });
        }
        dirty
    }
}

//! v29.0「Pro Chroma Keyer, Continuity AI, DAW Interchange & WebRTC Review」（#133〜#136）Studio Hub パネル
//!
//! - **#133** `ui_pro_chroma_keyer_tab`: プロ・クロマキーヤー＆スピル抑制／エッジデコンタミ（27th WGSL）
//! - **#134** `ui_shot_continuity_tab`: AI ショット連続性チェッカー＆180 度ルール／視線・衣装監査
//! - **#135** `ui_daw_interchange_tab`: タイムコード同期 DAW / MIDI 交換（Reaper .rpp ＆ 拡張 AAF-XML）
//! - **#136** `ui_webrtc_review_tab`: 低遅延 WebRTC / WHIP ライブプレビュー＆リモート試写ルーム

use eframe::egui;
use ve_core::{
    ChromaScreenColor, CommandSource, ContinuityShotEntry, DawExchangeFormat, EditCommand,
    EyelineDirection, ProKeyerViewMode, WebRtcVideoCodec, audit_shot_continuity,
    build_whip_sdp_offer, evaluate_pro_chroma_keyer_quality, export_daw_interchange_bundle,
};
use ve_mcp::SharedEditorSession;
use ve_render::{PRO_CHROMA_KEYER_V290_WGSL, validate_all_builtin_wgsl_shaders, validate_wgsl};

fn exec_gui(session: &SharedEditorSession, cmd: EditCommand, coalesce: Option<&str>) -> bool {
    let Ok(mut guard) = session.lock() else {
        return false;
    };
    let s = &mut *guard;
    s.bus
        .execute(&mut s.project, cmd, CommandSource::Gui, coalesce)
        .is_ok()
}

/// v29.0 #133〜#136 スタジオパネル状態
pub struct V290PanelsState {
    pub keyer_status: String,
    pub continuity_status: String,
    pub continuity_log: String,
    pub daw_status: String,
    pub daw_preview: String,
    pub webrtc_status: String,
    pub webrtc_sdp_preview: String,
}

impl Default for V290PanelsState {
    fn default() -> Self {
        Self {
            keyer_status: "プロ・クロマキーヤー（第 27 WGSL）待機中".into(),
            continuity_status: "AI ショット連続性チェッカー（180度ルール／視線／衣装）待機中"
                .into(),
            continuity_log: String::new(),
            daw_status: "Reaper .rpp / 拡張 AAF-XML DAW 交換 待機中".into(),
            daw_preview: String::new(),
            webrtc_status: "WebRTC / WHIP 低遅延リモート試写ルーム 待機中".into(),
            webrtc_sdp_preview: String::new(),
        }
    }
}

impl V290PanelsState {
    /// #133: プロ・クロマキーヤー＆スピル抑制／エッジデコンタミ（第 27 WGSL）タブ（VFX & Motion Hub）
    pub fn ui_pro_chroma_keyer_tab(
        &mut self,
        ui: &mut egui::Ui,
        session: &SharedEditorSession,
    ) -> bool {
        let mut changed = false;
        let mut cfg = match session.lock() {
            Ok(g) => g
                .project
                .active_scene()
                .map(|s| s.pro_chroma_keyer.clone())
                .unwrap_or_default(),
            Err(_) => return false,
        };

        ui.heading("🟩 プロ・クロマキーヤー ＆ スピル抑制／エッジデコンタミ（第 27 WGSL）(#133)");
        ui.label("グリーン／ブルー／カスタム背景の色差マット生成、Black/White クリップ、補色スピル抑制とエッジ色境界デコンタミネーションを制御します。");
        ui.separator();

        let mut dirty = false;
        dirty |= ui
            .checkbox(
                &mut cfg.enabled,
                "プロ・クロマキーヤーパスを有効化（第 27 WGSL）",
            )
            .changed();
        dirty |= ui
            .checkbox(
                &mut cfg.show_matte_hud,
                "プレビュー左下マット分離スコア HUD 表示",
            )
            .changed();

        ui.horizontal_wrapped(|ui| {
            ui.label("スクリーン色:");
            for sc in [
                ChromaScreenColor::GreenScreen,
                ChromaScreenColor::BlueScreen,
                ChromaScreenColor::CustomColor,
            ] {
                if ui
                    .selectable_label(cfg.screen_color == sc, sc.label())
                    .clicked()
                {
                    cfg.screen_color = sc;
                    dirty = true;
                }
            }
        });

        ui.horizontal_wrapped(|ui| {
            ui.label("表示モード:");
            for vm in [
                ProKeyerViewMode::FinalComposite,
                ProKeyerViewMode::AlphaMatte,
                ProKeyerViewMode::SpillMap,
                ProKeyerViewMode::StatusOverlay,
            ] {
                if ui
                    .selectable_label(cfg.view_mode == vm, vm.label())
                    .clicked()
                {
                    cfg.view_mode = vm;
                    dirty = true;
                }
            }
        });

        dirty |= ui
            .add(egui::Slider::new(&mut cfg.clip_black, 0.0..=0.90).text("マット黒クリップ (BG)"))
            .changed();
        dirty |= ui
            .add(egui::Slider::new(&mut cfg.clip_white, 0.10..=1.0).text("マット白クリップ (FG)"))
            .changed();
        dirty |= ui
            .add(egui::Slider::new(&mut cfg.spill_suppression, 0.0..=1.0).text("スピル抑制強度"))
            .changed();
        dirty |= ui
            .add(
                egui::Slider::new(&mut cfg.edge_decontaminate, 0.0..=1.0)
                    .text("エッジデコンタミネーション"),
            )
            .changed();
        dirty |= ui
            .add(egui::Slider::new(&mut cfg.screen_balance, 0.0..=1.0).text("スクリーンバランス"))
            .changed();

        if dirty
            && exec_gui(
                session,
                EditCommand::SetProChromaKeyer {
                    pro_chroma_keyer: cfg.sanitized(),
                },
                Some("v290_pro_chroma_keyer"),
            )
        {
            changed = true;
        }

        if ui
            .button("🔍 マット分離品質ベンチ ＆ 全 27 WGSL Naga 検証")
            .clicked()
        {
            let rep = evaluate_pro_chroma_keyer_quality(&cfg);
            let s27_ok = validate_wgsl(PRO_CHROMA_KEYER_V290_WGSL).is_ok();
            let all = validate_all_builtin_wgsl_shaders();
            let valid_n = all.iter().filter(|c| c.valid).count();
            self.keyer_status = format!(
                "分離スコア {:.1}/100 | FG α={:.2} | BG 漏れ={:.3} | スピル削減 {:.1}% | 第27 WGSL={} | 全WGSL {}/{}",
                rep.matte_separation_score,
                rep.foreground_opacity_avg,
                rep.background_leak_avg,
                rep.spill_reduction_pct,
                if s27_ok { "PASS" } else { "ERR" },
                valid_n,
                all.len(),
            );
        }
        ui.label(&self.keyer_status);
        changed
    }

    /// #134: AI ショット連続性チェッカー＆180 度ルール監査タブ（AI & Collab Hub）
    pub fn ui_shot_continuity_tab(
        &mut self,
        ui: &mut egui::Ui,
        session: &SharedEditorSession,
    ) -> bool {
        let mut changed = false;
        let mut cfg = match session.lock() {
            Ok(g) => g
                .project
                .active_scene()
                .map(|s| s.shot_continuity.clone())
                .unwrap_or_default(),
            Err(_) => return false,
        };

        ui.heading("🎬 AI ショット連続性チェッカー ＆ 180度ルール／視線・衣装監査 (#134)");
        ui.label("隣接ショット間のカメラ光軸差（イマジナリーライン）、視線方向、衣装タグ、照明色温度ジャンプを自動監査します。");
        ui.separator();

        let mut dirty = false;
        dirty |= ui
            .checkbox(&mut cfg.enabled, "ショット連続性チェッカーを有効化")
            .changed();
        dirty |= ui
            .checkbox(
                &mut cfg.show_continuity_hud,
                "プレビュー右上連続性スコア HUD 表示",
            )
            .changed();
        dirty |= ui
            .checkbox(&mut cfg.strict_wardrobe_check, "衣装タグ不一致を厳格検出")
            .changed();
        dirty |= ui
            .add(
                egui::Slider::new(&mut cfg.max_axis_delta_deg, 90.0..=175.0)
                    .text("180°ルール許容角差上限 (°)"),
            )
            .changed();
        dirty |= ui
            .add(
                egui::Slider::new(&mut cfg.max_kelvin_jump, 200.0..=3000.0)
                    .text("照明色温度ジャンプ許容上限 (K)"),
            )
            .changed();

        ui.horizontal(|ui| {
            if ui.button("➕ 正常カット追加").clicked() {
                let idx = cfg.shots.len() + 1;
                cfg.shots.push(ContinuityShotEntry {
                    shot_name: format!("Shot_{idx:02}"),
                    time_sec: (idx as f64) * 2.0,
                    camera_axis_deg: if idx % 2 == 0 { 140.0 } else { 30.0 },
                    eyeline: if idx % 2 == 0 {
                        EyelineDirection::RightToLeft
                    } else {
                        EyelineDirection::LeftToRight
                    },
                    wardrobe_tag: "NavyJacket".to_string(),
                    lighting_kelvin: 5600.0,
                });
                dirty = true;
            }
            if ui.button("⚠ 180°違反テストショット追加").clicked() {
                let idx = cfg.shots.len() + 1;
                cfg.shots.push(ContinuityShotEntry {
                    shot_name: format!("Shot_{idx:02}_Cross"),
                    time_sec: (idx as f64) * 2.0,
                    camera_axis_deg: 195.0,
                    eyeline: EyelineDirection::LeftToRight,
                    wardrobe_tag: "RedHoodie".to_string(),
                    lighting_kelvin: 3200.0,
                });
                dirty = true;
            }
            if cfg.shots.len() > 2 && ui.button("🗑 末尾ショット削除").clicked() {
                cfg.shots.pop();
                dirty = true;
            }
        });

        if dirty
            && exec_gui(
                session,
                EditCommand::SetShotContinuity {
                    shot_continuity: cfg.sanitized(),
                },
                Some("v290_shot_continuity"),
            )
        {
            changed = true;
        }

        if ui.button("🔎 連続性＆180°ルール一括監査を実行").clicked() {
            let rep = audit_shot_continuity(&cfg);
            self.continuity_status = format!(
                "監査ショット {} 本 | 違反 {} 件 | スコア {:.1}/100 | 判定={}",
                rep.shots_audited,
                rep.violation_count,
                rep.continuity_score,
                if rep.passed { "PASS" } else { "WARN" }
            );
            if rep.violations.is_empty() {
                self.continuity_log =
                    "全隣接ショットで 180°ルール・視線・衣装・照明の整合性を確認しました。".into();
            } else {
                self.continuity_log = rep
                    .violations
                    .iter()
                    .map(|v| {
                        format!(
                            "[t={:.1}s {} -> {}] {} | 修正案: {}",
                            v.time_sec, v.shot_a, v.shot_b, v.detail, v.suggested_fix
                        )
                    })
                    .collect::<Vec<_>>()
                    .join("\n");
            }
        }
        ui.label(&self.continuity_status);
        if !self.continuity_log.is_empty() {
            egui::ScrollArea::vertical()
                .id_salt("v290_continuity_log")
                .max_height(110.0)
                .show(ui, |ui| {
                    ui.monospace(&self.continuity_log);
                });
        }
        changed
    }

    /// #135: タイムコード同期 DAW / MIDI 交換（Reaper .rpp ＆ 拡張 AAF-XML）タブ（Audio Hub）
    pub fn ui_daw_interchange_tab(
        &mut self,
        ui: &mut egui::Ui,
        session: &SharedEditorSession,
    ) -> bool {
        let mut changed = false;
        let mut cfg = match session.lock() {
            Ok(g) => g
                .project
                .active_scene()
                .map(|s| s.daw_interchange.clone())
                .unwrap_or_default(),
            Err(_) => return false,
        };

        ui.heading("🎹 タイムコード同期 DAW / MIDI 交換（Reaper .rpp ＆ 拡張 AAF-XML）(#135)");
        ui.label("タイムラインのトラック・クリップ・マーカー・BPM テンポマップを REAPER .rpp ＆ 拡張 AAF-XML へ同期出力し往復検証します。");
        ui.separator();

        let mut dirty = false;
        dirty |= ui
            .checkbox(&mut cfg.enabled, "DAW タイムコード交換パスを有効化")
            .changed();
        dirty |= ui
            .checkbox(
                &mut cfg.show_daw_hud,
                "プレビュー左上 DAW 同期ステータス HUD 表示",
            )
            .changed();
        dirty |= ui
            .checkbox(&mut cfg.include_tempo_map, "BPM テンポマップを含める")
            .changed();
        dirty |= ui
            .checkbox(
                &mut cfg.include_markers,
                "タイムラインマーカーをキューとして出力",
            )
            .changed();

        ui.horizontal_wrapped(|ui| {
            ui.label("交換フォーマット:");
            for fmt in [
                DawExchangeFormat::Both,
                DawExchangeFormat::ReaperRpp,
                DawExchangeFormat::AafXmlExt,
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

        dirty |= ui
            .add(egui::Slider::new(&mut cfg.project_bpm, 30.0..=300.0).text("プロジェクト BPM"))
            .changed();

        ui.horizontal(|ui| {
            ui.label("サンプルレート:");
            for sr in [44_100_u32, 48_000, 96_000] {
                if ui
                    .selectable_label(cfg.sample_rate_hz == sr, format!("{sr} Hz"))
                    .clicked()
                {
                    cfg.sample_rate_hz = sr;
                    dirty = true;
                }
            }
        });

        ui.horizontal(|ui| {
            ui.label("開始 SMPTE TC:");
            if ui.text_edit_singleline(&mut cfg.smpte_start_tc).changed() {
                dirty = true;
            }
        });

        if dirty
            && exec_gui(
                session,
                EditCommand::SetDawInterchange {
                    daw_interchange: cfg.sanitized(),
                },
                Some("v290_daw_interchange"),
            )
        {
            changed = true;
        }

        if ui
            .button("📤 REAPER .rpp ＆ 拡張 AAF-XML 生成・往復検証")
            .clicked()
            && let Ok(g) = session.lock()
            && let Some(scene) = g.project.active_scene()
        {
            let rep = export_daw_interchange_bundle(scene, &cfg);
            self.daw_status = format!(
                "トラック {} 本 (往復復元 {}) | マーカー {} 件 | {:.1} BPM @ {}Hz | 往復検証={}",
                rep.track_count,
                rep.rpp_roundtrip_track_count,
                rep.marker_count,
                rep.bpm,
                rep.sample_rate_hz,
                if rep.roundtrip_valid { "PASS" } else { "ERR" }
            );
            self.daw_preview = rep.reaper_rpp_text;
        }
        ui.label(&self.daw_status);
        if !self.daw_preview.is_empty() {
            egui::ScrollArea::vertical()
                .id_salt("v290_daw_preview")
                .max_height(110.0)
                .show(ui, |ui| {
                    ui.monospace(&self.daw_preview);
                });
        }
        changed
    }

    /// #136: 低遅延 WebRTC / WHIP ライブプレビュー＆リモート試写ルームタブ（Deliver Hub）
    pub fn ui_webrtc_review_tab(
        &mut self,
        ui: &mut egui::Ui,
        session: &SharedEditorSession,
    ) -> bool {
        let mut changed = false;
        let mut cfg = match session.lock() {
            Ok(g) => g
                .project
                .active_scene()
                .map(|s| s.webrtc_review.clone())
                .unwrap_or_default(),
            Err(_) => return false,
        };

        ui.heading("📡 低遅延 WebRTC / WHIP ライブプレビュー ＆ リモート試写ルーム (#136)");
        ui.label("RFC 8829 / WHIP 準拠の SDP Offer・DTLS SHA-256 フィンガープリントとプレイヘッド同期試写ルームを構成します。");
        ui.separator();

        let mut dirty = false;
        dirty |= ui
            .checkbox(&mut cfg.enabled, "WebRTC / WHIP リモート試写配信を有効化")
            .changed();
        dirty |= ui
            .checkbox(
                &mut cfg.show_webrtc_hud,
                "プレビュー右下 LIVE レイテンシ HUD バッジ表示",
            )
            .changed();
        dirty |= ui
            .checkbox(&mut cfg.require_passcode, "視聴者パスコード認証を必須化")
            .changed();
        dirty |= ui
            .checkbox(
                &mut cfg.sync_playhead_clients,
                "全リモート視聴者へプレイヘッド同期を配信",
            )
            .changed();

        ui.horizontal(|ui| {
            ui.label("ルーム ID:");
            if ui.text_edit_singleline(&mut cfg.room_id).changed() {
                dirty = true;
            }
        });
        ui.horizontal(|ui| {
            ui.label("WHIP Endpoint:");
            if ui.text_edit_singleline(&mut cfg.whip_endpoint).changed() {
                dirty = true;
            }
        });

        ui.horizontal_wrapped(|ui| {
            ui.label("映像コーデック:");
            for codec in [
                WebRtcVideoCodec::H264ConstrainedBaseline,
                WebRtcVideoCodec::Av1LowLatency,
                WebRtcVideoCodec::Vp9Svc,
            ] {
                if ui
                    .selectable_label(cfg.codec == codec, codec.label())
                    .clicked()
                {
                    cfg.codec = codec;
                    dirty = true;
                }
            }
        });

        dirty |= ui
            .add(
                egui::Slider::new(&mut cfg.target_bitrate_kbps, 1000..=50_000)
                    .text("目標ビットレート (kbps)"),
            )
            .changed();
        dirty |= ui
            .add(egui::Slider::new(&mut cfg.target_latency_ms, 40..=1000).text("目標遅延上限 (ms)"))
            .changed();
        dirty |= ui
            .add(egui::Slider::new(&mut cfg.max_viewers, 1..=64).text("最大同時試写人数"))
            .changed();

        if dirty
            && exec_gui(
                session,
                EditCommand::SetWebRtcReview {
                    webrtc_review: cfg.sanitized(),
                },
                Some("v290_webrtc_review"),
            )
        {
            changed = true;
        }

        if ui
            .button("🚀 WHIP SDP Offer 生成 ＆ DTLS / 遅延バジェット検証")
            .clicked()
            && let Ok(g) = session.lock()
            && let Some(scene) = g.project.active_scene()
        {
            let rep = build_whip_sdp_offer(scene, &cfg);
            self.webrtc_status = format!(
                "Room '{}' | {} | 推定遅延 {}ms ({}) | ICE ufrag={} | SDP={}",
                rep.room_id,
                rep.codec_label,
                rep.estimated_glass_to_glass_ms,
                if rep.meets_latency_target {
                    "目標内 PASS"
                } else {
                    "目標超過"
                },
                rep.ice_ufrag,
                if rep.sdp_valid { "VALID" } else { "INVALID" },
            );
            self.webrtc_sdp_preview = rep.sdp_offer;
        }
        ui.label(&self.webrtc_status);
        if !self.webrtc_sdp_preview.is_empty() {
            egui::ScrollArea::vertical()
                .id_salt("v290_webrtc_sdp")
                .max_height(110.0)
                .show(ui, |ui| {
                    ui.monospace(&self.webrtc_sdp_preview);
                });
        }
        changed
    }
}

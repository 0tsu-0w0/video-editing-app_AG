//! v25.0「Autonomous Finishing, Shot Matching AI & Hardware Control Surface 3.0」（#117〜#120）Studio Hub パネル
//!
//! - **#117** `ui_colorchecker_ccm_tab`: マルチカメラ自動カラーマッチ AI（ColorChecker 24 パッチ 3×3 CCM＋`.cube` 3D LUT・第 23 WGSL）
//! - **#118** `ui_rolling_shutter_breathing_tab`: スマートローリングシャッター＆レンズブリージング自動補正
//! - **#119** `ui_control_surface_v3_tab`: コントロールサーフェス 3.0（MIDI 2.0 UMP / Mackie HUI / EuCon モーターフェーダー）
//! - **#120** `ui_multi_region_localize_tab`: マルチリージョン自動ローカライズ・パッケージャ

use eframe::egui;
use ve_core::{
    ColorChartStandard, CommandSource, ControlSurfaceProtocol, EditCommand, SensorReadoutDirection,
    analyze_rolling_shutter_and_breathing, colorchecker_24_reference_linear,
    evaluate_control_surface_automation, plan_multi_region_localization_packages,
    solve_colorchecker_3x3_ccm,
};
use ve_mcp::SharedEditorSession;
use ve_render::{COLORCHECKER_CCM_V250_WGSL, validate_all_builtin_wgsl_shaders, validate_wgsl};

fn exec_gui(session: &SharedEditorSession, cmd: EditCommand, coalesce: Option<&str>) -> bool {
    let Ok(mut guard) = session.lock() else {
        return false;
    };
    let s = &mut *guard;
    s.bus
        .execute(&mut s.project, cmd, CommandSource::Gui, coalesce)
        .is_ok()
}

/// v25.0 #117〜#120 スタジオパネル状態
pub struct V250PanelsState {
    pub ccm_status: String,
    pub cube_lut_preview: String,
    pub rolling_status: String,
    pub surface_status: String,
    pub localize_status: String,
}

impl Default for V250PanelsState {
    fn default() -> Self {
        Self {
            ccm_status:
                "ColorChecker 24 自動カラーマッチ 3×3 CCM＋.cube 3D LUT（全 24 WGSL）待機中".into(),
            cube_lut_preview: String::new(),
            rolling_status: "CMOS ローリングシャッター＆レンズブリージング補正 待機中".into(),
            surface_status: "MIDI 2.0 UMP / Mackie HUI / EuCon モーターフェーダー 待機中".into(),
            localize_status: "マルチリージョン自動ローカライズ・パッケージャ 待機中".into(),
        }
    }
}

impl V250PanelsState {
    /// #117: マルチカメラ自動カラーマッチ AI（ColorChecker 24 CCM・第 23 WGSL）タブ（Color Hub）
    pub fn ui_colorchecker_ccm_tab(
        &mut self,
        ui: &mut egui::Ui,
        session: &SharedEditorSession,
    ) -> bool {
        let mut changed = false;
        let mut cfg = match session.lock() {
            Ok(g) => g
                .project
                .active_scene()
                .map(|s| s.colorchecker_match.clone())
                .unwrap_or_default(),
            Err(_) => return false,
        };

        ui.heading("🎨 マルチカメラ ColorChecker 24 CCM 自動マッチ（第 23 WGSL）(#117)");
        ui.label("24 パッチの観測 RGB と標準参照 RGB からリッジ回帰最小二乗 3×3 CCM と Adobe .cube 3D LUT を決定論生成します。");
        ui.separator();

        let mut dirty = false;
        dirty |= ui
            .checkbox(
                &mut cfg.enabled,
                "ColorChecker 3×3 CCM カラーマッチを有効化（第 23 WGSL）",
            )
            .changed();
        dirty |= ui
            .checkbox(
                &mut cfg.show_chart_hud,
                "24 パッチ対照 HUD オーバーレイを表示",
            )
            .changed();

        ui.horizontal_wrapped(|ui| {
            ui.label("チャート規格:");
            for std_kind in [
                ColorChartStandard::XriteClassic24,
                ColorChartStandard::MacbethSg24,
                ColorChartStandard::SpyderCheckr24,
            ] {
                if ui
                    .selectable_label(cfg.chart_standard == std_kind, std_kind.label())
                    .clicked()
                {
                    cfg.chart_standard = std_kind;
                    dirty = true;
                }
            }
        });
        dirty |= ui
            .add(egui::Slider::new(&mut cfg.match_strength, 0.0..=1.0).text("マッチ適用強度"))
            .changed();
        dirty |= ui
            .add(
                egui::Slider::new(&mut cfg.ridge_lambda, 0.0001..=0.05)
                    .logarithmic(true)
                    .text("リッジ正則化 λ"),
            )
            .changed();

        if ui
            .button("🧪 Bカメラ 24パッチ CCM 最小二乗解決 ＋ 全 24 WGSL Naga 検証")
            .clicked()
        {
            let refs = colorchecker_24_reference_linear();
            let observed: Vec<[f32; 3]> = refs
                .iter()
                .map(|p| {
                    [
                        (p[0] * 0.84 + p[1] * 0.05).clamp(0.0, 1.0),
                        (p[1] * 1.12).clamp(0.0, 1.0),
                        (p[2] * 0.76).clamp(0.0, 1.0),
                    ]
                })
                .collect();
            let (rep, cube) = solve_colorchecker_3x3_ccm(&observed, &cfg);
            cfg.ccm_3x3 = rep.ccm_3x3;
            cfg.enabled = true;
            let wgsl_23 = validate_wgsl(COLORCHECKER_CCM_V250_WGSL).is_ok();
            let all_wgsl = validate_all_builtin_wgsl_shaders();
            self.cube_lut_preview = cube.lines().take(12).collect::<Vec<_>>().join("\n");
            self.ccm_status = format!(
                "{} | ΔE {:.2} -> {:.2} | .cube {} bytes | WGSL23={} ({}/{}) | SHA256={}…",
                rep.chart_standard.label(),
                rep.delta_e_before,
                rep.delta_e_after,
                rep.lut_cube_bytes,
                wgsl_23,
                all_wgsl.iter().filter(|c| c.valid).count(),
                all_wgsl.len(),
                &rep.ccm_sha256[..12],
            );
            dirty = true;
        }

        ui.label(&self.ccm_status);
        if !self.cube_lut_preview.is_empty() {
            egui::ScrollArea::vertical()
                .max_height(100.0)
                .show(ui, |ui| {
                    ui.monospace(&self.cube_lut_preview);
                });
        }

        if dirty
            && exec_gui(
                session,
                EditCommand::SetColorCheckerMatch {
                    colorchecker_match: cfg,
                },
                Some("v250.colorchecker_ccm"),
            )
        {
            changed = true;
        }
        changed
    }

    /// #118: スマートローリングシャッター＆レンズブリージング補正タブ（VFX Hub）
    pub fn ui_rolling_shutter_breathing_tab(
        &mut self,
        ui: &mut egui::Ui,
        session: &SharedEditorSession,
    ) -> bool {
        let mut changed = false;
        let (mut cfg, w, h) = match session.lock() {
            Ok(g) => g
                .project
                .active_scene()
                .map(|s| (s.rolling_shutter_fix.clone(), s.width, s.height))
                .unwrap_or((Default::default(), 1920, 1080)),
            Err(_) => return false,
        };

        ui.heading("📷 スマートローリングシャッター＆レンズブリージング補正 (#118)");
        ui.label("CMOS 走査線読み出し遅延による斜め歪み（ゼリー効果）とフォーカス送り画角伸縮をサブピクセル補正します。");
        ui.separator();

        let mut dirty = false;
        dirty |= ui
            .checkbox(
                &mut cfg.enabled,
                "ローリングシャッター＆ブリージング補正を有効化",
            )
            .changed();
        dirty |= ui
            .checkbox(&mut cfg.auto_edge_crop, "黒縁回避オートクロップズーム")
            .changed();
        dirty |= ui
            .checkbox(&mut cfg.show_warp_hud, "スキュー補正ガイド HUD を表示")
            .changed();

        ui.horizontal_wrapped(|ui| {
            ui.label("センサー読み出し方向:");
            for dir in [
                SensorReadoutDirection::TopToBottom,
                SensorReadoutDirection::BottomToTop,
                SensorReadoutDirection::LeftToRight,
            ] {
                if ui
                    .selectable_label(cfg.readout_direction == dir, dir.label())
                    .clicked()
                {
                    cfg.readout_direction = dir;
                    dirty = true;
                }
            }
        });
        dirty |= ui
            .add(
                egui::Slider::new(&mut cfg.readout_time_ms, 0.0..=40.0)
                    .text("センサー読み出し時間 (ms)"),
            )
            .changed();
        dirty |= ui
            .add(
                egui::Slider::new(&mut cfg.pan_velocity_deg_per_sec, -240.0..=240.0)
                    .text("水平パン角速度 (deg/s)"),
            )
            .changed();
        dirty |= ui
            .add(
                egui::Slider::new(&mut cfg.focus_breathing_scale_delta, -0.15..=0.15)
                    .text("フォーカスブリージング偏差"),
            )
            .changed();

        if ui.button("🧪 ワープ場パラメータ解析＆適用").clicked() {
            cfg.sanitize();
            let rep = analyze_rolling_shutter_and_breathing(&cfg, w, h);
            self.rolling_status = format!(
                "{} | MaxSkew={:.2}px ({:.2}°) | BreathComp={:.4}x | SafeZoom={:.4}x | SHA256={}…",
                rep.readout_direction.label(),
                rep.max_skew_px,
                rep.skew_angle_deg,
                rep.breathing_compensation_scale,
                rep.safe_crop_zoom,
                &rep.warp_field_sha256[..12],
            );
            cfg.enabled = true;
            dirty = true;
        }

        ui.label(&self.rolling_status);

        if dirty
            && exec_gui(
                session,
                EditCommand::SetRollingShutterFix {
                    rolling_shutter_fix: cfg,
                },
                Some("v250.rolling_shutter"),
            )
        {
            changed = true;
        }
        changed
    }

    /// #119: コントロールサーフェス 3.0（MIDI 2.0 / Mackie HUI / EuCon）タブ（Audio Hub）
    pub fn ui_control_surface_v3_tab(
        &mut self,
        ui: &mut egui::Ui,
        session: &SharedEditorSession,
    ) -> bool {
        let mut changed = false;
        let mut cfg = match session.lock() {
            Ok(g) => g
                .project
                .active_scene()
                .map(|s| s.control_surface_v3.clone())
                .unwrap_or_default(),
            Err(_) => return false,
        };

        ui.heading("🎚 コントロールサーフェス 3.0 — MIDI 2.0 UMP / Mackie HUI / EuCon (#119)");
        ui.label("32-bit 高解像度 MIDI 2.0 UMP・14-bit Mackie HUI・EuCon 互換の 8ch モーターフェーダー自動化パケットを生成・監視します。");
        ui.separator();

        let mut dirty = false;
        dirty |= ui
            .checkbox(
                &mut cfg.enabled,
                "コントロールサーフェス 3.0 同期＆モーターフェーダー HUD を有効化",
            )
            .changed();
        dirty |= ui
            .checkbox(
                &mut cfg.motor_feedback_enabled,
                "モーターフェーダー双方向フィードバック",
            )
            .changed();
        dirty |= ui
            .checkbox(&mut cfg.show_fader_hud, "8ch フェーダーバンク HUD を表示")
            .changed();

        ui.horizontal_wrapped(|ui| {
            ui.label("プロトコル:");
            for proto in [
                ControlSurfaceProtocol::Midi20Ump,
                ControlSurfaceProtocol::MackieHui,
                ControlSurfaceProtocol::EuConNet,
            ] {
                if ui
                    .selectable_label(cfg.protocol == proto, proto.label())
                    .clicked()
                {
                    cfg.protocol = proto;
                    dirty = true;
                }
            }
        });

        for ch in &mut cfg.channels {
            ui.horizontal(|ui| {
                ui.label(format!("CH{} {:<6}", ch.channel_index + 1, ch.track_label));
                dirty |= ui
                    .add(egui::Slider::new(&mut ch.fader_norm, 0.0..=1.0).show_value(true))
                    .changed();
                dirty |= ui.checkbox(&mut ch.touch_writing, "Touch").changed();
                dirty |= ui.checkbox(&mut ch.mute, "M").changed();
            });
        }

        if ui
            .button("🧪 モーターフェーダー同期パケット生成＆検証")
            .clicked()
        {
            cfg.sanitize();
            let rep = evaluate_control_surface_automation(&cfg);
            self.surface_status = format!(
                "{} | Ch={} | Packets={} bytes | Touch={} | AvgFader={:.3} | SHA256={}…",
                rep.protocol.label(),
                rep.channel_count,
                rep.packet_bytes_total,
                rep.active_touch_channels,
                rep.avg_fader_norm,
                &rep.stream_sha256[..12],
            );
            cfg.enabled = true;
            dirty = true;
        }

        ui.label(&self.surface_status);

        if dirty
            && exec_gui(
                session,
                EditCommand::SetControlSurfaceV3 {
                    control_surface_v3: cfg,
                },
                Some("v250.control_surface_v3"),
            )
        {
            changed = true;
        }
        changed
    }

    /// #120: マルチリージョン自動ローカライズ・パッケージャタブ（Deliver Hub）
    pub fn ui_multi_region_localize_tab(
        &mut self,
        ui: &mut egui::Ui,
        session: &SharedEditorSession,
    ) -> bool {
        let mut changed = false;
        let mut cfg = match session.lock() {
            Ok(g) => g
                .project
                .active_scene()
                .map(|s| s.multi_region_localize.clone())
                .unwrap_or_default(),
            Err(_) => return false,
        };

        ui.heading("🌍 マルチリージョン自動ローカライズ・パッケージャ (#120)");
        ui.label("各言語の吹替尺合わせテンポ比・字幕形式（IMSC 1.1 / EBU-TT-D / WebVTT）・タイトル差し替えを一括検証します。");
        ui.separator();

        let mut dirty = false;
        dirty |= ui
            .checkbox(
                &mut cfg.enabled,
                "マルチリージョン納品 HUD オーバーレイを有効化",
            )
            .changed();
        dirty |= ui
            .add(
                egui::Slider::new(&mut cfg.master_duration_sec, 5.0..=3600.0)
                    .text("マスター尺 (秒)"),
            )
            .changed();
        dirty |= ui
            .add(
                egui::Slider::new(&mut cfg.max_dub_stretch_ratio, 1.05..=1.35)
                    .text("許容吹替伸縮上限比"),
            )
            .changed();

        for r in &mut cfg.regions {
            ui.horizontal(|ui| {
                ui.label(format!("[{}] {}", r.locale_code, r.subtitle_format));
                dirty |= ui
                    .add(egui::Slider::new(&mut r.dub_duration_sec, 5.0..=3600.0).text("吹替尺(s)"))
                    .changed();
            });
        }

        if ui
            .button("🧪 全リージョン一括ローカライズ・マニフェスト検証")
            .clicked()
        {
            cfg.sanitize();
            let rep = plan_multi_region_localization_packages(&cfg);
            self.localize_status = format!(
                "Regions={} | Master={:.1}s | AllNaturalStretch={} | SHA256={}…",
                rep.region_count,
                rep.master_duration_sec,
                rep.all_within_natural_stretch,
                &rep.manifest_sha256[..12],
            );
            cfg.enabled = true;
            dirty = true;
        }

        ui.label(&self.localize_status);

        if dirty
            && exec_gui(
                session,
                EditCommand::SetMultiRegionLocalize {
                    multi_region_localize: cfg,
                },
                Some("v250.multi_region_localize"),
            )
        {
            changed = true;
        }
        changed
    }
}

//! v24.0「Pro Interchange 2.0, Motion Design Physics & Live Multi-View Wall」（#113〜#116）Studio Hub パネル
//!
//! - **#113** `ui_alembic_fbx_interchange_tab`: Pure-Rust Alembic / FBX 7.4 ASCII カメラ・メッシュ往復
//! - **#114** `ui_multiview_wall_tab`: リアルタイムマルチビュー監視ウォール（4/9/16 分割＋赤/緑タリー＋VU＋UMD・第 22 WGSL）
//! - **#115** `ui_typography_physics_tab`: プロシージャル 2D/3D タイポグラフィ物理（重力・ばね・流体溶解・螺旋モーフ）
//! - **#116** `ui_broadcast_ebuttd_imsc_tab`: 放送規格サブタイトル EBU-TT-D / TTML / IMSC 1.1（ルビ・縦書き準拠）

use eframe::egui;
use ve_core::{
    BroadcastSubtitleStandard, CommandSource, EditCommand, Interchange3DFormat,
    MultiviewGridLayout, TypographyPhysicsMode, evaluate_multiview_wall_layout,
    simulate_typography_physics_glyphs, verify_broadcast_subtitle_roundtrip,
    verify_interchange_3d_roundtrip,
};
use ve_mcp::SharedEditorSession;
use ve_render::{MULTIVIEW_WALL_V240_WGSL, validate_all_builtin_wgsl_shaders, validate_wgsl};

fn exec_gui(session: &SharedEditorSession, cmd: EditCommand, coalesce: Option<&str>) -> bool {
    let Ok(mut guard) = session.lock() else {
        return false;
    };
    let s = &mut *guard;
    s.bus
        .execute(&mut s.project, cmd, CommandSource::Gui, coalesce)
        .is_ok()
}

/// v24.0 #113〜#116 スタジオパネル状態
pub struct V240PanelsState {
    pub interchange_preview: String,
    pub interchange_status: String,
    pub multiview_status: String,
    pub typo_status: String,
    pub subtitle_xml_preview: String,
    pub subtitle_status: String,
}

impl Default for V240PanelsState {
    fn default() -> Self {
        Self {
            interchange_preview: String::new(),
            interchange_status: "Pure-Rust Alembic / FBX 7.4 ASCII 往復相互運用 待機中".into(),
            multiview_status:
                "リアルタイムマルチビュー監視ウォール（4/9/16・タリー・VU・UMD・全 24 WGSL）待機中"
                    .into(),
            typo_status: "プロシージャル 2D/3D タイポグラフィ物理 待機中".into(),
            subtitle_xml_preview: String::new(),
            subtitle_status: "放送規格サブタイトル EBU-TT-D / TTML / IMSC 1.1 待機中".into(),
        }
    }
}

impl V240PanelsState {
    /// #113: Pure-Rust Alembic / FBX ASCII 往復相互運用タブ（VFX Hub）
    pub fn ui_alembic_fbx_interchange_tab(
        &mut self,
        ui: &mut egui::Ui,
        session: &SharedEditorSession,
    ) -> bool {
        let mut changed = false;
        let mut cfg = match session.lock() {
            Ok(g) => g
                .project
                .active_scene()
                .map(|s| s.alembic_fbx_interchange.clone())
                .unwrap_or_default(),
            Err(_) => return false,
        };

        ui.heading("📦 Pure-Rust Alembic / FBX ASCII 3D 相互運用 (#113)");
        ui.label("外部 SDK ゼロで FBX 7.4 ASCII / Alembic ASCII のカメラキー軌道＆3D メッシュノードを往復エクスポート＆再パース検証します。");
        ui.separator();

        let mut dirty = false;
        dirty |= ui
            .checkbox(&mut cfg.enabled, "Alembic/FBX ワイヤーフレーム投影を有効化")
            .changed();
        dirty |= ui
            .checkbox(
                &mut cfg.show_interchange_hud,
                "3D メッシュ＆カメラ軌道 HUD を表示",
            )
            .changed();

        ui.horizontal(|ui| {
            ui.label("フォーマット:");
            for fmt in [
                Interchange3DFormat::FbxAscii74,
                Interchange3DFormat::AlembicAsciiArchive,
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
        ui.horizontal(|ui| {
            ui.label("シーン名:");
            dirty |= ui.text_edit_singleline(&mut cfg.scene_name).changed();
        });
        dirty |= ui
            .add(egui::Slider::new(&mut cfg.fps, 12.0..=120.0).text("FPS"))
            .changed();

        if ui
            .button("🧪 ASCII エクスポート ＆ 再パース往復検証")
            .clicked()
        {
            let (ascii, rep) = verify_interchange_3d_roundtrip(&cfg);
            self.interchange_preview = ascii;
            self.interchange_status = format!(
                "{} | Roundtrip={} | Cameras={} Meshes={} | {} bytes | SHA256={}…",
                rep.format.label(),
                rep.roundtrip_exact,
                rep.camera_key_count,
                rep.mesh_node_count,
                rep.exported_bytes,
                &rep.payload_sha256[..12],
            );
            cfg.enabled = true;
            dirty = true;
        }

        ui.label(&self.interchange_status);
        if !self.interchange_preview.is_empty() {
            egui::ScrollArea::vertical()
                .max_height(120.0)
                .show(ui, |ui| {
                    ui.monospace(&self.interchange_preview);
                });
        }

        if dirty
            && exec_gui(
                session,
                EditCommand::SetAlembicFbxInterchange {
                    alembic_fbx_interchange: cfg,
                },
                Some("v240.alembic_fbx"),
            )
        {
            changed = true;
        }
        changed
    }

    /// #114: リアルタイムマルチビュー監視ウォールタブ（Deliver Hub）
    pub fn ui_multiview_wall_tab(
        &mut self,
        ui: &mut egui::Ui,
        session: &SharedEditorSession,
    ) -> bool {
        let mut changed = false;
        let (mut cfg, w, h) = match session.lock() {
            Ok(g) => g
                .project
                .active_scene()
                .map(|s| (s.multiview_wall.clone(), s.width, s.height))
                .unwrap_or((Default::default(), 1920, 1080)),
            Err(_) => return false,
        };

        ui.heading("📺 リアルタイムマルチビュー監視ウォール（第 22 WGSL）(#114)");
        ui.label("4 / 9 / 16 分割ライブマルチビューに赤（PGM）・緑（PVW）タリー枠、音声 VU メーター、UMD ラベル帯を統合描画します。");
        ui.separator();

        let mut dirty = false;
        dirty |= ui
            .checkbox(
                &mut cfg.enabled,
                "マルチビュー監視ウォールを有効化（第 22 WGSL）",
            )
            .changed();
        dirty |= ui
            .checkbox(
                &mut cfg.show_tally_borders,
                "赤 PGM / 緑 PVW タリー枠を表示",
            )
            .changed();
        dirty |= ui
            .checkbox(&mut cfg.show_vu_meters, "各カメラ音声 VU メーターを表示")
            .changed();
        dirty |= ui
            .checkbox(&mut cfg.show_umd_labels, "UMD ラベル帯を表示")
            .changed();

        ui.horizontal(|ui| {
            ui.label("分割レイアウト:");
            for layout in [
                MultiviewGridLayout::Quad2x2,
                MultiviewGridLayout::Nine3x3,
                MultiviewGridLayout::Sixteen4x4,
            ] {
                if ui
                    .selectable_label(cfg.layout == layout, layout.label())
                    .clicked()
                {
                    cfg.layout = layout;
                    dirty = true;
                }
            }
        });

        let max_idx = cfg.layout.tile_count().saturating_sub(1);
        let mut pgm = cfg.program_tile_idx.min(max_idx);
        let mut pvw = cfg.preview_tile_idx.min(max_idx);
        if ui
            .add(egui::Slider::new(&mut pgm, 0..=max_idx).text("PGM 赤タリー (0-based)"))
            .changed()
        {
            cfg.program_tile_idx = pgm;
            dirty = true;
        }
        if ui
            .add(egui::Slider::new(&mut pvw, 0..=max_idx).text("PVW 緑タリー (0-based)"))
            .changed()
        {
            cfg.preview_tile_idx = pvw;
            dirty = true;
        }

        if ui
            .button("🧪 マルチビューレイアウト診断 ＋ 全 24 WGSL Naga 検証")
            .clicked()
        {
            cfg.sanitize();
            let rep = evaluate_multiview_wall_layout(&cfg, w, h);
            let wgsl_22 = validate_wgsl(MULTIVIEW_WALL_V240_WGSL).is_ok();
            let all_wgsl = validate_all_builtin_wgsl_shaders();
            self.multiview_status = format!(
                "{} | Tile={}x{}px | PGM={} PVW={} | AvgVU={:.2} | WGSL22={} ({}/{}) | SHA256={}…",
                rep.layout.label(),
                rep.tile_width_px,
                rep.tile_height_px,
                rep.program_umd,
                rep.preview_umd,
                rep.avg_vu_norm,
                wgsl_22,
                all_wgsl.iter().filter(|c| c.valid).count(),
                all_wgsl.len(),
                &rep.layout_sha256[..12],
            );
            cfg.enabled = true;
            dirty = true;
        }

        ui.label(&self.multiview_status);

        if dirty
            && exec_gui(
                session,
                EditCommand::SetMultiviewWall {
                    multiview_wall: cfg,
                },
                Some("v240.multiview_wall"),
            )
        {
            changed = true;
        }
        changed
    }

    /// #115: プロシージャル 2D/3D タイポグラフィ物理タブ（VFX Hub）
    pub fn ui_typography_physics_tab(
        &mut self,
        ui: &mut egui::Ui,
        session: &SharedEditorSession,
    ) -> bool {
        let mut changed = false;
        let mut cfg = match session.lock() {
            Ok(g) => g
                .project
                .active_scene()
                .map(|s| s.typography_physics.clone())
                .unwrap_or_default(),
            Err(_) => return false,
        };

        ui.heading("🔤 プロシージャル 2D/3D タイポグラフィ物理 (#115)");
        ui.label("文字単位の重力バウンス・ばね鎖ウェーブ・流体溶解・3D 螺旋モーフィングを決定論シミュレーションします。");
        ui.separator();

        let mut dirty = false;
        dirty |= ui
            .checkbox(&mut cfg.enabled, "タイポグラフィ物理レンダリングを有効化")
            .changed();
        ui.horizontal(|ui| {
            ui.label("テキスト:");
            dirty |= ui.text_edit_singleline(&mut cfg.text).changed();
        });
        ui.horizontal_wrapped(|ui| {
            ui.label("物理モード:");
            for mode in [
                TypographyPhysicsMode::GravityBounce,
                TypographyPhysicsMode::SpringChainWave,
                TypographyPhysicsMode::FluidDissolve,
                TypographyPhysicsMode::HelixMorph3D,
            ] {
                if ui
                    .selectable_label(cfg.mode == mode, mode.label())
                    .clicked()
                {
                    cfg.mode = mode;
                    dirty = true;
                }
            }
        });
        dirty |= ui
            .add(egui::Slider::new(&mut cfg.gravity_m_s2, 0.0..=30.0).text("重力 (m/s^2)"))
            .changed();
        dirty |= ui
            .add(egui::Slider::new(&mut cfg.spring_stiffness, 1.0..=120.0).text("ばね剛性 k"))
            .changed();
        dirty |= ui
            .add(egui::Slider::new(&mut cfg.damping, 0.02..=2.0).text("減衰係数"))
            .changed();
        dirty |= ui
            .add(egui::Slider::new(&mut cfg.morph_progress, 0.0..=1.0).text("3D モーフ進捗"))
            .changed();

        if ui.button("🧪 t=1.0s 物理グリフ評価").clicked() {
            let rep = simulate_typography_physics_glyphs(&cfg, 1.0);
            self.typo_status = format!(
                "{} | Glyphs={} | SHA256={}…",
                rep.mode.label(),
                rep.glyph_count,
                &rep.state_sha256[..12],
            );
            cfg.enabled = true;
            dirty = true;
        }

        ui.label(&self.typo_status);

        if dirty
            && exec_gui(
                session,
                EditCommand::SetTypographyPhysics {
                    typography_physics: cfg,
                },
                Some("v240.typo_physics"),
            )
        {
            changed = true;
        }
        changed
    }

    /// #116: 放送規格サブタイトル EBU-TT-D / TTML / IMSC 1.1 タブ（Deliver Hub）
    pub fn ui_broadcast_ebuttd_imsc_tab(
        &mut self,
        ui: &mut egui::Ui,
        session: &SharedEditorSession,
    ) -> bool {
        let mut changed = false;
        let mut cfg = match session.lock() {
            Ok(g) => g
                .project
                .active_scene()
                .map(|s| s.broadcast_subtitles.clone())
                .unwrap_or_default(),
            Err(_) => return false,
        };

        ui.heading("💬 放送規格サブタイトル EBU-TT-D / TTML / IMSC 1.1 (#116)");
        ui.label("欧州放送 EBU-TT-D および W3C IMSC 1.1 Text（日本語ルビ `tts:ruby`・縦書き `tbrl` 完全準拠）XML を往復生成・検証します。");
        ui.separator();

        let mut dirty = false;
        dirty |= ui
            .checkbox(&mut cfg.enabled, "放送字幕セーフエリア HUD を有効化")
            .changed();
        dirty |= ui
            .checkbox(
                &mut cfg.default_vertical_rl,
                "全キュー既定を縦書き（tbrl）へ切替",
            )
            .changed();
        ui.horizontal(|ui| {
            ui.label("規格プロファイル:");
            for std_kind in [
                BroadcastSubtitleStandard::EbuTtD,
                BroadcastSubtitleStandard::Imsc11Text,
                BroadcastSubtitleStandard::Ttml2,
            ] {
                if ui
                    .selectable_label(cfg.standard == std_kind, std_kind.label())
                    .clicked()
                {
                    cfg.standard = std_kind;
                    dirty = true;
                }
            }
        });
        ui.horizontal(|ui| {
            ui.label("BCP-47 言語:");
            dirty |= ui.text_edit_singleline(&mut cfg.language_tag).changed();
        });

        if ui
            .button("🧪 EBU-TT-D / IMSC 1.1 XML エクスポート ＆ 再パース往復検証")
            .clicked()
        {
            let (xml, rep) = verify_broadcast_subtitle_roundtrip(&cfg);
            self.subtitle_xml_preview = xml;
            self.subtitle_status = format!(
                "{} | Roundtrip={} | Cues={} (Ruby={} Vertical={}) | {} bytes | SHA256={}…",
                rep.standard.label(),
                rep.roundtrip_exact,
                rep.cue_count,
                rep.ruby_cue_count,
                rep.vertical_cue_count,
                rep.xml_bytes,
                &rep.xml_sha256[..12],
            );
            cfg.enabled = true;
            dirty = true;
        }

        ui.label(&self.subtitle_status);
        if !self.subtitle_xml_preview.is_empty() {
            egui::ScrollArea::vertical()
                .max_height(120.0)
                .show(ui, |ui| {
                    ui.monospace(&self.subtitle_xml_preview);
                });
        }

        if dirty
            && exec_gui(
                session,
                EditCommand::SetBroadcastSubtitles {
                    broadcast_subtitles: cfg,
                },
                Some("v240.broadcast_subtitles"),
            )
        {
            changed = true;
        }
        changed
    }
}

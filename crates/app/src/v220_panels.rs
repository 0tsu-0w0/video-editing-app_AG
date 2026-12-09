//! v22.0「Autonomous Story Engine, OpenUSD Native & Studio OS Complete」（#105〜#108）Studio Hub パネル
//!
//! - **#105** `ui_openusd_stage_tab`: Pure-Rust OpenUSD (`.usda`) ネイティブシーングラフ ＆ TimeSamples 往復
//! - **#106** `ui_series_bible_tab`: マルチエピソード番組バイブル ＆ キャラ/アセット一貫性 AI プロデューサー
//! - **#107** `ui_vepatch_merge_tab`: 決定論バイナリ差分パッチ（`.vepatch`）＆ 3-Way 競合ビジュアル解決
//! - **#108** `ui_studio_os_diagnostic_tab`: Studio OS 統合診断コンソール（全 20 WGSL・152 MCP・108/108 完全達成）

use eframe::egui;
use ve_core::{
    CommandSource, ConflictResolutionStrategy, EditCommand, FrameRate, apply_vepatch_binary,
    audit_project_against_series_bible, build_series_bible_autofix_command, build_vepatch_binary,
    encode_project_fastbin, evaluate_studio_os_health, resolve_three_way_timeline_conflicts,
    verify_all_schema_migrations, verify_openusd_usda_roundtrip,
};
use ve_mcp::{SharedEditorSession, tool_domain_catalog};
use ve_render::{STUDIO_OS_DIAGNOSTIC_V220_WGSL, validate_all_builtin_wgsl_shaders, validate_wgsl};

fn exec_gui(session: &SharedEditorSession, cmd: EditCommand, coalesce: Option<&str>) -> bool {
    let Ok(mut guard) = session.lock() else {
        return false;
    };
    let s = &mut *guard;
    s.bus
        .execute(&mut s.project, cmd, CommandSource::Gui, coalesce)
        .is_ok()
}

/// v22.0 #105〜#108 スタジオパネル状態
pub struct V220PanelsState {
    pub usd_preview_text: String,
    pub usd_status: String,

    pub bible_status: String,

    pub vepatch_status: String,

    pub diag_status: String,
}

impl Default for V220PanelsState {
    fn default() -> Self {
        Self {
            usd_preview_text: String::new(),
            usd_status: "Pure-Rust OpenUSD (.usda) Xform/Camera/Mesh/DomeLight/TimeSamples 待機中"
                .into(),
            bible_status: "マルチエピソード番組バイブル一貫性監査 ＆ 1-Undo 自動修正待機中".into(),
            vepatch_status: "決定論 .vepatch 差分パッチ（SHA-256 検証）＆ 3-Way 競合解決待機中"
                .into(),
            diag_status:
                "Studio OS 統合診断（全 20 本 WGSL・全 152 MCP / 22 ドメイン・108/108）待機中"
                    .into(),
        }
    }
}

impl V220PanelsState {
    /// #105: Pure-Rust OpenUSD (`.usda`) ネイティブシーングラフ タブ
    pub fn ui_openusd_stage_tab(
        &mut self,
        ui: &mut egui::Ui,
        session: &SharedEditorSession,
    ) -> bool {
        let mut cfg = session
            .lock()
            .ok()
            .and_then(|s| s.project.active_scene().map(|sc| sc.openusd_stage.clone()))
            .unwrap_or_default();

        ui.heading("🌐 Pure-Rust OpenUSD（.usda）ネイティブシーングラフ相互運用 (#105)");
        ui.label("外部 C++ SDK ゼロで OpenUSD ASCII (.usda) の Xform / Camera / Mesh / DomeLight / TimeSamples を直接エクスポート＆再パース往復検証します。");
        ui.separator();

        let mut dirty = false;
        dirty |= ui
            .checkbox(&mut cfg.enabled, "OpenUSD ステージ連携を有効化")
            .changed();
        dirty |= ui
            .checkbox(
                &mut cfg.show_usd_wireframe_hud,
                "3D USD ワイヤーフレーム投影を表示",
            )
            .changed();

        ui.horizontal(|ui| {
            ui.label("Up Axis:");
            if ui
                .selectable_label(cfg.up_axis == "Y", "Y-Up (Maya/Cinema)")
                .clicked()
            {
                cfg.up_axis = "Y".into();
                dirty = true;
            }
            if ui
                .selectable_label(cfg.up_axis == "Z", "Z-Up (Blender/Unreal)")
                .clicked()
            {
                cfg.up_axis = "Z".into();
                dirty = true;
            }
        });

        dirty |= ui
            .add(
                egui::Slider::new(&mut cfg.time_codes_per_second, 12.0..=120.0)
                    .text("TimeCodes/sec"),
            )
            .changed();

        if ui
            .button("🔁 .usda 生成 → 再パース往復検証を実行")
            .clicked()
        {
            let (usda, rep) = verify_openusd_usda_roundtrip(&cfg);
            self.usd_preview_text = usda.lines().take(18).collect::<Vec<_>>().join("\n");
            self.usd_status = format!(
                "Prims={} (Cam {} / Mesh {} / Light {}) / TimeSamples={} / {}B / 往復一致={}",
                rep.prim_count,
                rep.camera_count,
                rep.mesh_count,
                rep.light_count,
                rep.time_sample_count,
                rep.usda_bytes,
                if rep.roundtrip_exact { "EXACT" } else { "DIFF" }
            );
            cfg.enabled = true;
            dirty = true;
        }

        let mut changed = false;
        if dirty {
            cfg.sanitize();
            changed = exec_gui(
                session,
                EditCommand::SetOpenUsdStage { openusd_stage: cfg },
                Some("v220_openusd"),
            );
        }

        ui.separator();
        ui.label(egui::RichText::new(&self.usd_status).monospace());
        if !self.usd_preview_text.is_empty() {
            egui::ScrollArea::vertical()
                .max_height(140.0)
                .show(ui, |ui| {
                    ui.label(
                        egui::RichText::new(&self.usd_preview_text)
                            .monospace()
                            .small(),
                    );
                });
        }
        changed
    }

    /// #106: マルチエピソード番組バイブル AI プロデューサー タブ
    pub fn ui_series_bible_tab(
        &mut self,
        ui: &mut egui::Ui,
        session: &SharedEditorSession,
    ) -> bool {
        let mut cfg = session
            .lock()
            .ok()
            .and_then(|s| s.project.active_scene().map(|sc| sc.series_bible.clone()))
            .unwrap_or_default();

        ui.heading("📘 マルチエピソード番組バイブル ＆ 一貫性自動検証 AI プロデューサー (#106)");
        ui.label("シリーズ全話の音量基準・解像度・字幕文字数/フォント・キャラクター配色・アセット参照整合性を自動監査し、1-Undo 修正を生成します。");
        ui.separator();

        let mut dirty = false;
        dirty |= ui
            .checkbox(&mut cfg.enabled, "番組バイブル一貫性監査を有効化")
            .changed();
        dirty |= ui
            .checkbox(
                &mut cfg.show_bible_hud,
                "番組バイブル・キャラパレット HUD を表示",
            )
            .changed();
        ui.horizontal(|ui| {
            ui.label("番組名:");
            dirty |= ui.text_edit_singleline(&mut cfg.series_title).changed();
        });
        dirty |= ui
            .add(egui::Slider::new(&mut cfg.episode_number, 1..=999).text("話数 (Ep)"))
            .changed();
        dirty |= ui
            .add(
                egui::Slider::new(&mut cfg.target_lufs, -24.0..=-8.0).text("規定ラウドネス (LUFS)"),
            )
            .changed();

        let mut changed = false;
        ui.horizontal(|ui| {
            if ui.button("🔍 全シーン一貫性監査を実行").clicked() {
                if let Ok(guard) = session.lock() {
                    let rep = audit_project_against_series_bible(&guard.project, &cfg);
                    self.bible_status = format!(
                        "{} Ep.{} / Score {:.1} / 検出 {} 件 / {}",
                        rep.series_title,
                        rep.episode_number,
                        rep.consistency_score,
                        rep.findings.len(),
                        if rep.passed { "PASS" } else { "NEEDS FIX" }
                    );
                }
                cfg.enabled = true;
                dirty = true;
            }
            if ui.button("🛠 1-Undo 一貫性自動修正を適用").clicked() {
                let fix_cmd = session.lock().ok().map(|guard| {
                    let rep = audit_project_against_series_bible(&guard.project, &cfg);
                    let fps = guard.project.settings.fps;
                    let cmd = build_series_bible_autofix_command(&rep, &cfg, fps);
                    (rep, cmd)
                });
                if let Some((rep, cmd)) = fix_cmd
                    && exec_gui(session, cmd, None)
                {
                    changed = true;
                    self.bible_status = format!(
                        "自動修正適用完了（対象 {} 件・ラウドネス＆監査マーカーを 1-Undo で反映）",
                        rep.findings.len()
                    );
                }
            }
        });

        if dirty {
            cfg.sanitize();
            changed |= exec_gui(
                session,
                EditCommand::SetSeriesBible { series_bible: cfg },
                Some("v220_bible"),
            );
        }

        ui.separator();
        ui.label(egui::RichText::new(&self.bible_status).monospace());
        changed
    }

    /// #107: 決定論バイナリ差分パッチ（`.vepatch`）＆ 3-Way 競合解決 タブ
    pub fn ui_vepatch_merge_tab(
        &mut self,
        ui: &mut egui::Ui,
        session: &SharedEditorSession,
    ) -> bool {
        let mut cfg = session
            .lock()
            .ok()
            .and_then(|s| s.project.active_scene().map(|sc| sc.vepatch_collab.clone()))
            .unwrap_or_default();

        ui.heading("🔀 決定論バイナリ差分パッチ（.vepatch）＆ 3-Way タイムライン競合解決 (#107)");
        ui.label("プロジェクトの最小バイナリ差分パッチ (.vepatch・SHA-256 検証付き) の生成・復元および 3-Way ブランチ競合を解決します。");
        ui.separator();

        let mut dirty = false;
        dirty |= ui
            .checkbox(&mut cfg.enabled, ".vepatch 差分配信・ブランチ HUD を有効化")
            .changed();
        dirty |= ui
            .checkbox(&mut cfg.verify_sha256_strict, "適用前後 SHA-256 厳格検証")
            .changed();
        dirty |= ui
            .checkbox(
                &mut cfg.show_diff_hud,
                "プレビュー上に差分トラック HUD を表示",
            )
            .changed();

        ui.horizontal(|ui| {
            ui.label("ブランチ:");
            dirty |= ui.text_edit_singleline(&mut cfg.branch_name).changed();
            ui.label("競合ポリシー:");
            egui::ComboBox::from_id_salt("v220_conflict_strat")
                .selected_text(format!("{:?}", cfg.default_strategy))
                .show_ui(ui, |ui| {
                    for (st, lbl) in [
                        (ConflictResolutionStrategy::KeepOurs, "Keep Ours"),
                        (ConflictResolutionStrategy::TakeTheirs, "Take Theirs"),
                        (ConflictResolutionStrategy::KeepBothConcat, "Keep Both"),
                        (ConflictResolutionStrategy::ManualReview, "Manual Review"),
                    ] {
                        if ui
                            .selectable_value(&mut cfg.default_strategy, st, lbl)
                            .changed()
                        {
                            dirty = true;
                        }
                    }
                });
        });

        if ui
            .button("📦 .vepatch 差分生成・SHA-256 復元 ＆ 3-Way 競合解決を実行")
            .clicked()
        {
            let base_bytes = session
                .lock()
                .ok()
                .and_then(|g| encode_project_fastbin(&g.project).ok())
                .unwrap_or_else(|| b"ve-project-baseline-v22".to_vec());
            let mut target_bytes = base_bytes.clone();
            let mid = target_bytes.len() / 2;
            target_bytes.splice(mid..mid, b"V22_DELTA_EDIT".iter().copied());
            let (patch, rep) = build_vepatch_binary(&base_bytes, &target_bytes);
            let ok = apply_vepatch_binary(&base_bytes, &patch)
                .map(|r| r == target_bytes)
                .unwrap_or(false);
            let merge = resolve_three_way_timeline_conflicts(
                &[("lufs", "-14"), ("title", "Ep1")],
                &[("lufs", "-14"), ("title", "Ep1 Ours")],
                &[("lufs", "-16"), ("title", "Ep1 Theirs")],
                &cfg,
            );
            self.vepatch_status = format!(
                "{} / {}B -> {}B (削減 {:.1}%) / 復元一致={} / 3-Way 自動={} 競合={}",
                rep.magic,
                rep.target_bytes,
                rep.patch_bytes,
                rep.savings_pct,
                if ok { "BIT-EXACT" } else { "ERR" },
                merge.auto_merged_count,
                merge.conflict_count
            );
            cfg.enabled = true;
            dirty = true;
        }

        let mut changed = false;
        if dirty {
            cfg.sanitize();
            changed = exec_gui(
                session,
                EditCommand::SetVepatchCollab {
                    vepatch_collab: cfg,
                },
                Some("v220_vepatch"),
            );
        }

        ui.separator();
        ui.label(egui::RichText::new(&self.vepatch_status).monospace());
        changed
    }

    /// #108: Studio OS 統合診断コンソール（全 20 WGSL・152 MCP・108/108 完全統合スイート）タブ
    pub fn ui_studio_os_diagnostic_tab(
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
                    .map(|sc| sc.studio_os_diagnostic.clone())
            })
            .unwrap_or_default();

        ui.heading("🏥 Studio OS 統合診断コンソール（20 WGSL・152 MCP・108/108 完全統合）(#108)");
        ui.label("全 20 本組み込み WGSL シェーダー・全 152 MCP ツール / 22 ドメイン・全スキーマ世代・ゼロ unsafe ポリシーを 1 クリック統合診断します。");
        ui.separator();

        let mut dirty = false;
        dirty |= ui
            .checkbox(&mut cfg.enabled, "Studio OS 統合診断 HUD を有効化")
            .changed();
        dirty |= ui
            .checkbox(
                &mut cfg.show_health_console_hud,
                "プレビュー下端に統合ヘルスバー＆SMPTE 参照バーを表示",
            )
            .changed();

        if ui
            .button("🏥 全 20 WGSL ＋ 全 152 MCP ＋ 全スキーマ世代 1 クリック完全自己診断")
            .clicked()
        {
            let v220_ok = validate_wgsl(STUDIO_OS_DIAGNOSTIC_V220_WGSL).is_ok();
            let all_wgsl = validate_all_builtin_wgsl_shaders();
            let wgsl_ok = v220_ok && all_wgsl.iter().all(|c| c.valid);
            let cat = tool_domain_catalog();
            let mcp_total: usize = cat.iter().map(|d| d.tool_count).sum();
            let mig = verify_all_schema_migrations();
            let rep = evaluate_studio_os_health(
                &cfg,
                all_wgsl.len(),
                wgsl_ok,
                mcp_total,
                cat.len(),
                mig.passed_versions,
            );
            let _ = FrameRate::FPS_30;
            self.diag_status = format!(
                "v{} ({}) | WGSL {}/20 ({}) | MCP {}/{} domains | Schema {} | Score {:.0}/100 | {}",
                rep.version,
                rep.roadmap_completed,
                rep.wgsl_count,
                if rep.wgsl_all_valid { "ALL OK" } else { "ERR" },
                rep.mcp_tool_count,
                rep.mcp_domain_count,
                rep.schema_migrations_passed,
                rep.overall_health_score,
                if rep.all_checks_green {
                    "ALL GREEN"
                } else {
                    "WARN"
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
                EditCommand::SetStudioOsDiagnostic {
                    studio_os_diagnostic: cfg,
                },
                Some("v220_diag"),
            );
        }

        ui.separator();
        ui.label(egui::RichText::new(&self.diag_status).monospace());
        changed
    }
}

//! v26.0「Studio OS Ultra — Zero-Downtime Live Play-Out, Archival Vault 2.0 & Complete Benchmark Suite」（#121〜#124）Studio Hub パネル
//!
//! - **#121** `ui_live_playout_scte35_tab`: 24/7 無停止オートメーション・プレイアウト（SCTE-35 ＆ 第 24 WGSL）
//! - **#122** `ui_lto_ltfs_vault_tab`: LTO / LTFS コールドアーカイブ Vault 2.0（USTAR TAR・Index XML・パリティ）
//! - **#123** `ui_wgsl_24_microbench_tab`: 全 24 WGSL パイプライン統合マイクロベンチマーク＆回帰プロファイラ
//! - **#124** `ui_studio_os_v26_certified_tab`: Studio OS v26.0 Ultra 完全認定スイート（124/124・168 MCP・24 WGSL）

use eframe::egui;
use ve_core::{
    BenchmarkResolutionTier, CommandSource, EditCommand, LtoGeneration, PlayoutFailoverMode,
    evaluate_playout_automation_schedule, evaluate_studio_os_v26_certification,
    evaluate_wgsl_pipeline_micro_benchmark, verify_ltfs_vault_archive_roundtrip,
};
use ve_mcp::{SharedEditorSession, tool_domain_catalog};
use ve_render::{PLAYOUT_SCTE35_V260_WGSL, validate_all_builtin_wgsl_shaders, validate_wgsl};

fn exec_gui(session: &SharedEditorSession, cmd: EditCommand, coalesce: Option<&str>) -> bool {
    let Ok(mut guard) = session.lock() else {
        return false;
    };
    let s = &mut *guard;
    s.bus
        .execute(&mut s.project, cmd, CommandSource::Gui, coalesce)
        .is_ok()
}

/// v26.0 #121〜#124 スタジオパネル状態
pub struct V260PanelsState {
    pub playout_status: String,
    pub vault_status: String,
    pub ltfs_xml_preview: String,
    pub bench_status: String,
    pub cert_status: String,
}

impl Default for V260PanelsState {
    fn default() -> Self {
        Self {
            playout_status: "24/7 無停止プレイアウト＆SCTE-35 CRC-32（全 24 WGSL）待機中".into(),
            vault_status: "LTO-8/9/10 LTFS Index v2.5 ＆ USTAR TAR Vault 待機中".into(),
            ltfs_xml_preview: String::new(),
            bench_status: "全 24 WGSL パイプライン統合マイクロベンチマーク 待機中".into(),
            cert_status: "Studio OS v26.0 Ultra（124/124・168 MCP / 26 ドメイン・24 WGSL）待機中"
                .into(),
        }
    }
}

impl V260PanelsState {
    /// #121: 24/7 無停止オートメーション・プレイアウト（SCTE-35 ＆ 第 24 WGSL）タブ（Deliver Hub）
    pub fn ui_live_playout_scte35_tab(
        &mut self,
        ui: &mut egui::Ui,
        session: &SharedEditorSession,
    ) -> bool {
        let mut changed = false;
        let mut cfg = match session.lock() {
            Ok(g) => g
                .project
                .active_scene()
                .map(|s| s.live_playout.clone())
                .unwrap_or_default(),
            Err(_) => return false,
        };

        ui.heading("📡 24/7 無停止オートメーション・プレイアウト（第 24 WGSL）(#121)");
        ui.label("ANSI/SCTE-35 広告挿入マーカー（MPEG-2 CRC-32 検証付）と障害時のフェイルセーフ緊急スレート自動切替を制御します。");
        ui.separator();

        let mut dirty = false;
        dirty |= ui
            .checkbox(
                &mut cfg.enabled,
                "24/7 プレイアウト＆SCTE-35 パスを有効化（第 24 WGSL）",
            )
            .changed();
        dirty |= ui
            .checkbox(
                &mut cfg.failover_active,
                "🚨 フェイルセーフ緊急切替テスト（SMPTE カラーバー / 保護動作）",
            )
            .changed();
        dirty |= ui
            .checkbox(&mut cfg.show_playout_hud, "ON-AIR / SCTE-35 HUD を表示")
            .changed();

        ui.horizontal(|ui| {
            ui.label("送出チャンネル ID:");
            dirty |= ui.text_edit_singleline(&mut cfg.channel_id).changed();
        });
        ui.horizontal_wrapped(|ui| {
            ui.label("フェイルセーフ方式:");
            for mode in [
                PlayoutFailoverMode::EmergencySlate,
                PlayoutFailoverMode::HoldLastGoodFrame,
                PlayoutFailoverMode::BackupPlaylistLoop,
            ] {
                if ui
                    .selectable_label(cfg.failover_mode == mode, mode.label())
                    .clicked()
                {
                    cfg.failover_mode = mode;
                    dirty = true;
                }
            }
        });

        if ui
            .button("🧪 SCTE-35 パケット生成・CRC-32 検証 ＋ 全 24 WGSL Naga 検証")
            .clicked()
        {
            cfg.sanitize();
            let rep = evaluate_playout_automation_schedule(&cfg);
            let wgsl_24 = validate_wgsl(PLAYOUT_SCTE35_V260_WGSL).is_ok();
            let all_wgsl = validate_all_builtin_wgsl_shaders();
            self.playout_status = format!(
                "{} | Events={} ({} bytes, CRC32={}) | AdBreak={:.1}s | WGSL24={} ({}/{}) | SHA256={}…",
                rep.channel_id,
                rep.splice_event_count,
                rep.total_scte35_bytes,
                rep.all_crc32_verified,
                rep.total_ad_break_sec,
                wgsl_24,
                all_wgsl.iter().filter(|c| c.valid).count(),
                all_wgsl.len(),
                &rep.schedule_sha256[..12],
            );
            cfg.enabled = true;
            dirty = true;
        }

        ui.label(&self.playout_status);

        if dirty
            && exec_gui(
                session,
                EditCommand::SetLivePlayout { live_playout: cfg },
                Some("v260.live_playout"),
            )
        {
            changed = true;
        }
        changed
    }

    /// #122: LTO / LTFS コールドアーカイブ Vault 2.0 タブ（Deliver Hub）
    pub fn ui_lto_ltfs_vault_tab(
        &mut self,
        ui: &mut egui::Ui,
        session: &SharedEditorSession,
    ) -> bool {
        let mut changed = false;
        let mut cfg = match session.lock() {
            Ok(g) => g
                .project
                .active_scene()
                .map(|s| s.lto_ltfs_vault.clone())
                .unwrap_or_default(),
            Err(_) => return false,
        };

        ui.heading("📼 LTO / LTFS コールドアーカイブ Vault 2.0 (#122)");
        ui.label("LTO-8/9/10 テープ向けに 512B POSIX USTAR TAR ヘッダ群・LTFS Index v2.5 XML マニフェスト・自己修復パリティ容量を検証生成します。");
        ui.separator();

        let mut dirty = false;
        dirty |= ui
            .checkbox(&mut cfg.enabled, "LTO/LTFS Vault 検証 HUD を有効化")
            .changed();
        ui.horizontal(|ui| {
            ui.label("テープバーコード:");
            dirty |= ui.text_edit_singleline(&mut cfg.tape_barcode).changed();
        });
        ui.horizontal_wrapped(|ui| {
            ui.label("LTO 世代:");
            for gen_kind in [
                LtoGeneration::Lto8TwelveTb,
                LtoGeneration::Lto9EighteenTb,
                LtoGeneration::Lto10ThirtySixTb,
            ] {
                if ui
                    .selectable_label(cfg.generation == gen_kind, gen_kind.label())
                    .clicked()
                {
                    cfg.generation = gen_kind;
                    dirty = true;
                }
            }
        });
        dirty |= ui
            .add(
                egui::Slider::new(&mut cfg.parity_redundancy_pct, 5..=50)
                    .text("パリティ冗長率 (%)"),
            )
            .changed();

        if ui
            .button("🧪 USTAR TAR ヘッダ＆LTFS Index v2.5 XML 検証生成")
            .clicked()
        {
            cfg.sanitize();
            let (xml, rep) = verify_ltfs_vault_archive_roundtrip(&cfg);
            self.ltfs_xml_preview = xml;
            self.vault_status = format!(
                "{} ({}) | Files={} | USTAR={} | Parity={} MB | Used={:.4}% | SHA256={}…",
                rep.tape_barcode,
                rep.generation.label(),
                rep.file_count,
                rep.ustar_headers_valid,
                rep.parity_bytes / (1024 * 1024),
                rep.capacity_used_pct,
                &rep.archive_sha256[..12],
            );
            cfg.enabled = true;
            dirty = true;
        }

        ui.label(&self.vault_status);
        if !self.ltfs_xml_preview.is_empty() {
            egui::ScrollArea::vertical()
                .max_height(110.0)
                .show(ui, |ui| {
                    ui.monospace(&self.ltfs_xml_preview);
                });
        }

        if dirty
            && exec_gui(
                session,
                EditCommand::SetLtoLtfsVault {
                    lto_ltfs_vault: cfg,
                },
                Some("v260.lto_ltfs_vault"),
            )
        {
            changed = true;
        }
        changed
    }

    /// #123: 全 24 WGSL パイプライン統合マイクロベンチマークタブ（VFX Hub）
    pub fn ui_wgsl_24_microbench_tab(
        &mut self,
        ui: &mut egui::Ui,
        session: &SharedEditorSession,
    ) -> bool {
        let mut changed = false;
        let mut cfg = match session.lock() {
            Ok(g) => g
                .project
                .active_scene()
                .map(|s| s.wgsl_bench_suite.clone())
                .unwrap_or_default(),
            Err(_) => return false,
        };

        ui.heading("⏱ 全 24 WGSL パイプライン統合マイクロベンチマーク (#123)");
        ui.label("v0.2〜v26.0 全 24 本組み込み WGSL シェーダーを一括 Naga 検証し、1080p/4K/8K 帯域プロファイルと回帰トレースを算出します。");
        ui.separator();

        let mut dirty = false;
        dirty |= ui
            .checkbox(
                &mut cfg.enabled,
                "全 24 WGSL マイクロベンチマーク HUD を有効化",
            )
            .changed();
        ui.horizontal_wrapped(|ui| {
            ui.label("ターゲット解像度:");
            for tier in [
                BenchmarkResolutionTier::Hd1080p,
                BenchmarkResolutionTier::Uhd4k,
                BenchmarkResolutionTier::Uhd8k,
            ] {
                if ui
                    .selectable_label(cfg.resolution_tier == tier, tier.label())
                    .clicked()
                {
                    cfg.resolution_tier = tier;
                    dirty = true;
                }
            }
        });
        dirty |= ui
            .add(egui::Slider::new(&mut cfg.target_fps, 24.0..=120.0).text("ターゲット FPS"))
            .changed();

        if ui
            .button("🚀 全 24 WGSL 統合マイクロベンチマーク実行")
            .clicked()
        {
            cfg.sanitize();
            let checks = validate_all_builtin_wgsl_shaders();
            let tuples: Vec<(&str, &str, bool)> = checks
                .iter()
                .map(|c| (c.name, c.milestone, c.valid))
                .collect();
            let rep = evaluate_wgsl_pipeline_micro_benchmark(&cfg, &tuples);
            self.bench_status = format!(
                "{} | Shaders={}/{} | Total={:.2}ms / Budget={:.2}ms | Realtime={} | Trace={}…",
                rep.resolution_tier.label(),
                rep.valid_shaders,
                rep.total_shaders,
                rep.aggregate_pipeline_ms,
                rep.frame_budget_ms,
                rep.meets_realtime_budget,
                &rep.trace_sha256[..12],
            );
            cfg.enabled = true;
            dirty = true;
        }

        ui.label(&self.bench_status);

        if dirty
            && exec_gui(
                session,
                EditCommand::SetWgslBenchSuite {
                    wgsl_bench_suite: cfg,
                },
                Some("v260.wgsl_bench"),
            )
        {
            changed = true;
        }
        changed
    }

    /// #124: Studio OS v26.0 Ultra 完全認定スイートタブ（Deliver Hub）
    pub fn ui_studio_os_v26_certified_tab(
        &mut self,
        ui: &mut egui::Ui,
        session: &SharedEditorSession,
    ) -> bool {
        let mut changed = false;
        let mut cfg = match session.lock() {
            Ok(g) => g
                .project
                .active_scene()
                .map(|s| s.studio_os_v26_certified.clone())
                .unwrap_or_default(),
            Err(_) => return false,
        };

        ui.heading("🏆 Studio OS v26.0 Ultra 完全認定スイート (#124)");
        ui.label("ロードマップ全 124/124 項目・全 168 MCP ツール / 26 ドメイン・全 24 本 WGSL・ゼロ unsafe を一括自己認定し証明書を発行します。");
        ui.separator();

        let mut dirty = false;
        dirty |= ui
            .checkbox(
                &mut cfg.enabled,
                "Studio OS v26.0 Ultra ゴールド認定シール HUD を表示",
            )
            .changed();

        if ui
            .button("🏆 Studio OS v26.0 Ultra 完全認定を実行（124/124）")
            .clicked()
        {
            cfg.sanitize();
            let cat = tool_domain_catalog();
            let domains = cat.len();
            let tools: usize = cat.iter().map(|d| d.tool_count).sum();
            let wgsl = validate_all_builtin_wgsl_shaders();
            let wgsl_ok = wgsl.iter().filter(|c| c.valid).count();
            let rep = evaluate_studio_os_v26_certification(&cfg, 124, tools, domains, wgsl_ok);
            self.cert_status = format!(
                "v{} | CERTIFIED={} ({}/{}) | Roadmap={} | MCP={}/{} | WGSL={}/{} | Seal={}…",
                rep.version,
                rep.certified_ultra_pass,
                rep.passed_checks,
                rep.total_checks,
                rep.roadmap_completed,
                tools,
                domains,
                wgsl_ok,
                wgsl.len(),
                &rep.certificate_sha256[..12],
            );
            cfg.enabled = true;
            dirty = true;
        }

        ui.label(&self.cert_status);

        if dirty
            && exec_gui(
                session,
                EditCommand::SetStudioOsV26Certified {
                    studio_os_v26_certified: cfg,
                },
                Some("v260.certified"),
            )
        {
            changed = true;
        }
        changed
    }
}

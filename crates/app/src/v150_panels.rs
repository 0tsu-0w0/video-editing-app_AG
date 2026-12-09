//! v15.0 #77〜#80 Hyper-Real GPU Engine, 3D Gaussian Splatting & Spatial Atmos Audio スタジオパネル
//!
//! - **#77** `ui_gpu_surface_present_tab`: リアルタイム GPU プレビュー直結スワップチェーン＆フレームペーシング・13 WGSL 検証
//! - **#78** `ui_filmstrip_waveform_pyramid_tab`: マルチスレッド非同期フィルムストリップ ＆ 4 段階マルチ解像度波形ピラミッド
//! - **#79** `ui_gaussian_splat_nerf_tab`: 3D ガウシアンスプラッティング（3DGS `.ply`）＆ 簡易 NeRF ボリューム合成
//! - **#80** `ui_spatial_atmos_adm_tab`: Dolby Atmos 互換 ADM BWF ＆ 3D オブジェクト空間音響ミキサー／バイノーラル HRTF モニタ

use egui::{Color32, Pos2, Rect, RichText, Stroke, Ui, Vec2};
use std::path::PathBuf;
use ve_audio::{
    export_atmos_adm_bwf_file, render_atmos_binaural_preview_stereo,
    render_atmos_multichannel_adm_pcm,
};
use ve_core::{
    AdmBwfInspectSummary, AtmosAudioObject, AtmosBedLayout, AtmosTrajectoryPreset, CommandSource,
    EditCommand, FilmstripThumbSlot, FramePacingTelemetry, GaussianRenderMode,
    GaussianSplat3DConfig, GaussianSplatPreset, GpuSurfacePresentConfig, GpuSurfacePresentMode,
    ItemId, ItemKind, MediaThumbnailWaveformConfig, MultiResWaveformPyramid, RationalTime,
    SpatialAtmosConfig, SurfaceColorFormat, TimelineItem, build_multires_waveform_pyramid,
    encode_3dgs_ply_ascii, encode_adm_bwf_wav, evaluate_atmos_object_position,
    generate_procedural_3dgs_splats, inspect_adm_bwf_wav, parse_3dgs_ply,
};
use ve_mcp::SharedEditorSession;
use ve_render::{
    benchmark_gpu_surface_present, generate_filmstrip_thumbnails_parallel,
    render_gaussian_splat_3d_item, validate_all_builtin_wgsl_shaders,
};

fn exec_gui(session: &SharedEditorSession, cmd: EditCommand, coalesce_key: Option<&str>) -> bool {
    let Ok(mut guard) = session.lock() else {
        return false;
    };
    let s = &mut *guard;
    s.bus
        .execute(&mut s.project, cmd, CommandSource::Gui, coalesce_key)
        .is_ok()
}

/// v15.0 #77〜#80 統合スタジオパネル状態
pub struct V150PanelsState {
    // --- #77 GPU Surface Present ---
    bench_preset: usize, // 0=1080p, 1=4K, 2=8K
    last_pacing: Option<FramePacingTelemetry>,
    surface_status: String,

    // --- #78 Filmstrip & Multi-Res Waveform Pyramid ---
    last_filmstrip: Vec<FilmstripThumbSlot>,
    last_waveform: Option<MultiResWaveformPyramid>,
    waveform_viewport_px: usize,
    pyramid_status: String,

    // --- #79 3DGS & NeRF ---
    gs_draft: GaussianSplat3DConfig,
    ply_export_path: String,
    gs_status: String,

    // --- #80 Dolby Atmos ADM BWF ---
    new_obj_name: String,
    new_obj_traj: AtmosTrajectoryPreset,
    new_obj_elev: f32,
    adm_export_path: String,
    radar_preview_time: f64,
    last_binaural_stats: Option<(f32, f32)>,
    last_adm_summary: Option<AdmBwfInspectSummary>,
    atmos_status: String,
}

impl Default for V150PanelsState {
    fn default() -> Self {
        Self {
            bench_preset: 1,
            last_pacing: None,
            surface_status:
                "Rgba16Float ゼロコピー直結スワップチェーンと全 23 本組み込み WGSL を検証できます"
                    .into(),
            last_filmstrip: Vec::new(),
            last_waveform: None,
            waveform_viewport_px: 320,
            pyramid_status:
                "std::thread::scope 並列サムネイル生成と 4 段階 (1x/4x/16x/64x) 波形ピラミッドを管理"
                    .into(),
            gs_draft: GaussianSplat3DConfig::default(),
            ply_export_path: "scene_3dgs.ply".into(),
            gs_status: "3DGS (.ply ASCII/Binary) と簡易 NeRF ボリューム合成をタイムラインへ配置"
                .into(),
            new_obj_name: "Spatial Object".into(),
            new_obj_traj: AtmosTrajectoryPreset::OrbitListener,
            new_obj_elev: 0.45,
            adm_export_path: "atmos_master_adm.wav".into(),
            radar_preview_time: 0.0,
            last_binaural_stats: None,
            last_adm_summary: None,
            atmos_status:
                "7.1.4 / 5.1.2 ベッド ＋ 最大 16 個の 3D オーディオオブジェクトを ADM BWF 書き出し"
                    .into(),
        }
    }
}

impl V150PanelsState {
    // =========================================================================
    // #77: リアルタイム GPU プレビュー直結 ＆ スワップチェーン最適化
    // =========================================================================
    pub fn ui_gpu_surface_present_tab(
        &mut self,
        ui: &mut Ui,
        session: &SharedEditorSession,
    ) -> bool {
        let mut dirty = false;
        ui.heading("⚡ GPU プレビュー直結スワップチェーン最適化 (#77)");
        ui.weak(
            "CPU リードバックを撤廃する Direct Zero-Copy Surface Present（Rgba16Float / HDR10 PQ / Mailbox VSync）と全 23 本組み込み WGSL を制御します。",
        );
        ui.separator();

        let mut cfg: GpuSurfacePresentConfig = session
            .lock()
            .map(|g| g.project.gpu_surface.clone())
            .unwrap_or_default();
        let before = cfg.clone();

        ui.horizontal_wrapped(|ui| {
            ui.checkbox(&mut cfg.enabled, "GPU Surface 直結を有効化");
            ui.checkbox(&mut cfg.vsync_mailbox, "Mailbox 低遅延 VSync");
            ui.checkbox(&mut cfg.hdr_passthrough, "HDR10 PQ パススルー");
            ui.checkbox(&mut cfg.show_pacing_overlay, "ペーシング HUD バー表示");
        });

        ui.horizontal_wrapped(|ui| {
            ui.label("Present モード:");
            for &m in GpuSurfacePresentMode::ALL {
                if ui
                    .selectable_label(cfg.mode == m, m.display_name())
                    .clicked()
                {
                    cfg.mode = m;
                }
            }
        });

        ui.horizontal_wrapped(|ui| {
            ui.label("Surface 形式:");
            for &f in SurfaceColorFormat::ALL {
                if ui
                    .selectable_label(cfg.surface_format == f, f.display_name())
                    .clicked()
                {
                    cfg.surface_format = f;
                }
            }
        });

        ui.horizontal(|ui| {
            ui.label("目標リフレッシュ (Hz):");
            ui.add(egui::Slider::new(&mut cfg.target_present_hz, 24..=240));
            ui.label("Frames-in-Flight:");
            ui.add(egui::Slider::new(&mut cfg.max_frames_in_flight, 1..=4));
        });

        if cfg != before
            && exec_gui(
                session,
                EditCommand::SetGpuSurfacePresent {
                    gpu_surface: cfg.clone(),
                },
                Some("v150_gpu_surface"),
            )
        {
            dirty = true;
            self.surface_status = format!(
                "GPU Surface 設定を更新: {} / {}",
                cfg.mode.display_name(),
                cfg.surface_format.display_name()
            );
        }

        ui.separator();
        ui.horizontal_wrapped(|ui| {
            ui.label("ベンチ解像度:");
            for (idx, label) in [(0, "1080p"), (1, "4K UHD"), (2, "8K UHD")] {
                if ui
                    .selectable_label(self.bench_preset == idx, label)
                    .clicked()
                {
                    self.bench_preset = idx;
                }
            }
            if ui
                .button("🚀 ペーシング実測 ＆ 全 23 WGSL Naga 検証")
                .clicked()
            {
                let (bw, bh) = match self.bench_preset {
                    0 => (1920, 1080),
                    2 => (7680, 4320),
                    _ => (3840, 2160),
                };
                let tel = benchmark_gpu_surface_present(bw, bh, &cfg);
                let wgsl = validate_all_builtin_wgsl_shaders();
                let ok_count = wgsl.iter().filter(|w| w.valid).count();
                self.surface_status = format!(
                    "{}×{}: {:.1} fps ({:.2} ms) | DMA 削減 {:.1}% | WGSL {}/{} 有効",
                    tel.width,
                    tel.height,
                    tel.estimated_present_fps,
                    tel.frame_time_ms,
                    tel.dma_bytes_saved_pct,
                    ok_count,
                    wgsl.len()
                );
                self.last_pacing = Some(tel);
            }
        });

        if let Some(tel) = &self.last_pacing {
            ui.group(|ui| {
                ui.label(
                    RichText::new(format!(
                        "Zero-Copy: {} | 推定 Present: {:.1} fps ({:.2} ms/frame) | CPU リードバック: {} B/frame | DMA 削減率: {:.1}% | 検証済み WGSL: {} 本",
                        if tel.zero_copy_active { "ON" } else { "CPU Fallback" },
                        tel.estimated_present_fps,
                        tel.frame_time_ms,
                        tel.cpu_readback_bytes_per_frame,
                        tel.dma_bytes_saved_pct,
                        tel.validated_wgsl_count
                    ))
                    .color(Color32::from_rgb(130, 235, 165)),
                );
            });
        }
        ui.weak(&self.surface_status);
        dirty
    }

    // =========================================================================
    // #78: マルチスレッド非同期フィルムストリップ ＆ 4 段階マルチ解像度波形ピラミッド
    // =========================================================================
    pub fn ui_filmstrip_waveform_pyramid_tab(
        &mut self,
        ui: &mut Ui,
        session: &SharedEditorSession,
    ) -> bool {
        let mut dirty = false;
        ui.heading("🎞 非同期フィルムストリップ ＆ 4 段階マルチ解像度波形ピラミッド (#78)");
        ui.weak(
            "std::thread::scope 並列ワーカーでタイムラインサムネイルを非同期生成し、ズーム幅に応じた 4 段階 (1×/4×/16×/64×) 波形ピラミッドを O(1) 切替します。",
        );
        ui.separator();

        let mut cfg: MediaThumbnailWaveformConfig = session
            .lock()
            .map(|g| g.project.media_pyramid.clone())
            .unwrap_or_default();
        let before = cfg.clone();

        ui.horizontal_wrapped(|ui| {
            ui.checkbox(
                &mut cfg.async_filmstrip_enabled,
                "非同期フィルムストリップ有効",
            );
            ui.label("波形 MIP レベル数:");
            ui.add(egui::Slider::new(&mut cfg.waveform_mip_levels, 1..=4));
        });
        ui.horizontal(|ui| {
            ui.label("サムネ枚数:");
            ui.add(egui::Slider::new(&mut cfg.thumbs_per_clip, 2..=24));
            ui.label("並列スレッド:");
            ui.add(egui::Slider::new(&mut cfg.worker_threads, 1..=8));
        });
        ui.horizontal(|ui| {
            ui.label("幅 (px):");
            ui.add(egui::Slider::new(&mut cfg.thumb_width, 48..=240));
            ui.label("高さ (px):");
            ui.add(egui::Slider::new(&mut cfg.thumb_height, 27..=135));
            ui.label("基底サンプル/bin:");
            ui.add(egui::Slider::new(&mut cfg.base_samples_per_bin, 64..=1024));
        });

        if cfg != before
            && exec_gui(
                session,
                EditCommand::SetMediaPyramidConfig {
                    media_pyramid: cfg.clone(),
                },
                Some("v150_media_pyramid"),
            )
        {
            dirty = true;
        }

        ui.horizontal_wrapped(|ui| {
            if ui.button("🎞 並列フィルムストリップ生成").clicked()
                && let Ok(guard) = session.lock()
            {
                let slots = generate_filmstrip_thumbnails_parallel(
                    &guard.project,
                    guard.project.active_scene_id,
                    &cfg,
                );
                self.pyramid_status = format!(
                    "{} 枚のサムネイルを {} スレッドで並列生成完了",
                    slots.len(),
                    cfg.worker_threads
                );
                self.last_filmstrip = slots;
            }
            if ui.button("📊 4 段階波形ピラミッド構築").clicked() {
                let sr = 48_000u32;
                let frames = sr as usize * 3;
                let mut mono = Vec::with_capacity(frames);
                for i in 0..frames {
                    let t = i as f32 / sr as f32;
                    let env = 0.2 + 0.75 * (t * 3.1).sin().abs();
                    mono.push((2.0 * std::f32::consts::PI * 260.0 * t).sin() * env);
                }
                let pyr = build_multires_waveform_pyramid(&mono, sr, cfg.base_samples_per_bin);
                self.pyramid_status = format!(
                    "4 段階ピラミッド生成完了（Level0: {} bins → Level3: {} bins）",
                    pyr.levels.first().map(|l| l.bins.len()).unwrap_or(0),
                    pyr.levels.last().map(|l| l.bins.len()).unwrap_or(0)
                );
                self.last_waveform = Some(pyr);
            }
        });

        if !self.last_filmstrip.is_empty() {
            ui.separator();
            ui.label(RichText::new("生成済みフィルムストリップ・スロット:").strong());
            ui.horizontal_wrapped(|ui| {
                for slot in &self.last_filmstrip {
                    let c = Color32::from_rgb(
                        slot.mean_rgb_u8[0],
                        slot.mean_rgb_u8[1],
                        slot.mean_rgb_u8[2],
                    );
                    ui.group(|ui| {
                        let (rect, _) =
                            ui.allocate_exact_size(Vec2::new(64.0, 22.0), egui::Sense::hover());
                        ui.painter().rect_filled(rect, 3.0, c);
                        ui.small(format!(
                            "{:.2}s #{}",
                            slot.time_sec,
                            &slot.content_hash_hex[..6.min(slot.content_hash_hex.len())]
                        ));
                    });
                }
            });
        }

        if let Some(pyr) = &self.last_waveform {
            ui.separator();
            ui.horizontal(|ui| {
                ui.label("仮想ビューポート幅 (px):");
                ui.add(egui::Slider::new(&mut self.waveform_viewport_px, 40..=1600));
            });
            let dur = pyr.duration_sec.max(0.1);
            let px_per_sec = (self.waveform_viewport_px as f64 / dur).max(1.0);
            let (mip_idx, bins) = pyr.query_for_zoom(px_per_sec, 0.0, dur);
            ui.label(format!(
                "自動選択 MIP Level: {} (倍率 {}×) | 描画 bin 数: {}",
                mip_idx,
                pyr.levels
                    .get(mip_idx)
                    .map(|l| l.downsample_factor)
                    .unwrap_or(1),
                bins.len()
            ));
            let (rect, _) = ui.allocate_exact_size(
                Vec2::new(ui.available_width().min(540.0), 60.0),
                egui::Sense::hover(),
            );
            let painter = ui.painter();
            painter.rect_filled(rect, 4.0, Color32::from_rgb(18, 22, 30));
            if !bins.is_empty() {
                let step = (bins.len() as f32 / rect.width().max(1.0)).max(1.0);
                let cols = rect.width().max(1.0) as usize;
                let mid_y = rect.center().y;
                for col in 0..cols {
                    let b_idx = ((col as f32 * step) as usize).min(bins.len() - 1);
                    let bin = bins[b_idx];
                    let x = rect.left() + col as f32;
                    let y0 = mid_y - bin.max.clamp(0.0, 1.0) * (rect.height() * 0.45);
                    let y1 = mid_y - bin.min.clamp(-1.0, 0.0) * (rect.height() * 0.45);
                    painter.line_segment(
                        [Pos2::new(x, y0), Pos2::new(x, y1)],
                        Stroke::new(1.0, Color32::from_rgb(80, 210, 245)),
                    );
                }
            }
        }

        ui.weak(&self.pyramid_status);
        dirty
    }

    // =========================================================================
    // #79: 3D ガウシアンスプラッティング（3DGS `.ply`）＆ 簡易 NeRF ボリューム合成
    // =========================================================================
    pub fn ui_gaussian_splat_nerf_tab(
        &mut self,
        ui: &mut Ui,
        session: &SharedEditorSession,
        selected_item: Option<ItemId>,
    ) -> bool {
        let mut dirty = false;
        ui.heading("🌌 3D ガウシアンスプラッティング（3DGS .ply）＆ 簡易 NeRF 合成 (#79)");
        ui.weak(
            "EWA 楕円体ガウス α 深度ソートと SH-L1 ビュー依存色、簡易 NeRF 放射輝度場ボリュームレイマーチをタイムライン上でリアルタイム合成します。",
        );
        ui.separator();

        ui.horizontal_wrapped(|ui| {
            ui.label("プリセット:");
            for &preset in GaussianSplatPreset::ALL {
                if ui
                    .selectable_label(self.gs_draft.preset == preset, preset.display_name())
                    .clicked()
                {
                    self.gs_draft = GaussianSplat3DConfig::from_preset(preset);
                }
            }
        });

        ui.horizontal_wrapped(|ui| {
            ui.label("描画モード:");
            for &mode in GaussianRenderMode::ALL {
                if ui
                    .selectable_label(self.gs_draft.render_mode == mode, mode.display_name())
                    .clicked()
                {
                    self.gs_draft.render_mode = mode;
                }
            }
        });

        ui.horizontal(|ui| {
            ui.label("スプラット数:");
            ui.add(egui::Slider::new(&mut self.gs_draft.splat_count, 32..=1024));
            ui.label("スケール:");
            ui.add(egui::Slider::new(
                &mut self.gs_draft.splat_scale,
                0.25..=3.0,
            ));
        });
        ui.horizontal(|ui| {
            ui.label("カメラ Yaw:");
            ui.add(egui::Slider::new(
                &mut self.gs_draft.camera_yaw_deg,
                -180.0..=180.0,
            ));
            ui.label("Pitch:");
            ui.add(egui::Slider::new(
                &mut self.gs_draft.camera_pitch_deg,
                -75.0..=75.0,
            ));
            ui.label("距離:");
            ui.add(egui::Slider::new(
                &mut self.gs_draft.camera_distance,
                1.5..=10.0,
            ));
        });
        ui.horizontal(|ui| {
            ui.label("周回速度 (°/s):");
            ui.add(egui::Slider::new(
                &mut self.gs_draft.orbit_speed_deg_s,
                -180.0..=180.0,
            ));
            ui.label("NeRF ステップ:");
            ui.add(egui::Slider::new(
                &mut self.gs_draft.nerf_raymarch_steps,
                8..=40,
            ));
        });
        ui.horizontal(|ui| {
            ui.label("外部 .ply パス:");
            ui.text_edit_singleline(&mut self.gs_draft.ply_path);
        });

        ui.horizontal_wrapped(|ui| {
            if ui.button("➕ タイムラインへ 3DGS/NeRF 追加").clicked()
                && let Ok(guard) = session.lock()
            {
                let start = guard.playhead;
                drop(guard);
                let item = TimelineItem::new(
                    format!("3DGS {}", self.gs_draft.preset.display_name()),
                    start,
                    RationalTime::from_seconds(5.0),
                    ItemKind::GaussianSplat3D {
                        config: Box::new(self.gs_draft.clone()),
                    },
                );
                if exec_gui(
                    session,
                    EditCommand::AddObject {
                        layer_index: 0,
                        item,
                    },
                    None,
                ) {
                    dirty = true;
                    self.gs_status = "3DGS / NeRF アイテムをタイムラインへ追加しました".into();
                }
            }
            if let Some(item_id) = selected_item
                && ui.button("🔄 選択中 3DGS アイテムを更新").clicked()
                && exec_gui(
                    session,
                    EditCommand::SetGaussianSplat3D {
                        item_id,
                        config: Box::new(self.gs_draft.clone()),
                    },
                    Some("v150_3dgs_update"),
                )
            {
                dirty = true;
                self.gs_status = "選択中 3DGS アイテム設定を更新しました".into();
            }
            if ui.button("🧪 描画＆ .ply 往復セルフテスト").clicked() {
                let splats = generate_procedural_3dgs_splats(
                    self.gs_draft.preset,
                    self.gs_draft.splat_count.min(128),
                );
                let ply = encode_3dgs_ply_ascii(&splats);
                let parsed = parse_3dgs_ply(ply.as_bytes()).map(|v| v.len()).unwrap_or(0);
                let img = render_gaussian_splat_3d_item(&self.gs_draft, None, 0.4, 160, 120);
                let vis = img.pixels.iter().filter(|p| p.a > 0.1).count();
                self.gs_status = format!(
                    "3DGS .ply 往復 {}/{} 点 OK | プレビュー描画 {} 有効ピクセル",
                    parsed,
                    splats.len(),
                    vis
                );
            }
        });

        ui.horizontal(|ui| {
            ui.label(".ply 書き出し先:");
            ui.text_edit_singleline(&mut self.ply_export_path);
            if ui.button("💾 .ply 書き出し").clicked() {
                let splats = generate_procedural_3dgs_splats(
                    self.gs_draft.preset,
                    self.gs_draft.splat_count,
                );
                let ply = encode_3dgs_ply_ascii(&splats);
                match std::fs::write(&self.ply_export_path, ply.as_bytes()) {
                    Ok(_) => {
                        self.gs_status = format!(
                            "{} へ {} スプラット (.ply {} bytes) を書き出しました",
                            self.ply_export_path,
                            splats.len(),
                            ply.len()
                        );
                    }
                    Err(e) => self.gs_status = format!("書き出しエラー: {e}"),
                }
            }
        });

        ui.weak(&self.gs_status);
        dirty
    }

    // =========================================================================
    // #80: Dolby Atmos 互換 ADM BWF ＆ 3D オブジェクト空間音響ミキサー
    // =========================================================================
    pub fn ui_spatial_atmos_adm_tab(&mut self, ui: &mut Ui, session: &SharedEditorSession) -> bool {
        let mut dirty = false;
        ui.heading("🎧 Dolby Atmos 互換 ADM BWF ＆ 3D 空間音響ミキサー (#80)");
        ui.weak(
            "7.1.4 / 5.1.2 / 5.1 ベッド ＋ 最大 16 個の 3D オーディオオブジェクトを配置し、リアルタイム・バイノーラル HRTF 試聴と ITU-R BS.2076 ADM BWF (.wav) 書き出しを行います。",
        );
        ui.separator();

        let mut cfg = match session.lock() {
            Ok(g) => g
                .project
                .active_scene()
                .map(|s| s.spatial_atmos.clone())
                .unwrap_or_default(),
            Err(_) => return false,
        };
        let before = cfg.clone();

        ui.horizontal_wrapped(|ui| {
            ui.checkbox(&mut cfg.enabled, "Dolby Atmos 空間バス有効");
            ui.checkbox(
                &mut cfg.binaural_hrtf_monitor,
                "バイノーラル HRTF ヘッドホン試聴",
            );
            ui.label("目標 LUFS:");
            ui.add(egui::Slider::new(
                &mut cfg.master_lufs_target,
                -24.0..=-12.0,
            ));
        });
        ui.horizontal_wrapped(|ui| {
            ui.label("ベッド構成:");
            for &b in AtmosBedLayout::ALL {
                if ui
                    .selectable_label(cfg.bed_layout == b, b.display_name())
                    .clicked()
                {
                    cfg.bed_layout = b;
                }
            }
        });

        // 3D オブジェクト一覧 & トップダウン X-Y レーダー可視化
        ui.separator();
        ui.horizontal(|ui| {
            ui.label("レーダー試聴時刻 (s):");
            ui.add(egui::Slider::new(&mut self.radar_preview_time, 0.0..=10.0));
        });
        let (radar_rect, _) = ui.allocate_exact_size(Vec2::new(220.0, 140.0), egui::Sense::hover());
        let painter = ui.painter();
        painter.rect_filled(radar_rect, 6.0, Color32::from_rgb(18, 24, 34));
        let center = radar_rect.center();
        painter.circle_stroke(
            center,
            52.0,
            Stroke::new(1.0, Color32::from_rgb(60, 80, 110)),
        );
        painter.circle_filled(center, 4.0, Color32::from_rgb(230, 230, 240));
        for obj in &cfg.objects {
            let (pos, _) = evaluate_atmos_object_position(obj, self.radar_preview_time);
            let px = center.x + pos[0].clamp(-1.0, 1.0) * 52.0;
            let py = center.y - pos[1].clamp(-1.0, 1.0) * 52.0;
            let r = 4.0 + pos[2].clamp(0.0, 1.0) * 4.5;
            painter.circle_filled(Pos2::new(px, py), r, Color32::from_rgb(85, 215, 255));
        }

        // オブジェクト追加フォーム
        ui.horizontal_wrapped(|ui| {
            ui.label("新規オブジェクト:");
            ui.text_edit_singleline(&mut self.new_obj_name);
            for &tr in AtmosTrajectoryPreset::ALL {
                if ui
                    .selectable_label(self.new_obj_traj == tr, tr.display_name())
                    .clicked()
                {
                    self.new_obj_traj = tr;
                }
            }
            ui.label("高さ Z:");
            ui.add(egui::Slider::new(&mut self.new_obj_elev, 0.0..=1.0));
            if cfg.objects.len() < 16 && ui.button("➕ 3D オブジェクト追加").clicked() {
                let next_id = cfg.objects.len() as u32 + 1;
                cfg.objects.push(AtmosAudioObject {
                    object_id: next_id,
                    name: self.new_obj_name.clone(),
                    linked_layer_index: 0,
                    position: [0.0, 0.7, self.new_obj_elev],
                    gain_db: 0.0,
                    spread: 0.2,
                    trajectory: self.new_obj_traj,
                    cycle_sec: 4.0,
                    keyframes: Vec::new(),
                });
                cfg.enabled = true;
            }
        });

        let mut remove_idx: Option<usize> = None;
        for (idx, obj) in cfg.objects.iter_mut().enumerate() {
            ui.horizontal_wrapped(|ui| {
                ui.label(format!(
                    "#{} {} ({})",
                    obj.object_id,
                    obj.name,
                    obj.trajectory.display_name()
                ));
                ui.add(egui::Slider::new(&mut obj.gain_db, -24.0..=6.0).text("dB"));
                if ui.small_button("🗑").clicked() {
                    remove_idx = Some(idx);
                }
            });
        }
        if let Some(i) = remove_idx {
            cfg.objects.remove(i);
        }

        if cfg != before
            && exec_gui(
                session,
                EditCommand::SetSpatialAtmos {
                    spatial_atmos: cfg.clone(),
                },
                Some("v150_spatial_atmos"),
            )
        {
            dirty = true;
        }

        ui.separator();
        ui.horizontal_wrapped(|ui| {
            if ui.button("🎧 バイノーラル HRTF 試聴解析").clicked() {
                let tracks = synth_preview_tracks(&cfg, 0.25);
                let stereo = render_atmos_binaural_preview_stereo(&cfg, &tracks);
                let peak = stereo.iter().fold(0.0_f32, |m, &s| m.max(s.abs()));
                let rms =
                    (stereo.iter().map(|s| s * s).sum::<f32>() / stereo.len().max(1) as f32).sqrt();
                self.last_binaural_stats = Some((peak, rms));
                self.atmos_status = format!(
                    "バイノーラル HRTF 合成完了: Peak {:.3} / RMS {:.3} ({} オブジェクト)",
                    peak,
                    rms,
                    cfg.objects.len()
                );
            }
            ui.label("ADM BWF 出力先:");
            ui.text_edit_singleline(&mut self.adm_export_path);
            if ui.button("💾 ADM BWF (.wav) 書き出し＆検証").clicked() {
                let tracks = synth_preview_tracks(&cfg, 0.25);
                let out_path = PathBuf::from(&self.adm_export_path);
                match export_atmos_adm_bwf_file(&out_path, &cfg, &tracks) {
                    Ok(sum) => {
                        self.atmos_status = format!(
                            "ADM BWF 書き出し成功: {}ch {}Hz | bext={} axml={} ({}B) chna={} ({} UID)",
                            sum.channels,
                            sum.sample_rate,
                            sum.has_bext,
                            sum.has_axml,
                            sum.axml_bytes,
                            sum.has_chna,
                            sum.chna_uid_count
                        );
                        self.last_adm_summary = Some(sum);
                    }
                    Err(e) => {
                        // フォールバックでメモリ検証だけでも実施
                        let (chs, pcm) = render_atmos_multichannel_adm_pcm(&cfg, &tracks);
                        if let Ok(bytes) = encode_adm_bwf_wav(&cfg, chs, &pcm)
                            && let Ok(sum) = inspect_adm_bwf_wav(&bytes)
                        {
                            self.last_adm_summary = Some(sum);
                        }
                        self.atmos_status = format!("ファイル書き出しエラー: {e}");
                    }
                }
            }
        });

        if let Some((peak, rms)) = self.last_binaural_stats {
            ui.small(format!(
                "Binaural HRTF Output: Peak = {:.3} linear | RMS = {:.3} linear",
                peak, rms
            ));
        }
        if let Some(sum) = &self.last_adm_summary {
            ui.label(
                RichText::new(format!(
                    "ADM BWF 検証済: RIFF/WAVE={} | Chunks={:?} | {}ch @ {}Hz | axml={}B | chna={} UIDs",
                    sum.valid_riff_wave,
                    sum.chunks,
                    sum.channels,
                    sum.sample_rate,
                    sum.axml_bytes,
                    sum.chna_uid_count
                ))
                .color(Color32::from_rgb(140, 230, 175)),
            );
        }
        ui.weak(&self.atmos_status);
        let _ = Rect::NOTHING;
        dirty
    }
}

fn synth_preview_tracks(cfg: &SpatialAtmosConfig, duration_sec: f64) -> Vec<Vec<f32>> {
    let sr = cfg.sample_rate.max(8_000) as f32;
    let frames = (duration_sec * sr as f64).round().clamp(160.0, 240_000.0) as usize;
    cfg.objects
        .iter()
        .enumerate()
        .map(|(i, _)| {
            let hz = 220.0 + (i as f32) * 95.0;
            (0..frames)
                .map(|n| (2.0 * std::f32::consts::PI * hz * n as f32 / sr).sin() * 0.35)
                .collect()
        })
        .collect()
}

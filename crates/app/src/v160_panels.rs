//! v16.0 #81〜#84 Cinema VFX Studio Pro スタジオパネル
//!
//! - **#81** `ui_inpaint_roto_matte2_tab`: ローカル AI インペインティング（動画オブジェクト除去）＆ ロトマット 2.0
//! - **#82** `ui_deep_compositing_tab`: マルチレイヤー Deep Compositing（深度サンプル厳密分割＆`.vedeep` 検証）
//! - **#83** `ui_slam_6dof_ar_tab`: 6DoF SLAM カメラトラッキング ＆ AR 深度オクルージョン合成
//! - **#84** `ui_camera_raw_debayer_tab`: Camera RAW / CinemaDNG / ARRIRAW デベイヤ ＆ ログ現像（全 21 WGSL）

use egui::{Color32, RichText, Ui};
use std::path::PathBuf;
use ve_core::{
    AiInpaintRoto2Config, BayerPattern, CameraRawDevelopConfig, CameraRawProfile, CommandSource,
    DeepCompositingConfig, DeepImage, DeepMergeMode, DeepSample, EditCommand, InpaintMethod,
    InpaintRegion2D, SlamSolveReport, build_slam_camera_bake_command, decode_deep_image_bytes,
    encode_cinema_dng_raw, encode_deep_image_bytes, generate_synthetic_bayer_raw,
    merge_deep_images, parse_cinema_dng_raw, solve_slam_6dof_trajectory,
};
use ve_mcp::SharedEditorSession;
use ve_render::{develop_raw_bayer_frame_to_linear, validate_all_builtin_wgsl_shaders};

fn exec_gui(session: &SharedEditorSession, cmd: EditCommand, coalesce_key: Option<&str>) -> bool {
    let Ok(mut guard) = session.lock() else {
        return false;
    };
    let s = &mut *guard;
    s.bus
        .execute(&mut s.project, cmd, CommandSource::Gui, coalesce_key)
        .is_ok()
}

/// v16.0 #81〜#84 Cinema VFX Studio Pro パネル状態
pub struct V160PanelsState {
    // --- #81 Inpaint & Roto Matte 2.0 ---
    new_region_name: String,
    inpaint_status: String,

    // --- #82 Deep Compositing ---
    vedeep_path: String,
    deep_status: String,

    // --- #83 6DoF SLAM & AR Occlusion ---
    slam_solve_frames: usize,
    last_slam_report: Option<SlamSolveReport>,
    slam_status: String,

    // --- #84 Camera RAW / CinemaDNG ---
    dng_export_path: String,
    raw_status: String,
}

impl Default for V160PanelsState {
    fn default() -> Self {
        Self {
            new_region_name: "Remove Wire / Object".into(),
            inpaint_status:
                "時空間 PatchMatch オブジェクト除去と髪の毛・半透明エッジ対応ロトマット 2.0 を制御"
                    .into(),
            vedeep_path: "scene_deep.vedeep".into(),
            deep_status: "体積重なり厳密分割によるホールドアウト不要 Deep Compositing".into(),
            slam_solve_frames: 30,
            last_slam_report: None,
            slam_status: "6DoF カメラ軌跡復元・地面平面フィッティング・AR オクルージョン合成"
                .into(),
            dng_export_path: "shot_01.dng".into(),
            raw_status: "5×5 Malvar-He-Cutler デベイヤ（第 14 WGSL）＆ ACEScg 非破壊 RAW 現像"
                .into(),
        }
    }
}

impl V160PanelsState {
    // =========================================================================
    // #81: ローカル AI インペインティング（動画オブジェクト除去）＆ ロトマット 2.0
    // =========================================================================
    pub fn ui_inpaint_roto_matte2_tab(
        &mut self,
        ui: &mut Ui,
        session: &SharedEditorSession,
    ) -> bool {
        let mut dirty = false;
        ui.heading("🪄 ローカル AI インペインティング ＆ ロトマット 2.0 (#81)");
        ui.weak(
            "完全オフラインの周囲パッチ補完で不要オブジェクトを除去し、トリマップ＋エッジ誘導ロトマット 2.0 で髪の毛・半透明境界を精細抽出します。",
        );
        ui.separator();

        let mut cfg: AiInpaintRoto2Config = session
            .lock()
            .ok()
            .and_then(|g| {
                g.project
                    .active_scene()
                    .map(|s| s.vfx_inpaint_roto2.clone())
            })
            .unwrap_or_default();
        let before = cfg.clone();

        ui.horizontal_wrapped(|ui| {
            ui.checkbox(&mut cfg.enabled, "AI オブジェクト除去を有効化");
            ui.checkbox(&mut cfg.roto_matte2.enabled, "ロトマット 2.0 を有効化");
        });
        ui.horizontal_wrapped(|ui| {
            ui.label("補完アルゴリズム:");
            for &m in InpaintMethod::ALL {
                if ui
                    .selectable_label(cfg.method == m, m.display_name())
                    .clicked()
                {
                    cfg.method = m;
                }
            }
        });
        ui.horizontal(|ui| {
            ui.label("探索半径 (px):");
            ui.add(egui::Slider::new(&mut cfg.search_radius_px, 4..=48));
            ui.label("時間軸ブレンド:");
            ui.add(egui::Slider::new(&mut cfg.temporal_blend, 0.0..=1.0));
        });

        ui.separator();
        ui.label(RichText::new("除去領域リスト:").strong());
        ui.horizontal(|ui| {
            ui.text_edit_singleline(&mut self.new_region_name);
            if ui.button("➕ 除去マスク追加").clicked() {
                let id = cfg.regions.len() as u32 + 1;
                cfg.regions.push(InpaintRegion2D {
                    id,
                    name: self.new_region_name.clone(),
                    ..Default::default()
                });
                cfg.enabled = true;
                self.inpaint_status = format!("除去領域 #{id} を追加しました");
            }
        });
        let mut remove_idx: Option<usize> = None;
        for (i, r) in cfg.regions.iter_mut().enumerate() {
            ui.horizontal_wrapped(|ui| {
                ui.checkbox(&mut r.enabled, format!("#{} {}", r.id, r.name));
                ui.add(egui::Slider::new(&mut r.center_x_norm, 0.05..=0.95).text("X"));
                ui.add(egui::Slider::new(&mut r.center_y_norm, 0.05..=0.95).text("Y"));
                ui.add(egui::Slider::new(&mut r.radius_x_norm, 0.01..=0.35).text("Rx"));
                ui.add(egui::Slider::new(&mut r.radius_y_norm, 0.01..=0.35).text("Ry"));
                if ui.small_button("🗑").clicked() {
                    remove_idx = Some(i);
                }
            });
        }
        if let Some(i) = remove_idx {
            cfg.regions.remove(i);
        }

        ui.separator();
        ui.label(RichText::new("ロトマット 2.0（トリマップ ＆ 髪の毛境界最適化）:").strong());
        ui.horizontal(|ui| {
            ui.label("エッジ最適化:");
            ui.add(egui::Slider::new(
                &mut cfg.roto_matte2.edge_refinement_strength,
                0.0..=1.0,
            ));
            ui.label("髪の毛ディテール:");
            ui.add(egui::Slider::new(
                &mut cfg.roto_matte2.hair_detail_boost,
                0.0..=1.0,
            ));
            ui.label("スピル抑制:");
            ui.add(egui::Slider::new(
                &mut cfg.roto_matte2.despill_strength,
                0.0..=1.0,
            ));
            ui.checkbox(&mut cfg.roto_matte2.invert_matte, "反転");
        });

        if cfg != before
            && exec_gui(
                session,
                EditCommand::SetInpaintRoto2 {
                    vfx_inpaint_roto2: cfg,
                },
                Some("v160_inpaint_roto2"),
            )
        {
            dirty = true;
        }
        ui.weak(&self.inpaint_status);
        dirty
    }

    // =========================================================================
    // #82: マルチレイヤー Deep Compositing（深度サンプル合成）
    // =========================================================================
    pub fn ui_deep_compositing_tab(&mut self, ui: &mut Ui, session: &SharedEditorSession) -> bool {
        let mut dirty = false;
        ui.heading("🧊 マルチレイヤー Deep Compositing（深度サンプル合成）(#82)");
        ui.weak(
            "ピクセルごとに複数深度区間 (z_front, z_back, rgba) を保持し、体積霧と前景オブジェクトをホールドアウト無しで厳密マージします。",
        );
        ui.separator();

        let mut cfg: DeepCompositingConfig = session
            .lock()
            .ok()
            .and_then(|g| g.project.active_scene().map(|s| s.deep_compositing.clone()))
            .unwrap_or_default();
        let before = cfg.clone();

        ui.horizontal_wrapped(|ui| {
            ui.checkbox(&mut cfg.enabled, "Deep Compositing 有効");
            ui.checkbox(
                &mut cfg.fog_layer_enabled,
                "Deep ボリューメトリック霧層を挿入",
            );
            ui.checkbox(&mut cfg.depth_slice_viz, "深度サンプル数ヒートマップ可視化");
        });
        ui.horizontal_wrapped(|ui| {
            ui.label("マージ方式:");
            for &m in DeepMergeMode::ALL {
                if ui
                    .selectable_label(cfg.merge_mode == m, m.display_name())
                    .clicked()
                {
                    cfg.merge_mode = m;
                }
            }
        });
        ui.horizontal(|ui| {
            ui.label("最大サンプル/px:");
            ui.add(egui::Slider::new(&mut cfg.max_samples_per_pixel, 2..=16));
            ui.label("霧密度:");
            ui.add(egui::Slider::new(&mut cfg.fog_density, 0.0..=0.95));
        });
        ui.horizontal(|ui| {
            ui.label("霧 Z Near:");
            ui.add(egui::Slider::new(&mut cfg.fog_z_near, 0.2..=8.0));
            ui.label("霧 Z Far:");
            ui.add(egui::Slider::new(&mut cfg.fog_z_far, 1.0..=15.0));
        });

        if cfg != before
            && exec_gui(
                session,
                EditCommand::SetDeepCompositing {
                    deep_compositing: cfg.clone(),
                },
                Some("v160_deep_comp"),
            )
        {
            dirty = true;
        }

        ui.separator();
        ui.horizontal(|ui| {
            ui.label(".vedeep 書き出し先:");
            ui.text_edit_singleline(&mut self.vedeep_path);
            if ui.button("💾 Deep マージ検証 ＆ .vedeep 往復").clicked() {
                let mut a = DeepImage::new(16, 9);
                let mut b = DeepImage::new(16, 9);
                for i in 0..(16 * 9) {
                    a.pixels[i].push(DeepSample {
                        z_front: cfg.fog_z_near,
                        z_back: cfg.fog_z_far,
                        r: cfg.fog_color[0] * 0.4,
                        g: cfg.fog_color[1] * 0.4,
                        b: cfg.fog_color[2] * 0.4,
                        a: cfg.fog_density,
                    });
                    b.pixels[i].push(DeepSample {
                        z_front: (cfg.fog_z_near + cfg.fog_z_far) * 0.5,
                        z_back: (cfg.fog_z_near + cfg.fog_z_far) * 0.5 + 0.1,
                        r: 0.9,
                        g: 0.3,
                        b: 0.2,
                        a: 0.85,
                    });
                }
                let merged = merge_deep_images(&a, &b, cfg.merge_mode, cfg.max_samples_per_pixel);
                let bytes = encode_deep_image_bytes(&merged);
                let dec_n = decode_deep_image_bytes(&bytes)
                    .map(|d| d.total_samples())
                    .unwrap_or(0);
                let _ = std::fs::write(PathBuf::from(&self.vedeep_path), &bytes);
                self.deep_status = format!(
                    "Deep マージ完了: {} サンプル (往復復号 {} サンプル / {} bytes)",
                    merged.total_samples(),
                    dec_n,
                    bytes.len()
                );
            }
        });
        ui.weak(&self.deep_status);
        dirty
    }

    // =========================================================================
    // #83: 6DoF SLAM カメラトラッキング ＆ AR オクルージョン合成
    // =========================================================================
    pub fn ui_slam_6dof_ar_tab(&mut self, ui: &mut Ui, session: &SharedEditorSession) -> bool {
        let mut dirty = false;
        ui.heading("📍 6DoF SLAM カメラトラッキング ＆ AR オクルージョン合成 (#83)");
        ui.weak(
            "特徴点対応から 6DoF カメラ軌跡・疎 3D 点群・地面平面を復元し、実写前景による AR 深度オクルージョンを合成します。",
        );
        ui.separator();

        let (fps, mut cfg) = match session.lock() {
            Ok(g) => (
                g.project.settings.fps,
                g.project
                    .active_scene()
                    .map(|s| s.slam_ar.clone())
                    .unwrap_or_default(),
            ),
            Err(_) => return false,
        };
        let before = cfg.clone();

        ui.horizontal_wrapped(|ui| {
            ui.checkbox(&mut cfg.enabled, "6DoF SLAM オーバーレイ有効");
            ui.checkbox(&mut cfg.ar_occlusion_enabled, "AR 前景深度オクルージョン");
            ui.checkbox(&mut cfg.draw_ground_grid, "地面平面グリッド");
            ui.checkbox(&mut cfg.draw_feature_overlay, "疎 3D 特徴点");
        });
        ui.horizontal(|ui| {
            ui.label("焦点距離 (mm):");
            ui.add(egui::Slider::new(
                &mut cfg.camera_model.focal_length_mm,
                14.0..=135.0,
            ));
            ui.label("オクルージョンバイアス:");
            ui.add(egui::Slider::new(&mut cfg.occlusion_depth_bias, -0.5..=0.8));
        });
        ui.horizontal(|ui| {
            ui.label("解決フレーム数:");
            ui.add(egui::Slider::new(&mut self.slam_solve_frames, 8..=120));
            if ui
                .button("🎯 6DoF SLAM 解決 ＆ 1-Undo 軌跡ベイク")
                .clicked()
            {
                let rep = solve_slam_6dof_trajectory(self.slam_solve_frames, fps, &mut cfg);
                if exec_gui(session, build_slam_camera_bake_command(cfg.clone()), None) {
                    dirty = true;
                    self.slam_status = format!(
                        "6DoF 解決完了: {} KF / {} 疎点群 / 平均再投影誤差 {:.2}px / 品質 {:.1}%",
                        rep.keyframe_count,
                        rep.sparse_point_count,
                        rep.mean_reproj_error_px,
                        rep.tracking_quality_score
                    );
                    self.last_slam_report = Some(rep);
                }
            }
        });

        if cfg != before
            && exec_gui(
                session,
                EditCommand::SetSlam6Dof { slam_ar: cfg },
                Some("v160_slam_6dof"),
            )
        {
            dirty = true;
        }
        if let Some(rep) = &self.last_slam_report {
            ui.label(
                RichText::new(format!(
                    "Keyframes: {} | Sparse 3D Points: {} | Reproj Error: {:.2} px | Ground Inliers: {:.0}% | Quality: {:.1}",
                    rep.keyframe_count,
                    rep.sparse_point_count,
                    rep.mean_reproj_error_px,
                    rep.ground_inlier_ratio * 100.0,
                    rep.tracking_quality_score
                ))
                .color(Color32::from_rgb(130, 235, 165)),
            );
        }
        ui.weak(&self.slam_status);
        dirty
    }

    // =========================================================================
    // #84: Camera RAW / CinemaDNG / ARRIRAW 互換デベイヤ ＆ ログパイプライン
    // =========================================================================
    pub fn ui_camera_raw_debayer_tab(
        &mut self,
        ui: &mut Ui,
        session: &SharedEditorSession,
    ) -> bool {
        let mut dirty = false;
        ui.heading("📷 Camera RAW / CinemaDNG / ARRIRAW デベイヤ ＆ ログ現像 (#84)");
        ui.weak(
            "Bayer 12/14/16-bit センサーから 5×5 Malvar-He-Cutler デベイヤ（第 14 WGSL）＋色温度・ISO 露出・ハイライト復元・ACEScg 変換を非破壊実行します。",
        );
        ui.separator();

        let mut cfg: CameraRawDevelopConfig = session
            .lock()
            .ok()
            .and_then(|g| g.project.active_scene().map(|s| s.camera_raw.clone()))
            .unwrap_or_default();
        let before = cfg.clone();

        ui.horizontal_wrapped(|ui| {
            ui.checkbox(&mut cfg.enabled, "非破壊 Camera RAW 現像を有効化");
            ui.checkbox(&mut cfg.output_acescg, "ACEScg 3×3 広色域出力");
        });
        ui.horizontal_wrapped(|ui| {
            ui.label("カメラプロファイル:");
            for &p in CameraRawProfile::ALL {
                if ui
                    .selectable_label(cfg.profile == p, p.display_name())
                    .clicked()
                {
                    cfg.profile = p;
                }
            }
        });
        ui.horizontal_wrapped(|ui| {
            ui.label("Bayer 配列:");
            for &b in BayerPattern::ALL {
                if ui
                    .selectable_label(cfg.bayer_pattern == b, b.display_name())
                    .clicked()
                {
                    cfg.bayer_pattern = b;
                }
            }
        });
        ui.horizontal(|ui| {
            ui.label("色温度 (K):");
            ui.add(egui::Slider::new(
                &mut cfg.white_balance_kelvin,
                2500.0..=10000.0,
            ));
            ui.label("ティント:");
            ui.add(egui::Slider::new(&mut cfg.tint, -1.0..=1.0));
        });
        ui.horizontal(|ui| {
            ui.label("露出 (EV):");
            ui.add(egui::Slider::new(&mut cfg.exposure_ev, -4.0..=4.0));
            ui.label("ハイライト復元:");
            ui.add(egui::Slider::new(&mut cfg.highlight_recovery, 0.0..=1.0));
            ui.label("シャドウ:");
            ui.add(egui::Slider::new(&mut cfg.shadow_lift, 0.0..=1.0));
        });
        ui.horizontal(|ui| {
            ui.label("外部 .dng パス:");
            ui.text_edit_singleline(&mut cfg.raw_file_path);
        });

        if cfg != before
            && exec_gui(
                session,
                EditCommand::SetCameraRawDevelop {
                    camera_raw: cfg.clone(),
                },
                Some("v160_camera_raw"),
            )
        {
            dirty = true;
        }

        ui.separator();
        ui.horizontal(|ui| {
            ui.label("CinemaDNG 検証出力先:");
            ui.text_edit_singleline(&mut self.dng_export_path);
            if ui
                .button("🧪 CinemaDNG 書出・デベイヤ ＆ 全 21 WGSL 検証")
                .clicked()
            {
                let raw = generate_synthetic_bayer_raw(64, 36, cfg.bayer_pattern, cfg.bit_depth);
                let bytes = encode_cinema_dng_raw(&raw);
                let _ = std::fs::write(PathBuf::from(&self.dng_export_path), &bytes);
                let parsed_ok = parse_cinema_dng_raw(&bytes)
                    .map(|r| {
                        let img = develop_raw_bayer_frame_to_linear(&r, &cfg);
                        (r.width, r.height, img.pixels.len())
                    })
                    .ok();
                let wgsl = validate_all_builtin_wgsl_shaders();
                let valid_n = wgsl.iter().filter(|w| w.valid).count();
                self.raw_status = match parsed_ok {
                    Some((w, h, px)) => format!(
                        "CinemaDNG {}×{} ({}B) デベイヤ {} px 完了 | WGSL {}/{} 有効",
                        w,
                        h,
                        bytes.len(),
                        px,
                        valid_n,
                        wgsl.len()
                    ),
                    None => "CinemaDNG 解析に失敗しました".into(),
                };
            }
        });
        ui.weak(&self.raw_status);
        dirty
    }
}

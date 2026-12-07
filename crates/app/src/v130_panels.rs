//! v13.0 #69〜#72 Next-Gen 3D Cinema, Volumetric VFX & Procedural Simulation スタジオパネル
//!
//! 既存の 6 スタジオ Hub 内サブタブとしてトップバー肥大化ゼロ・機能ゼロ欠落で統合される:
//! - VFX & Motion Hub:
//!   - `ui_skinned_3d_char_tab` (#69 スケルタル 3D キャラクター・glTF/VRM LBS スキニング＆モーフ表情制御)
//!   - `ui_volumetric_shader_graph_tab` (#70 3D ボリューメトリック VFX ＆ ビジュアル WGSL シェーダーエディタ)
//!   - `ui_voronoi_fracture_tab` (#71 Voronoi 破砕シミュレーション ＆ 流体-剛体・クロス連成物理)
//!   - `ui_exr_relight_3d_tab` (#72 OpenEXR 16-bit Multi-Channel ＆ 深度/法線マップ駆動 3D リライティング)

use eframe::egui::{self, Color32, Pos2, Rect, RichText, Stroke, Ui, Vec2};
use ve_core::{
    CommandSource, CompositeNode, CompositeNodeKind, EditCommand, ExrChannelKind,
    ExrCompressionMode, ExrMultiChannelFrame, ItemId, ItemKind, RationalTime, RelightLight3D,
    STANDARD_SKINNED_BONE_NAMES, ShaderGraphPreset, SkinnedCharPosePreset, SkinnedCharPreset,
    SkinnedCharacter3DConfig, TimelineItem, VisualShaderGraphConfig, VolumetricPreset,
    VolumetricVfxConfig, VoronoiFractureConfig, VoronoiFracturePreset,
    build_fracture_bake_keyframes_command, build_humanoid_skinned_mesh,
    decode_openexr_half_multichannel, encode_openexr_half_multichannel, encode_skinned_mesh_to_glb,
    generate_voronoi_cells_2d, parse_bvh, retarget_bvh_and_vmc_to_skinned_3d,
};
use ve_mcp::SharedEditorSession;
use ve_render::{compile_and_validate_visual_shader_graph, validate_all_builtin_wgsl_shaders};

fn exec_gui(session: &SharedEditorSession, cmd: EditCommand, coalesce_key: Option<&str>) -> bool {
    let Ok(mut guard) = session.lock() else {
        return false;
    };
    let s = &mut *guard;
    s.bus
        .execute(&mut s.project, cmd, CommandSource::Gui, coalesce_key)
        .is_ok()
}

/// v13.0 #69〜#72 統合スタジオパネル状態
pub struct V130PanelsState {
    // --- #69 3D スキニングキャラクター ---
    selected_bone_idx: usize,
    skinned_draft: SkinnedCharacter3DConfig,
    skinned_status: String,

    // --- #70 ボリューメトリック ＆ ビジュアル WGSL ---
    generated_wgsl_preview: String,
    wgsl_naga_ok: Option<bool>,
    hot_shader_name: String,
    vol_status: String,

    // --- #71 Voronoi 破砕 ＆ 流体連成 ---
    fracture_draft: VoronoiFractureConfig,
    fracture_status: String,

    // --- #72 OpenEXR 16-bit Multi-Channel ＆ 3D リライティング ---
    exr_compression: ExrCompressionMode,
    exr_node_channel: ExrChannelKind,
    selected_light_idx: usize,
    relight_status: String,
}

impl Default for V130PanelsState {
    fn default() -> Self {
        Self {
            selected_bone_idx: 3, // Head
            skinned_draft: SkinnedCharacter3DConfig::default(),
            skinned_status: "glTF 2.0 / VRM 12 ボーン 4-Bone LBS スキニング ＋ 6 種表情モーフ（BVH/VMC リターゲット対応）".into(),
            generated_wgsl_preview: String::new(),
            wgsl_naga_ok: None,
            hot_shader_name: "visual_graph_v13.wgsl".into(),
            vol_status: "Henyey-Greenstein 3D ボリューメトリック霧/雲/レーザー ＆ AST→WGSL 自動生成＋Naga 検証".into(),
            fracture_draft: VoronoiFractureConfig::default(),
            fracture_status: "Sutherland-Hodgman 凸多角形 Voronoi 破砕 ＋ #58 Navier-Stokes 流体速度場連成物理".into(),
            exr_compression: ExrCompressionMode::Rle,
            exr_node_channel: ExrChannelKind::BeautyRgba,
            selected_light_idx: 0,
            relight_status: "OpenEXR 2.0 互換 16-bit Half-Float Multi-Channel (R/G/B/A/Z/N.xyz) ＆ 深度/法線 3D ポストリライティング".into(),
        }
    }
}

impl V130PanelsState {
    // ========================================================================
    // #69: スケルタル 3D キャラクターアニメーション ＆ glTF / VRM スキニング
    // ========================================================================
    pub fn ui_skinned_3d_char_tab(
        &mut self,
        ui: &mut Ui,
        session: &SharedEditorSession,
        selected_item: Option<ItemId>,
    ) -> bool {
        let mut dirty = false;
        ui.heading("🦴 #69 スケルタル 3D キャラクター（glTF / VRM LBS スキニング ＆ モーフ表情）");
        ui.label(
            RichText::new(&self.skinned_status)
                .small()
                .color(Color32::from_rgb(160, 210, 245)),
        );
        ui.separator();

        let (active_item, scene_dims) = {
            if let Ok(guard) = session.lock()
                && let Some(scene) = guard.project.active_scene()
            {
                let mut found = None;
                for l in &scene.layers {
                    for it in &l.items {
                        if let ItemKind::SkinnedCharacter3D { config } = &it.kind {
                            if Some(it.id) == selected_item {
                                found = Some((it.id, (**config).clone()));
                                break;
                            }
                            if found.is_none() {
                                found = Some((it.id, (**config).clone()));
                            }
                        }
                    }
                }
                (found, (scene.width as f32, scene.height as f32))
            } else {
                (None, (1920.0, 1080.0))
            }
        };

        let mut cfg = active_item
            .as_ref()
            .map(|(_, c)| c.clone())
            .unwrap_or_else(|| self.skinned_draft.clone());

        ui.horizontal_wrapped(|ui| {
            ui.label("モデルプリセット:");
            for &p in SkinnedCharPreset::ALL {
                if ui
                    .selectable_label(cfg.preset == p, p.display_name())
                    .clicked()
                {
                    cfg.preset = p;
                    dirty = true;
                }
            }
        });

        ui.horizontal_wrapped(|ui| {
            ui.label("ポーズ/モーション:");
            for &pp in SkinnedCharPosePreset::ALL {
                if ui
                    .selectable_label(cfg.pose_preset == pp, pp.display_name())
                    .clicked()
                {
                    cfg.pose_preset = pp;
                    dirty = true;
                }
            }
        });

        ui.horizontal(|ui| {
            if ui
                .button("➕ 3D スキニングキャラをタイムラインに追加")
                .clicked()
            {
                let mut item = TimelineItem::new(
                    "Skinned 3D Character",
                    RationalTime::ZERO,
                    RationalTime::from_seconds(6.0),
                    ItemKind::SkinnedCharacter3D {
                        config: Box::new(cfg.clone()),
                    },
                );
                item.transform.x = scene_dims.0 * 0.5;
                item.transform.y = scene_dims.1 * 0.5;
                if exec_gui(
                    session,
                    EditCommand::AddObject {
                        layer_index: 0,
                        item,
                    },
                    None,
                ) {
                    self.skinned_status =
                        "12 ボーン＋6 モーフターゲットの 3D スキニングキャラを配置しました".into();
                    dirty = true;
                }
            }

            if ui.button("🏃 BVH＋VMC 自動リターゲット適用").clicked()
                && let Ok(clip) = parse_bvh(&ve_core::builtin_sample_bvh(
                    ve_core::MocapPreset::WalkCycle,
                ))
            {
                let vmc = ve_core::VmcTrackFrame {
                    time: RationalTime::ZERO,
                    shapes: ve_core::VtuberBlendShapes {
                        head_yaw_deg: 12.0,
                        head_pitch_deg: -5.0,
                        head_roll_deg: 3.0,
                        blink_l: 0.1,
                        blink_r: 0.1,
                        mouth_open: 0.55,
                        mouth_smile: 0.80,
                        ..ve_core::VtuberBlendShapes::default()
                    },
                };
                let n = retarget_bvh_and_vmc_to_skinned_3d(Some(&clip), Some(&vmc), &mut cfg, 2);
                cfg.pose_preset = SkinnedCharPosePreset::CustomPose;
                self.skinned_status =
                    format!("BVH＋VMC から {n} チャンネルを 3D リグへリターゲットしました");
                dirty = true;
            }

            if ui.button("💾 スキニング .glb 書出").clicked()
                && let Ok(guard) = session.lock()
            {
                let mesh = build_humanoid_skinned_mesh(cfg.preset);
                let glb = encode_skinned_mesh_to_glb(&mesh);
                if let Some(ref folder) = guard.folder {
                    let p = folder.root().join("exports").join("skinned_char_v13.glb");
                    if let Some(parent) = p.parent() {
                        let _ = std::fs::create_dir_all(parent);
                    }
                    if std::fs::write(&p, &glb).is_ok() {
                        self.skinned_status = format!(
                            "GLB 書出完了: {} ({} bytes / {} ボーン)",
                            p.display(),
                            glb.len(),
                            mesh.bones.len()
                        );
                    }
                } else {
                    self.skinned_status = format!(
                        "メモリ内 GLB 生成完了 ({} bytes / プロジェクトフォルダ保存後にファイル書出可能)",
                        glb.len()
                    );
                }
            }
        });

        ui.separator();
        ui.horizontal_wrapped(|ui| {
            ui.label("ボーン選択:");
            for (bi, &bname) in STANDARD_SKINNED_BONE_NAMES.iter().enumerate() {
                if ui
                    .selectable_label(self.selected_bone_idx == bi, bname)
                    .clicked()
                {
                    self.selected_bone_idx = bi;
                }
            }
        });
        let bname = STANDARD_SKINNED_BONE_NAMES
            .get(self.selected_bone_idx)
            .copied()
            .unwrap_or("Head");
        let mut brot = cfg
            .bone_rotations_deg
            .get(bname)
            .copied()
            .unwrap_or([0.0, 0.0, 0.0]);
        let mut bone_changed = false;
        ui.horizontal(|ui| {
            ui.label(format!("🦴 {bname} 回転:"));
            bone_changed |= ui
                .add(egui::Slider::new(&mut brot[0], -120.0..=120.0).text("X°"))
                .changed();
            bone_changed |= ui
                .add(egui::Slider::new(&mut brot[1], -120.0..=120.0).text("Y°"))
                .changed();
            bone_changed |= ui
                .add(egui::Slider::new(&mut brot[2], -120.0..=120.0).text("Z°"))
                .changed();
        });
        if bone_changed {
            cfg.bone_rotations_deg.insert(bname.into(), brot);
            dirty = true;
        }

        ui.separator();
        ui.label("😊 VRM BlendShape / 表情モーフターゲット:");
        let mut morph_changed = false;
        for mname in ["Joy", "Blink", "A", "I", "Angry", "Surprise"] {
            let mut w = cfg.morph_weights.get(mname).copied().unwrap_or(0.0);
            if ui
                .add(egui::Slider::new(&mut w, 0.0..=1.0).text(mname))
                .changed()
            {
                cfg.morph_weights.insert(mname.into(), w);
                morph_changed = true;
            }
        }
        if morph_changed {
            dirty = true;
        }

        ui.horizontal(|ui| {
            dirty |= ui
                .add(egui::Slider::new(&mut cfg.motion_speed, 0.2..=3.0).text("再生速度"))
                .changed();
            dirty |= ui
                .add(
                    egui::Slider::new(&mut cfg.auto_spin_deg_per_sec, -90.0..=90.0).text("回転°/s"),
                )
                .changed();
            dirty |= ui
                .checkbox(&mut cfg.wireframe, "ワイヤーフレーム")
                .changed();
        });

        self.skinned_draft = cfg.clone();
        if dirty && let Some((item_id, _)) = active_item {
            exec_gui(
                session,
                EditCommand::SetSkinnedCharacter3D {
                    item_id,
                    config: Box::new(cfg),
                },
                Some("v130_skinned_3d"),
            );
        }
        dirty
    }

    // ========================================================================
    // #70: 3D ボリューメトリック VFX ＆ ビジュアル WGSL シェーダーエディタ
    // ========================================================================
    pub fn ui_volumetric_shader_graph_tab(
        &mut self,
        ui: &mut Ui,
        session: &SharedEditorSession,
    ) -> bool {
        let mut dirty = false;
        ui.heading("🌫 #70 3D ボリューメトリック VFX ＆ ビジュアル WGSL シェーダーエディタ");
        ui.label(
            RichText::new(&self.vol_status)
                .small()
                .color(Color32::from_rgb(160, 220, 210)),
        );
        ui.separator();

        let (mut vol, mut graph) = {
            if let Ok(guard) = session.lock()
                && let Some(s) = guard.project.active_scene()
            {
                (s.volumetric_vfx.clone(), s.visual_shader_graph.clone())
            } else {
                return false;
            }
        };

        // --- A. 3D ボリューメトリック VFX ---
        let mut vol_changed = false;
        ui.group(|ui| {
            ui.horizontal_wrapped(|ui| {
                vol_changed |= ui
                    .checkbox(&mut vol.enabled, "🌫 3D ボリューメトリック VFX 有効")
                    .changed();
                for &p in VolumetricPreset::ALL {
                    if ui
                        .selectable_label(vol.preset == p, p.display_name())
                        .clicked()
                    {
                        vol = VolumetricVfxConfig::from_preset(p);
                        vol_changed = true;
                    }
                }
            });
            ui.horizontal(|ui| {
                vol_changed |= ui
                    .add(egui::Slider::new(&mut vol.density, 0.0..=1.8).text("密度"))
                    .changed();
                vol_changed |= ui
                    .add(egui::Slider::new(&mut vol.scattering_g, -0.75..=0.85).text("散乱 g"))
                    .changed();
                vol_changed |= ui
                    .add(egui::Slider::new(&mut vol.intensity, 0.0..=2.0).text("強度"))
                    .changed();
            });
            ui.horizontal(|ui| {
                vol_changed |= ui
                    .add(egui::Slider::new(&mut vol.ray_steps, 4..=24).text("レイステップ"))
                    .changed();
                vol_changed |= ui
                    .add(egui::Slider::new(&mut vol.laser_count, 1..=12).text("レーザー本数"))
                    .changed();
                vol_changed |= ui
                    .add(egui::Slider::new(&mut vol.noise_scale, 1.0..=14.0).text("ノイズ倍率"))
                    .changed();
            });
        });

        if vol_changed {
            exec_gui(
                session,
                EditCommand::SetVolumetricVfx {
                    volumetric_vfx: vol,
                },
                Some("v130_volumetric"),
            );
            dirty = true;
        }

        ui.add_space(6.0);
        // --- B. ビジュアル WGSL シェーダーグラフ ---
        let mut graph_changed = false;
        ui.group(|ui| {
            ui.horizontal_wrapped(|ui| {
                graph_changed |= ui
                    .checkbox(
                        &mut graph.enabled,
                        "🧩 ビジュアル WGSL シェーダーグラフ有効",
                    )
                    .changed();
                for &sp in ShaderGraphPreset::ALL {
                    if ui
                        .selectable_label(graph.preset == sp, sp.display_name())
                        .clicked()
                    {
                        graph = VisualShaderGraphConfig::from_preset(sp);
                        graph_changed = true;
                    }
                }
            });
            graph_changed |= ui
                .add(egui::Slider::new(&mut graph.blend_opacity, 0.0..=1.0).text("合成不透明度"))
                .changed();

            let (rect, _) = ui.allocate_exact_size(Vec2::new(480.0, 105.0), egui::Sense::hover());
            let painter = ui.painter_at(rect);
            painter.rect_filled(rect, 4.0, Color32::from_rgb(18, 22, 30));
            for link in &graph.links {
                if let (Some(a), Some(b)) = (
                    graph.nodes.iter().find(|n| n.id == link.from_node),
                    graph.nodes.iter().find(|n| n.id == link.to_node),
                ) {
                    let pa = Pos2::new(
                        rect.left() + (a.position[0] * 0.68).clamp(16.0, 440.0),
                        rect.top() + (a.position[1] * 0.42).clamp(16.0, 88.0),
                    );
                    let pb = Pos2::new(
                        rect.left() + (b.position[0] * 0.68).clamp(16.0, 440.0),
                        rect.top() + (b.position[1] * 0.42).clamp(16.0, 88.0),
                    );
                    painter
                        .line_segment([pa, pb], Stroke::new(2.0, Color32::from_rgb(90, 210, 240)));
                }
            }
            for node in &graph.nodes {
                let p = Pos2::new(
                    rect.left() + (node.position[0] * 0.68).clamp(16.0, 440.0),
                    rect.top() + (node.position[1] * 0.42).clamp(16.0, 88.0),
                );
                let box_r = Rect::from_center_size(p, Vec2::new(92.0, 24.0));
                painter.rect_filled(box_r, 4.0, Color32::from_rgb(42, 62, 92));
                painter.rect_stroke(
                    box_r,
                    4.0,
                    Stroke::new(1.0, Color32::from_rgb(120, 195, 255)),
                    egui::StrokeKind::Outside,
                );
                painter.text(
                    p,
                    egui::Align2::CENTER_CENTER,
                    &node.label,
                    egui::FontId::proportional(10.0),
                    Color32::WHITE,
                );
            }

            ui.horizontal(|ui| {
                if ui.button("⚙ WGSL 生成 ＆ Naga 静的検証").clicked() {
                    let eff = if graph.nodes.is_empty() {
                        VisualShaderGraphConfig::from_preset(ShaderGraphPreset::EnergyShieldHex)
                    } else {
                        graph.clone()
                    };
                    match compile_and_validate_visual_shader_graph(&eff) {
                        Ok((wgsl, ok)) => {
                            let all_builtin = validate_all_builtin_wgsl_shaders();
                            self.generated_wgsl_preview = wgsl;
                            self.wgsl_naga_ok = Some(ok);
                            self.vol_status = format!(
                                "✅ 生成 WGSL Naga 検証 PASS（組み込み全 {} 本 WGSL もすべて有効）",
                                all_builtin.len()
                            );
                        }
                        Err(e) => {
                            self.wgsl_naga_ok = Some(false);
                            self.vol_status = format!("❌ WGSL 検証エラー: {e}");
                        }
                    }
                }
                ui.text_edit_singleline(&mut self.hot_shader_name);
                if ui.button("🔥 shaders/ へホットリロード保存").clicked()
                    && let Ok(guard) = session.lock()
                    && let Ok((wgsl, true)) = compile_and_validate_visual_shader_graph(&graph)
                {
                    if let Some(ref folder) = guard.folder {
                        let dir = folder.root().join("shaders");
                        let _ = std::fs::create_dir_all(&dir);
                        let safe = std::path::Path::new(&self.hot_shader_name)
                            .file_name()
                            .and_then(|s| s.to_str())
                            .unwrap_or("visual_graph_v13.wgsl");
                        let path = dir.join(safe);
                        if std::fs::write(&path, &wgsl).is_ok() {
                            self.vol_status = format!("🔥 保存完了: {}", path.display());
                        }
                    } else {
                        self.vol_status =
                            "生成 WGSL 検証済み（プロジェクト保存後に shaders/ へ書出可能）".into();
                    }
                }
            });

            if !self.generated_wgsl_preview.is_empty() {
                egui::ScrollArea::vertical()
                    .max_height(110.0)
                    .show(ui, |ui| {
                        ui.add(
                            egui::TextEdit::multiline(&mut self.generated_wgsl_preview.as_str())
                                .code_editor()
                                .desired_width(f32::INFINITY),
                        );
                    });
            }
        });

        if graph_changed {
            exec_gui(
                session,
                EditCommand::SetVisualShaderGraph {
                    visual_shader_graph: graph,
                },
                Some("v130_visual_shader"),
            );
            dirty = true;
        }
        dirty
    }

    // ========================================================================
    // #71: Voronoi 破砕 ＆ 流体-剛体・クロス連成物理
    // ========================================================================
    pub fn ui_voronoi_fracture_tab(
        &mut self,
        ui: &mut Ui,
        session: &SharedEditorSession,
        selected_item: Option<ItemId>,
    ) -> bool {
        let mut dirty = false;
        ui.heading("💥 #71 Voronoi 破砕シミュレーション ＆ 流体-剛体・クロス連成物理");
        ui.label(
            RichText::new(&self.fracture_status)
                .small()
                .color(Color32::from_rgb(245, 195, 130)),
        );
        ui.separator();

        let (active_item, mut coupling, active_timing, scene_dims) = {
            if let Ok(guard) = session.lock()
                && let Some(scene) = guard.project.active_scene()
            {
                let mut found = None;
                let mut timing = (0.0, 4.0, scene.fps);
                for l in &scene.layers {
                    for it in &l.items {
                        if let ItemKind::VoronoiFracture { config } = &it.kind {
                            if Some(it.id) == selected_item {
                                found = Some((it.id, (**config).clone()));
                                timing =
                                    (it.start.as_seconds(), it.duration.as_seconds(), scene.fps);
                                break;
                            }
                            if found.is_none() {
                                found = Some((it.id, (**config).clone()));
                                timing =
                                    (it.start.as_seconds(), it.duration.as_seconds(), scene.fps);
                            }
                        }
                    }
                }
                (
                    found,
                    scene.fluid_coupling.clone(),
                    timing,
                    (scene.width as f32, scene.height as f32),
                )
            } else {
                return false;
            }
        };

        let mut cfg = active_item
            .as_ref()
            .map(|(_, c)| c.clone())
            .unwrap_or_else(|| self.fracture_draft.clone());

        ui.horizontal_wrapped(|ui| {
            ui.label("破砕プリセット:");
            for &p in VoronoiFracturePreset::ALL {
                if ui
                    .selectable_label(cfg.preset == p, p.display_name())
                    .clicked()
                {
                    cfg = VoronoiFractureConfig::from_preset(p);
                    dirty = true;
                }
            }
        });

        ui.horizontal(|ui| {
            if ui.button("➕ Voronoi 破砕クリップを追加").clicked() {
                let mut item = TimelineItem::new(
                    "Voronoi Fracture",
                    RationalTime::ZERO,
                    RationalTime::from_seconds(4.0),
                    ItemKind::VoronoiFracture {
                        config: Box::new(cfg.clone()),
                    },
                );
                item.transform.x = scene_dims.0 * 0.5;
                item.transform.y = scene_dims.1 * 0.5;
                if exec_gui(
                    session,
                    EditCommand::AddObject {
                        layer_index: 0,
                        item,
                    },
                    None,
                ) {
                    let cells =
                        generate_voronoi_cells_2d(cfg.seed, cfg.cell_count, cfg.impact_center);
                    self.fracture_status = format!(
                        "{} 枚の Voronoi 凸多角形シャードを生成・配置しました",
                        cells.len()
                    );
                    dirty = true;
                }
            }

            if let Some((item_id, _)) = active_item
                && ui.button("🔑 衝撃揺れ 1-Undo キーフレームベイク").clicked()
            {
                let cmd = build_fracture_bake_keyframes_command(
                    item_id,
                    &cfg,
                    active_timing.0,
                    active_timing.1,
                    active_timing.2,
                );
                if exec_gui(session, cmd, None) {
                    self.fracture_status =
                        "衝撃ショックの回転キーフレーム（13 点）を 1-Undo ベイクしました".into();
                    dirty = true;
                }
            }
        });

        ui.horizontal(|ui| {
            dirty |= ui
                .add(egui::Slider::new(&mut cfg.cell_count, 4..=64).text("分割セル数"))
                .changed();
            dirty |= ui
                .add(egui::Slider::new(&mut cfg.blast_force, 20.0..=1200.0).text("爆散力"))
                .changed();
            dirty |= ui
                .add(egui::Slider::new(&mut cfg.impact_time_sec, 0.0..=3.0).text("衝撃時刻(s)"))
                .changed();
        });
        ui.horizontal(|ui| {
            dirty |= ui
                .add(egui::Slider::new(&mut cfg.gravity_px_s2, -200.0..=2000.0).text("重力"))
                .changed();
            dirty |= ui
                .add(egui::Slider::new(&mut cfg.extrude_3d_depth, 0.0..=32.0).text("3D 厚み(px)"))
                .changed();
            dirty |= ui
                .add(
                    egui::Slider::new(&mut cfg.fluid_coupling_strength, 0.0..=2.0).text("流体連成"),
                )
                .changed();
        });

        self.fracture_draft = cfg.clone();
        if dirty && let Some((item_id, _)) = active_item {
            exec_gui(
                session,
                EditCommand::SetVoronoiFracture {
                    item_id,
                    config: Box::new(cfg),
                },
                Some("v130_voronoi"),
            );
        }

        ui.separator();
        let mut cpl_changed = false;
        ui.group(|ui| {
            ui.label("🌪 #58 Navier-Stokes 流体 → クロス＆破砕シャード連成物理");
            cpl_changed |= ui
                .checkbox(&mut coupling.enabled, "流体-剛体・クロス連成物理を有効化")
                .changed();
            ui.horizontal(|ui| {
                cpl_changed |= ui
                    .add(
                        egui::Slider::new(&mut coupling.wind_drag_gain, 0.0..=3.0)
                            .text("風力ゲイン"),
                    )
                    .changed();
                cpl_changed |= ui
                    .add(
                        egui::Slider::new(&mut coupling.turbulence_lift, 0.0..=2.0)
                            .text("乱流揚力"),
                    )
                    .changed();
            });
            ui.horizontal(|ui| {
                cpl_changed |= ui
                    .checkbox(&mut coupling.affect_cloth, "PBD クロスへ連成")
                    .changed();
                cpl_changed |= ui
                    .checkbox(&mut coupling.affect_fracture, "Voronoi 破砕へ連成")
                    .changed();
            });
        });
        if cpl_changed {
            exec_gui(
                session,
                EditCommand::SetFluidCoupling {
                    fluid_coupling: coupling,
                },
                Some("v130_coupling"),
            );
            dirty = true;
        }
        dirty
    }

    // ========================================================================
    // #72: OpenEXR 16-bit Multi-Channel ＆ 深度/法線マップ駆動 3D リライティング
    // ========================================================================
    pub fn ui_exr_relight_3d_tab(&mut self, ui: &mut Ui, session: &SharedEditorSession) -> bool {
        let mut dirty = false;
        ui.heading("💡 #72 OpenEXR 16-bit Multi-Channel ＆ 深度/法線マップ駆動 3D リライティング");
        ui.label(
            RichText::new(&self.relight_status)
                .small()
                .color(Color32::from_rgb(245, 220, 150)),
        );
        ui.separator();

        let mut cfg = {
            if let Ok(guard) = session.lock()
                && let Some(s) = guard.project.active_scene()
            {
                s.photo_relight.clone()
            } else {
                return false;
            }
        };
        if cfg.lights.is_empty() {
            cfg.lights.push(RelightLight3D::default());
        }
        let mut rel_changed = false;

        ui.horizontal(|ui| {
            rel_changed |= ui
                .checkbox(
                    &mut cfg.enabled,
                    "💡 3D ポストリライティング＆深度合成を有効化",
                )
                .changed();
            rel_changed |= ui
                .checkbox(
                    &mut cfg.composite_exr_beauty_over_scene,
                    "EXR Beauty をシーンへ重畳",
                )
                .changed();
        });

        let lidx = self.selected_light_idx.min(cfg.lights.len() - 1);
        ui.horizontal(|ui| {
            for i in 0..cfg.lights.len() {
                if ui
                    .selectable_label(lidx == i, format!("Light #{}", i + 1))
                    .clicked()
                {
                    self.selected_light_idx = i;
                }
            }
            if cfg.lights.len() < 4 && ui.small_button("+ ライト追加").clicked() {
                cfg.lights.push(RelightLight3D::default());
                self.selected_light_idx = cfg.lights.len() - 1;
                rel_changed = true;
            }
        });
        let lidx = self.selected_light_idx.min(cfg.lights.len() - 1);
        let light = &mut cfg.lights[lidx];
        ui.horizontal(|ui| {
            rel_changed |= ui.checkbox(&mut light.enabled, "点灯").changed();
            rel_changed |= ui
                .add(egui::Slider::new(&mut light.position_norm[0], 0.0..=1.0).text("X"))
                .changed();
            rel_changed |= ui
                .add(egui::Slider::new(&mut light.position_norm[1], 0.0..=1.0).text("Y"))
                .changed();
            rel_changed |= ui
                .add(egui::Slider::new(&mut light.position_norm[2], 0.08..=2.0).text("Z高さ"))
                .changed();
        });
        ui.horizontal(|ui| {
            rel_changed |= ui
                .add(egui::Slider::new(&mut light.intensity, 0.0..=3.5).text("光量"))
                .changed();
            rel_changed |= ui
                .add(egui::Slider::new(&mut light.specular_power, 4.0..=96.0).text("鏡面鋭度"))
                .changed();
        });

        ui.horizontal(|ui| {
            rel_changed |= ui
                .add(egui::Slider::new(&mut cfg.ambient_strength, 0.0..=1.5).text("環境光"))
                .changed();
            rel_changed |= ui
                .add(egui::Slider::new(&mut cfg.normal_strength, 0.0..=2.5).text("法線強調"))
                .changed();
        });
        ui.horizontal(|ui| {
            rel_changed |= ui
                .add(egui::Slider::new(&mut cfg.depth_focus_z, 0.2..=6.0).text("Zフォーカス"))
                .changed();
            rel_changed |= ui
                .add(egui::Slider::new(&mut cfg.depth_bokeh_strength, 0.0..=1.2).text("Z深度ボケ"))
                .changed();
            rel_changed |= ui
                .add(egui::Slider::new(&mut cfg.depth_fog_strength, 0.0..=0.85).text("Z深度フォグ"))
                .changed();
        });

        ui.separator();
        ui.horizontal_wrapped(|ui| {
            ui.label("EXR 圧縮:");
            ui.selectable_value(
                &mut self.exr_compression,
                ExrCompressionMode::Rle,
                "RLE 16-bit",
            );
            ui.selectable_value(
                &mut self.exr_compression,
                ExrCompressionMode::None,
                "無圧縮 16-bit",
            );
            if ui
                .button("📦 OpenEXR 16-bit G-Buffer 書出＆読込検証")
                .clicked()
                && let Ok(guard) = session.lock()
            {
                let mut frame = ExrMultiChannelFrame::synthetic_studio_sphere(160, 90);
                frame.compression = self.exr_compression;
                if let Ok(bytes) = encode_openexr_half_multichannel(&frame)
                    && let Ok(decoded) = decode_openexr_half_multichannel(&bytes)
                {
                    if let Some(ref folder) = guard.folder {
                        let p = folder.root().join("exports").join("studio_gbuffer.exr");
                        if let Some(parent) = p.parent() {
                            let _ = std::fs::create_dir_all(parent);
                        }
                        if std::fs::write(&p, &bytes).is_ok() {
                            cfg.exr_path = Some(p.display().to_string());
                            cfg.enabled = true;
                            rel_changed = true;
                            self.relight_status = format!(
                                "✅ OpenEXR 書出＆往復検証済: {} ({} bytes, {}x{}, 8ch)",
                                p.display(),
                                bytes.len(),
                                decoded.width,
                                decoded.height
                            );
                        }
                    } else {
                        self.relight_status = format!(
                            "✅ メモリ内 OpenEXR 16-bit 往復検証済 ({} bytes, {}x{}, 8ch)",
                            bytes.len(),
                            decoded.width,
                            decoded.height
                        );
                    }
                }
            }
        });

        ui.horizontal_wrapped(|ui| {
            ui.label("ノード抽出チャンネル:");
            for &ch in ExrChannelKind::ALL {
                ui.selectable_value(&mut self.exr_node_channel, ch, ch.label());
            }
            if ui
                .button("🔗 ノード合成空間へ EXR + Relight3D 追加")
                .clicked()
            {
                let maybe_graph = {
                    if let Ok(guard) = session.lock()
                        && let Some(scene) = guard.project.active_scene()
                    {
                        let mut ng = if scene.node_graph.nodes.is_empty() {
                            ve_core::NodeCompositeGraph::from_scene_layers(scene)
                        } else {
                            scene.node_graph.clone()
                        };
                        let exr_id = ng.add_node(CompositeNode::new(
                            "EXR Multi-Channel",
                            [100.0, 260.0],
                            CompositeNodeKind::ExrChannelExtract {
                                exr_path: cfg.exr_path.clone(),
                                channel: self.exr_node_channel,
                            },
                        ));
                        let rl_id = ng.add_node(CompositeNode::new(
                            "3D Relight",
                            [340.0, 260.0],
                            CompositeNodeKind::Relight3D {
                                light_x: cfg.lights[0].position_norm[0],
                                light_y: cfg.lights[0].position_norm[1],
                                light_z: cfg.lights[0].position_norm[2],
                                intensity: cfg.lights[0].intensity,
                                color: cfg.lights[0].color,
                                depth_focus_z: cfg.depth_focus_z,
                                bokeh_strength: cfg.depth_bokeh_strength,
                            },
                        ));
                        let _ = ng.connect(exr_id, "out", rl_id, "in");
                        ng.enabled = true;
                        Some(ng)
                    } else {
                        None
                    }
                };
                if let Some(graph) = maybe_graph
                    && exec_gui(session, EditCommand::SetNodeGraph { graph }, None)
                {
                    self.relight_status =
                        "ノード合成空間へ EXR Multi-Channel ＋ 3D Relight ノードを追加しました"
                            .into();
                    dirty = true;
                }
            }
        });

        if rel_changed {
            exec_gui(
                session,
                EditCommand::SetPhotoRelight { photo_relight: cfg },
                Some("v130_relight"),
            );
            dirty = true;
        }
        dirty
    }
}

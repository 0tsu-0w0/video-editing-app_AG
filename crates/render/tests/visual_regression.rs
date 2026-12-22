//! v1.0 #20: ゴールデン視覚回帰テストスイート
//! 描画エンジン（Linear Premultiplied 合成・ベクターシェイプ＆トリムパス・パーティクル・
//! エクスプレッション・.cube 3D LUT・並列バッチ描画）の決定論的出力と品質不変条件を継続的に検証する。

use std::collections::HashMap;
use ve_core::{
    BlendMode, ItemKind, ParticleConfig, Project, ProjectSettings, RationalTime, RgbaColor,
    SceneColorGrade, ShapeKind, TimelineItem, VectorShapeConfig,
};
use ve_media::HwDecodeBackend;
use ve_render::{RenderGraph, render_frame_batch_parallel};

fn build_golden_test_project() -> Project {
    let mut proj = Project::new("GoldenVisualRegression", ProjectSettings::default());
    let scene = proj.active_scene_mut().unwrap();
    scene.width = 160;
    scene.height = 90;

    // Layer 0: 背景青矩形
    let mut bg = TimelineItem::new(
        "BgRect",
        RationalTime::ZERO,
        RationalTime::from_seconds(4.0),
        ItemKind::Shape {
            shape: ShapeKind::Rectangle,
            width: 160.0,
            height: 90.0,
            color: RgbaColor {
                r: 0.10,
                g: 0.20,
                b: 0.45,
                a: 1.0,
            },
        },
    );
    bg.transform.x = 0.0;
    bg.transform.y = 0.0;
    scene.layers[0].items.push(bg);

    // Layer 1: エクスプレッション駆動の発光円（Add ブレンド）
    let mut orb = TimelineItem::new(
        "ExprOrb",
        RationalTime::ZERO,
        RationalTime::from_seconds(4.0),
        ItemKind::Shape {
            shape: ShapeKind::Ellipse,
            width: 40.0,
            height: 40.0,
            color: RgbaColor {
                r: 0.95,
                g: 0.30,
                b: 0.15,
                a: 0.9,
            },
        },
    );
    orb.transform.x = 30.0;
    orb.transform.y = 25.0;
    orb.blend_mode = BlendMode::Add;
    orb.expressions
        .insert("x".into(), "30 + sin(time * 3.14159) * 20".into());
    scene.layers[1].items.push(orb);

    // Layer 2: フリーベジェベクターシェイプ＋トリムパス
    let mut vec_cfg = VectorShapeConfig::star();
    vec_cfg.width = 70.0;
    vec_cfg.height = 70.0;
    vec_cfg.stroke_width = 3.5;
    vec_cfg.trim_end = 0.85;
    let mut vec_item = TimelineItem::new(
        "TrimBezierStar",
        RationalTime::ZERO,
        RationalTime::from_seconds(4.0),
        ItemKind::VectorShape { config: vec_cfg },
    );
    vec_item.transform.x = 45.0;
    vec_item.transform.y = 10.0;
    scene.layers[2].items.push(vec_item);

    // Layer 3: 決定論的シードパーティクル
    let emitter = ParticleConfig {
        seed: 2026,
        count: 45,
        size_px: 5.0,
        ..ParticleConfig::default()
    };
    let mut part = TimelineItem::new(
        "GoldenParticles",
        RationalTime::ZERO,
        RationalTime::from_seconds(4.0),
        ItemKind::ParticleEmitter { config: emitter },
    );
    part.transform.x = 80.0;
    part.transform.y = 45.0;
    scene.layers[3].items.push(part);

    // シーンカラーグレーディング（組み込み 3D LUT + コントラスト）
    scene.color_grade = SceneColorGrade {
        enabled: true,
        lut_path: Some("builtin:teal_orange".into()),
        lut_intensity: 0.6,
        contrast: 1.08,
        saturation: 1.1,
        ..SceneColorGrade::default()
    };
    proj
}

#[test]
fn golden_visual_regression_determinism_and_channel_invariants() {
    let proj = build_golden_test_project();
    let t = RationalTime::from_seconds(1.0);

    // 1. 決定論性検証: 異なる RenderGraph インスタンスが 1 バイトの誤差もなく同一 RGBA8 を出力する
    let mut g1 = RenderGraph::new();
    let mut g2 = RenderGraph::new();
    let img1 = g1
        .render_project_scene(&proj, proj.active_scene_id, t, false)
        .unwrap();
    let img2 = g2
        .render_project_scene(&proj, proj.active_scene_id, t, false)
        .unwrap();
    let rgba1 = img1.to_rgba8_srgb();
    let rgba2 = img2.to_rgba8_srgb();
    assert_eq!(rgba1, rgba2, "renderer must be bit-for-bit deterministic");
    assert_eq!(rgba1.len(), 160 * 90 * 4);

    // 2. 色・輝度・コントラスト不変条件: 背景青・中央の発光/ストローク/パーティクルが描画されていること
    let corner_px = &rgba1[0..4];
    assert!(
        corner_px[2] > corner_px[0] && corner_px[3] == 255,
        "corner background should stay cool blue opaque: {corner_px:?}"
    );
    let bright_pixels = rgba1
        .as_chunks::<4>()
        .0
        .iter()
        .filter(|px| u16::from(px[0]) + u16::from(px[1]) > 240)
        .count();
    assert!(
        bright_pixels >= 100,
        "expected orb + bezier star + particles to produce >=100 bright pixels, got {bright_pixels}"
    );

    // 3. 時系列アニメーション検証: t=0.5s と t=1.0s で確実に画面が変化していること
    let rgba_early = g1
        .render_project_scene(
            &proj,
            proj.active_scene_id,
            RationalTime::from_seconds(0.5),
            false,
        )
        .unwrap()
        .to_rgba8_srgb();
    let diff_bytes = rgba1
        .iter()
        .zip(rgba_early.iter())
        .filter(|(a, b)| a != b)
        .count();
    assert!(
        diff_bytes > 400,
        "animated expression & particles must visibly change across frames: diff={diff_bytes}"
    );
}

#[test]
fn golden_parallel_batch_render_matches_sequential_bit_for_bit() {
    let proj = build_golden_test_project();
    let times: Vec<RationalTime> = (0..8)
        .map(|f| RationalTime::from_seconds(f as f64 / 30.0))
        .collect();

    let mut seq_graph = RenderGraph::new();
    let seq_frames: Vec<Vec<u8>> = times
        .iter()
        .map(|&t| {
            seq_graph
                .render_project_scene(&proj, proj.active_scene_id, t, false)
                .unwrap()
                .to_rgba8_srgb()
        })
        .collect();

    let par_frames = render_frame_batch_parallel(
        &proj,
        proj.active_scene_id,
        None,
        &times,
        false,
        false,
        false,
        HwDecodeBackend::Software,
        &HashMap::new(),
        &HashMap::new(),
        4,
    );

    assert_eq!(par_frames.len(), seq_frames.len());
    for (idx, (seq, par)) in seq_frames.iter().zip(par_frames.iter()).enumerate() {
        assert_eq!(
            seq, par,
            "parallel frame {idx} diverged from sequential golden frame"
        );
    }
}

#[test]
fn golden_v20_node_graph_and_ai_vision_determinism() {
    let mut proj = build_golden_test_project();
    let t = RationalTime::from_seconds(1.0);

    // 1. レイヤーレンダリングと NodeCompositeGraph::from_scene_layers の視覚一致を検証
    let mut g_layers = RenderGraph::new();
    let layer_rgba = g_layers
        .render_project_scene(&proj, proj.active_scene_id, t, false)
        .unwrap()
        .to_rgba8_srgb();

    {
        let scene = proj.active_scene_mut().unwrap();
        scene.node_graph = ve_core::NodeCompositeGraph::from_scene_layers(scene);
    }
    let mut g_nodes = RenderGraph::new();
    let node_rgba_1 = g_nodes
        .render_project_scene(&proj, proj.active_scene_id, t, false)
        .unwrap()
        .to_rgba8_srgb();
    let node_rgba_2 = RenderGraph::new()
        .render_project_scene(&proj, proj.active_scene_id, t, false)
        .unwrap()
        .to_rgba8_srgb();

    assert_eq!(
        node_rgba_1, node_rgba_2,
        "node graph rendering must be bit-for-bit deterministic"
    );
    assert_eq!(
        layer_rgba, node_rgba_1,
        "NodeCompositeGraph::from_scene_layers must reproduce layer composition bit-for-bit"
    );
}

#[test]
fn golden_v21_curves_hsl_corner_pin_and_kinetic_subtitles() {
    let mut proj = build_golden_test_project();
    {
        let scene = proj.active_scene_mut().unwrap();
        scene.color_grade.enabled = true;
        scene.color_grade.curves = ve_core::ColorCurves::preset_warm_cinema();
        scene.color_grade.hsl_qualifier = ve_core::HslQualifier {
            enabled: true,
            hue_center_deg: 200.0,
            hue_width_deg: 40.0,
            sat_scale: 1.25,
            ..ve_core::HslQualifier::default()
        };
        if let Some(item) = scene.layers[0].items.first_mut() {
            item.corner_pin = ve_core::CornerPinConfig {
                enabled: true,
                tl: [0.15, 0.12],
                tr: [0.85, 0.18],
                br: [0.92, 0.88],
                bl: [0.08, 0.86],
                feather_px: 1.5,
            };
        }
        let mut sub = TimelineItem::new(
            "Kinetic Sub",
            RationalTime::ZERO,
            RationalTime::from_seconds(2.0),
            ItemKind::Text {
                content: "今日は 最高の 動画編集 です".into(),
                font_family: "Sans".into(),
                font_size: 28.0,
                color: RgbaColor::WHITE,
                animator: ve_core::TextAnimator::default(),
            },
        );
        sub.kinetic_subtitle.enabled = true;
        sub.transform.x = 20.0;
        sub.transform.y = 110.0;
        scene.layers[2].items.push(sub);
    }

    let t1 = RationalTime::from_seconds(0.4);
    let t2 = RationalTime::from_seconds(1.5);
    let mut g1 = RenderGraph::new();
    let mut g2 = RenderGraph::new();
    let a1 = g1
        .render_project_scene(&proj, proj.active_scene_id, t1, false)
        .unwrap()
        .to_rgba8_srgb();
    let a2 = g2
        .render_project_scene(&proj, proj.active_scene_id, t1, false)
        .unwrap()
        .to_rgba8_srgb();
    assert_eq!(a1, a2, "v2.1 rendering must be bit-for-bit deterministic");

    let later = g1
        .render_project_scene(&proj, proj.active_scene_id, t2, false)
        .unwrap()
        .to_rgba8_srgb();
    let changed = a1.iter().zip(later.iter()).filter(|(x, y)| x != y).count();
    assert!(
        changed > 200,
        "v2.1 kinetic subtitles + motion must visibly progress over time: changed={changed}"
    );
}

#[test]
fn golden_v30_mesh3d_pbr_and_gpu_compute_determinism() {
    let mut proj = build_golden_test_project();
    {
        let scene = proj.active_scene_mut().unwrap();
        let mut cube_item = TimelineItem::new(
            "PBR Torus",
            RationalTime::ZERO,
            RationalTime::from_seconds(3.0),
            ItemKind::Mesh3D {
                config: ve_core::Mesh3DConfig {
                    preset: ve_core::Mesh3DPreset::Torus,
                    width: 120.0,
                    height: 120.0,
                    metallic: 0.75,
                    roughness: 0.22,
                    auto_spin_deg_per_sec: 90.0,
                    ..ve_core::Mesh3DConfig::default()
                },
            },
        );
        cube_item.transform.x = 100.0;
        cube_item.transform.y = 30.0;
        scene.layers[2].items.push(cube_item);
    }

    let t0 = RationalTime::from_seconds(0.2);
    let t1 = RationalTime::from_seconds(1.1);
    let mut g1 = RenderGraph::new();
    let mut g2 = RenderGraph::new();
    let r1 = g1
        .render_project_scene(&proj, proj.active_scene_id, t0, false)
        .unwrap()
        .to_rgba8_srgb();
    let r2 = g2
        .render_project_scene(&proj, proj.active_scene_id, t0, false)
        .unwrap()
        .to_rgba8_srgb();
    assert_eq!(
        r1, r2,
        "v3.0 PBR Mesh3D rendering must be bit-for-bit deterministic"
    );

    let later = g1
        .render_project_scene(&proj, proj.active_scene_id, t1, false)
        .unwrap()
        .to_rgba8_srgb();
    let diff = r1.iter().zip(later.iter()).filter(|(a, b)| a != b).count();
    assert!(
        diff > 400,
        "v3.0 spinning 3D PBR mesh must visibly animate across frames: diff={diff}"
    );

    let caps = ve_render::detect_gpu_v30_capabilities();
    assert!(caps.color_shader_valid && caps.scopes_shader_valid && caps.composite_shader_valid);
}

#[test]
fn golden_v40_acescg_generative_bg_and_physics_determinism() {
    let mut proj = build_golden_test_project();
    {
        let scene = proj.active_scene_mut().unwrap();
        let bg = TimelineItem::new(
            "Aurora BG",
            RationalTime::ZERO,
            RationalTime::from_seconds(3.0),
            ItemKind::GenerativeBg {
                config: ve_core::GenerativeBgConfig {
                    preset: ve_core::GenerativeBgPreset::AuroraBorealis,
                    width: scene.width as f32,
                    height: scene.height as f32,
                    ..ve_core::GenerativeBgPreset::for_preset(
                        ve_core::GenerativeBgPreset::AuroraBorealis,
                    )
                },
            },
        );
        scene.layers[0].items.insert(0, bg);
        scene.color_management = ve_core::ColorManagementConfig {
            enabled: true,
            tone_mapper: ve_core::ToneMapper::AgX,
            exposure_stops: 0.35,
            ..ve_core::ColorManagementConfig::default()
        };
    }

    let t0 = RationalTime::from_seconds(0.3);
    let t1 = RationalTime::from_seconds(1.4);
    let mut g1 = RenderGraph::new();
    let mut g2 = RenderGraph::new();
    let r1 = g1
        .render_project_scene(&proj, proj.active_scene_id, t0, false)
        .unwrap()
        .to_rgba8_srgb();
    let r2 = g2
        .render_project_scene(&proj, proj.active_scene_id, t0, false)
        .unwrap()
        .to_rgba8_srgb();
    assert_eq!(
        r1, r2,
        "v4.0 ACEScg + GenerativeBg rendering must be bit-for-bit deterministic"
    );

    let later = g1
        .render_project_scene(&proj, proj.active_scene_id, t1, false)
        .unwrap()
        .to_rgba8_srgb();
    let diff = r1.iter().zip(later.iter()).filter(|(a, b)| a != b).count();
    assert!(
        diff > 400,
        "v4.0 GenerativeBg aurora must animate across frames: diff={diff}"
    );

    let (best_t, score, hero) =
        ve_render::select_best_thumbnail_frame(&mut g1, &proj, proj.active_scene_id, 5)
            .expect("hero thumbnail should succeed");
    assert!(best_t >= 0.0 && score > 1.0);
    assert_eq!((hero.width, hero.height), (1280, 720));
}

#[test]
fn golden_v50_rigged_puppet_speed_ramp_and_cinema_finishing_determinism() {
    let mut proj = build_golden_test_project();
    {
        let scene = proj.active_scene_mut().unwrap();
        let mut puppet = TimelineItem::new(
            "HeroPuppet",
            RationalTime::ZERO,
            RationalTime::from_seconds(3.0),
            ItemKind::RiggedPuppet {
                config: Box::new(ve_core::Rig2DConfig::default_humanoid()),
            },
        );
        puppet.transform.x = 60.0;
        puppet.transform.y = 10.0;
        puppet.speed_ramp = ve_core::SpeedRampPreset::BulletTimeDip.default_config();
        scene.layers[2].items.push(puppet);
        scene.cinema_finishing = ve_core::CinemaFinishingConfig {
            burn_in_timecode: true,
            watermark_text: "V5 GOLDEN".into(),
            ..ve_core::CinemaFinishingConfig::preset_kodak_35mm()
        };
    }

    let t0 = RationalTime::from_seconds(0.2);
    let t1 = RationalTime::from_seconds(1.2);
    let mut g1 = RenderGraph::new();
    let mut g2 = RenderGraph::new();
    let r1 = g1
        .render_project_scene(&proj, proj.active_scene_id, t0, false)
        .unwrap()
        .to_rgba8_srgb();
    let r2 = g2
        .render_project_scene(&proj, proj.active_scene_id, t0, false)
        .unwrap()
        .to_rgba8_srgb();
    assert_eq!(
        r1, r2,
        "v5.0 RiggedPuppet + CinemaFinishing rendering must be bit-for-bit deterministic"
    );

    let later = g1
        .render_project_scene(&proj, proj.active_scene_id, t1, false)
        .unwrap()
        .to_rgba8_srgb();
    let diff = r1.iter().zip(later.iter()).filter(|(a, b)| a != b).count();
    assert!(
        diff > 400,
        "v5.0 rigged puppet + grain + timecode burn-in must progress over time: diff={diff}"
    );
}

#[test]
fn golden_v60_data_chart_and_vfx_paint_determinism() {
    let mut proj = build_golden_test_project();
    {
        let scene = proj.active_scene_mut().unwrap();
        let mut chart = TimelineItem::new(
            "RevenueChart",
            RationalTime::ZERO,
            RationalTime::from_seconds(3.0),
            ItemKind::DataChart {
                config: Box::new(ve_core::DataChartConfig::for_kind(
                    ve_core::ChartKind::BarChart,
                )),
            },
        );
        chart.transform.x = 20.0;
        chart.transform.y = 10.0;
        chart.vfx_paint = ve_core::VfxPaintConfig {
            enabled: true,
            animate_write_on: true,
            strokes: vec![ve_core::PaintStroke::brush_glow(
                vec![[0.12, 0.78], [0.88, 0.24]],
                6.0,
                ve_core::RgbaColor {
                    r: 1.0,
                    g: 0.35,
                    b: 0.55,
                    a: 1.0,
                },
            )],
        };
        scene.layers[2].items.push(chart);
    }

    let t0 = RationalTime::from_seconds(0.25);
    let t1 = RationalTime::from_seconds(1.5);
    let mut g1 = RenderGraph::new();
    let mut g2 = RenderGraph::new();
    let r1 = g1
        .render_project_scene(&proj, proj.active_scene_id, t0, false)
        .unwrap()
        .to_rgba8_srgb();
    let r2 = g2
        .render_project_scene(&proj, proj.active_scene_id, t0, false)
        .unwrap()
        .to_rgba8_srgb();
    assert_eq!(
        r1, r2,
        "v6.0 DataChart + VfxPaint rendering must be bit-for-bit deterministic"
    );

    let later = g1
        .render_project_scene(&proj, proj.active_scene_id, t1, false)
        .unwrap()
        .to_rgba8_srgb();
    let diff = r1.iter().zip(later.iter()).filter(|(a, b)| a != b).count();
    assert!(
        diff > 300,
        "v6.0 DataChart bar growth + Write-On VFX paint must progress over time: diff={diff}"
    );
}

#[test]
fn golden_v70_frame_pool_reuse_interval_tree_and_ab_split_determinism() {
    let mut proj = build_golden_test_project();
    {
        let scene = proj.active_scene_mut().unwrap();
        // 120 クリップ追加して RenderGraph の $O(\log N)$ 区間木パス (>= 64 items) を発火させる
        for i in 0..120 {
            let mut bar = TimelineItem::new(
                format!("IdxClip_{i}"),
                RationalTime::from_seconds(i as f64 * 0.2),
                RationalTime::from_seconds(0.35),
                ItemKind::Shape {
                    shape: ShapeKind::Rectangle,
                    width: 24.0,
                    height: 16.0,
                    color: RgbaColor {
                        r: 0.25,
                        g: 0.85,
                        b: 0.65,
                        a: 0.9,
                    },
                },
            );
            bar.transform.x = ((i * 11) % 120) as f32;
            bar.transform.y = ((i * 7) % 60) as f32;
            scene.layers[1].items.push(bar);
        }
        scene.ab_compare = ve_core::AbCompareConfig {
            mode: ve_core::AbCompareMode::VerticalSplit,
            reference: ve_core::AbReferenceSource::UngradedBypass,
            split_ratio: 0.5,
            show_divider: true,
            ..ve_core::AbCompareConfig::default()
        };
    }

    let t = RationalTime::from_seconds(1.1);
    let mut g_linear = RenderGraph::new(); // active_revision == 0 -> 線形走査
    let mut g_indexed = RenderGraph::new();
    g_indexed.active_revision = 42; // active_revision > 0 -> 区間木 $O(\log N)$ パス

    let out_lin = g_linear
        .render_project_scene(&proj, proj.active_scene_id, t, false)
        .unwrap()
        .to_rgba8_srgb();
    let out_idx1 = g_indexed
        .render_project_scene(&proj, proj.active_scene_id, t, false)
        .unwrap()
        .to_rgba8_srgb();
    let out_idx2 = g_indexed
        .render_project_scene(&proj, proj.active_scene_id, t, false)
        .unwrap()
        .to_rgba8_srgb();

    // 1. 区間木パスと線形走査パス、および 2 回目のフレームプール再利用描画が 1 バイトの誤差もなく完全一致すること
    assert_eq!(out_lin, out_idx1);
    assert_eq!(out_idx1, out_idx2);
    assert!(
        g_indexed.frame_pool.metrics(0).pool_reuses >= 4,
        "2nd render pass must reuse pooled layer canvases"
    );

    // 2. A/B スプリット比較ビュー (Before Ungraded vs After Graded) が決定論的かつ左右でグレーディング差を可視化すること
    let ab1 = ve_render::render_ab_compare_scene(
        &mut g_indexed,
        &proj,
        proj.active_scene_id,
        t,
        160,
        90,
        None,
    )
    .unwrap()
    .to_rgba8_srgb();
    let ab2 = ve_render::render_ab_compare_scene(
        &mut g_linear,
        &proj,
        proj.active_scene_id,
        t,
        160,
        90,
        None,
    )
    .unwrap()
    .to_rgba8_srgb();
    assert_eq!(ab1, ab2);
    assert_ne!(
        ab1, out_idx1,
        "A/B split must differ from full graded-only frame"
    );
}

#[test]
fn golden_v80_planar_roto_svg_morph_optical_vfx_and_adr_determinism() {
    let mut proj = build_golden_test_project();
    {
        let scene = proj.active_scene_mut().unwrap();
        let mut svg_item = TimelineItem::new(
            "SvgMorphLogo",
            RationalTime::ZERO,
            RationalTime::from_seconds(3.0),
            ItemKind::SvgMorph {
                config: Box::new(ve_core::SvgMorphConfig {
                    width: 110.0,
                    height: 110.0,
                    path_a_d: ve_core::SvgShapePreset::LightningBolt
                        .svg_path_d()
                        .to_string(),
                    path_b_d: ve_core::SvgShapePreset::Heart.svg_path_d().to_string(),
                    morph_progress: 0.4,
                    auto_morph_hz: 0.5,
                    ..ve_core::SvgMorphConfig::default()
                }),
            },
        );
        svg_item.transform.x = 24.0;
        svg_item.transform.y = 8.0;
        svg_item.warp_displace = ve_core::WarpDisplaceConfig {
            enabled: true,
            preset: ve_core::WarpPreset::FlagWave,
            amount: 0.35,
            ..ve_core::WarpDisplaceConfig::default()
        };
        svg_item.roto_brush = ve_core::RotoBrushConfig {
            enabled: true,
            keyframes: vec![ve_core::RotoKeyframe {
                time: RationalTime::ZERO,
                vertices: ve_core::RotoBrushConfig::default_ellipse_vertices(
                    0.5, 0.5, 0.42, 0.42, 8,
                ),
                feather_px: 2.0,
                expansion_px: 0.0,
            }],
            ..ve_core::RotoBrushConfig::default()
        };
        scene.layers[1].items.push(svg_item);

        scene.optical_vfx =
            ve_core::OpticalVfxConfig::from_preset(ve_core::OpticalVfxPreset::VintagePrismLens);
        scene.adr_session.enabled = true;
        scene.adr_session.cues.push(ve_core::AdrCue::new(
            1,
            "Hero",
            "ここだ！",
            RationalTime::from_seconds(3.0),
            RationalTime::from_seconds(1.5),
        ));
    }

    let t0 = RationalTime::from_seconds(0.5);
    let t1 = RationalTime::from_seconds(1.2);
    let mut g1 = RenderGraph::new();
    let mut g2 = RenderGraph::new();
    let f1 = g1
        .render_project_scene(&proj, proj.active_scene_id, t0, false)
        .unwrap()
        .to_rgba8_srgb();
    let f2 = g2
        .render_project_scene(&proj, proj.active_scene_id, t0, false)
        .unwrap()
        .to_rgba8_srgb();
    assert_eq!(
        f1, f2,
        "v8.0 SvgMorph + Warp + RotoBrush + OpticalVFX + ADR must be bit-for-bit deterministic"
    );

    let f_later = g1
        .render_project_scene(&proj, proj.active_scene_id, t1, false)
        .unwrap()
        .to_rgba8_srgb();
    let diff = f1
        .iter()
        .zip(f_later.iter())
        .filter(|(a, b)| a != b)
        .count();
    assert!(
        diff > 200,
        "v8.0 SVG morph + flag warp + ADR streamer must animate over time: diff={diff}"
    );
}

#[test]
fn golden_v90_vtuber_mesh_verlet_and_live_stinger_determinism() {
    let mut proj = build_golden_test_project();
    {
        let scene = proj.active_scene_mut().unwrap();
        let mut vt = TimelineItem::new(
            "VtuberHero",
            RationalTime::ZERO,
            RationalTime::from_seconds(3.0),
            ItemKind::VtuberAvatar {
                config: Box::new(ve_core::VtuberMeshConfig {
                    width: 110.0,
                    height: 110.0,
                    preset: ve_core::VtuberAvatarPreset::CyberFoxViolet,
                    blend_shapes: ve_core::VtuberBlendShapes {
                        head_yaw_deg: 22.0,
                        mouth_open: 0.65,
                        mouth_smile: 0.7,
                        ..ve_core::VtuberBlendShapes::default()
                    },
                    show_wireframe: true,
                    ..ve_core::VtuberMeshConfig::default()
                }),
            },
        );
        vt.transform.x = 80.0;
        vt.transform.y = 48.0;
        scene.layers[1].items.push(vt);
        scene.live_switcher.enabled = true;
        scene.live_switcher.recording_active = true;
        scene.live_switcher.show_tally_hud = true;
    }

    let t0 = RationalTime::from_seconds(0.4);
    let t1 = RationalTime::from_seconds(1.1);
    let mut g1 = RenderGraph::new();
    let mut g2 = RenderGraph::new();
    let f1 = g1
        .render_project_scene(&proj, proj.active_scene_id, t0, false)
        .unwrap();
    let f2 = g2
        .render_project_scene(&proj, proj.active_scene_id, t0, false)
        .unwrap();
    assert_eq!(
        f1.to_rgba8_srgb(),
        f2.to_rgba8_srgb(),
        "v9.0 VTuber 2D mesh + Verlet physics + Live tally HUD must be bit-for-bit deterministic"
    );

    let f_later = g1
        .render_project_scene(&proj, proj.active_scene_id, t1, false)
        .unwrap();
    let stinger = ve_render::render_live_stinger_transition(
        &f1,
        &f_later,
        &ve_core::StingerConfig::default(),
        0.5,
    );
    assert_ne!(
        stinger.to_rgba8_srgb(),
        f1.to_rgba8_srgb(),
        "Live stinger diagonal wipe must visibly transform frame at progress=0.5"
    );
}

#[test]
fn golden_v100_spatial_360_fluid_cloth_ibl_and_mocap_determinism() {
    let mut proj = Project::new(
        "GoldenV100",
        ProjectSettings {
            width: 160,
            height: 96,
            fps: ve_core::FrameRate::FPS_30,
            ..ProjectSettings::default()
        },
    );
    {
        let scene = proj.active_scene_mut().unwrap();
        scene.lighting_3d_adv = ve_core::Lighting3DAdvConfig {
            shadow_map_enabled: true,
            shadow_map_size: 96,
            hdri_ibl_enabled: true,
            hdri_preset: ve_core::HdriEnvPreset::GoldenSunset,
            ground_catcher_enabled: true,
            ..ve_core::Lighting3DAdvConfig::default()
        };

        let mut fluid = TimelineItem::new(
            "FluidFlame",
            RationalTime::ZERO,
            RationalTime::from_seconds(3.0),
            ItemKind::FluidSim {
                config: Box::new(ve_core::FluidSimConfig {
                    width: 84.0,
                    height: 84.0,
                    grid_w: 28,
                    grid_h: 28,
                    ..ve_core::FluidSimConfig::from_preset(ve_core::FluidPreset::BonfireFlame)
                }),
            },
        );
        fluid.transform.x = 42.0;
        fluid.transform.y = 48.0;
        scene.layers[0].items.push(fluid);

        let mut cloth = TimelineItem::new(
            "ClothBanner",
            RationalTime::ZERO,
            RationalTime::from_seconds(3.0),
            ItemKind::ClothSim {
                config: Box::new(ve_core::ClothSimConfig {
                    width: 80.0,
                    height: 60.0,
                    cols: 8,
                    rows: 6,
                    ..ve_core::ClothSimConfig::from_preset(ve_core::ClothPreset::CyberFlag)
                }),
            },
        );
        cloth.transform.x = 118.0;
        cloth.transform.y = 48.0;
        scene.layers[1].items.push(cloth);

        let mut mesh = TimelineItem::new(
            "CubeShadowIBL",
            RationalTime::ZERO,
            RationalTime::from_seconds(3.0),
            ItemKind::Mesh3D {
                config: ve_core::Mesh3DConfig {
                    width: 64.0,
                    height: 64.0,
                    ..ve_core::Mesh3DConfig::default()
                },
            },
        );
        mesh.transform.x = 80.0;
        mesh.transform.y = 48.0;
        scene.layers[2].items.push(mesh);

        scene.spatial_video =
            ve_core::SpatialVideoConfig::from_preset(ve_core::Spatial360Preset::Anaglyph3DReview);
    }

    let t = RationalTime::from_seconds(0.8);
    let mut g1 = RenderGraph::new();
    let mut g2 = RenderGraph::new();
    let f1 = g1
        .render_project_scene(&proj, proj.active_scene_id, t, false)
        .unwrap();
    let f2 = g2
        .render_project_scene(&proj, proj.active_scene_id, t, false)
        .unwrap();
    let rgba1 = f1.to_rgba8_srgb();
    assert_eq!(
        rgba1,
        f2.to_rgba8_srgb(),
        "v10.0 fluid + cloth + 3D shadow/IBL + spatial 3D must be bit-for-bit deterministic"
    );

    // レンダリング結果からシルエット 2D 姿勢抽出も決定論的に動作する
    let pose = ve_core::extract_silhouette_pose_from_rgba8(&rgba1, f1.width, f1.height, 0.08, 0.8);
    assert!(pose.confidence > 0.1);
}

#[test]
fn golden_v110_zero_copy_gpu_graph_adaptive_fastbin_and_profiler_hud() {
    let mut proj = Project::new(
        "GoldenV110",
        ProjectSettings {
            width: 240,
            height: 136,
            fps: ve_core::FrameRate::FPS_60,
            ..ProjectSettings::default()
        },
    );
    proj.profiler_hud.enabled = true;
    proj.profiler_hud.show_frame_graph = true;
    proj.adaptive_playback.enabled = true;
    {
        let scene = proj.active_scene_mut().unwrap();
        scene.color_grade.enabled = true;
        scene.color_grade.exposure = 0.2;
        scene.color_grade.contrast = 1.15;
        scene.color_management.enabled = true;
        scene.spatial_video =
            ve_core::SpatialVideoConfig::from_preset(ve_core::Spatial360Preset::ActionHorizonLock);

        let mut rect = TimelineItem::new(
            "HeroPlate",
            RationalTime::ZERO,
            RationalTime::from_seconds(4.0),
            ItemKind::Shape {
                shape: ve_core::ShapeKind::Rectangle,
                width: 140.0,
                height: 76.0,
                color: ve_core::RgbaColor {
                    r: 0.25,
                    g: 0.65,
                    b: 0.95,
                    a: 1.0,
                },
            },
        );
        rect.transform.x = 120.0;
        rect.transform.y = 68.0;
        scene.layers[0].items.push(rect);
    }

    // 1. FastBin SHA-256 ラウンドトリップで完全一致すること
    let fb = ve_core::encode_project_fastbin(&proj).unwrap();
    let restored = ve_core::decode_project_fastbin(&fb).unwrap();
    assert_eq!(proj, restored);

    // 2. プロファイル付きレンダリングの決定論性＆HUD 描画＆実測パス内訳検証
    let t = RationalTime::from_seconds(0.5);
    let mut g1 = RenderGraph::new();
    let mut g2 = RenderGraph::new();
    let (img1, rep1) = g1
        .render_project_scene_profiled(&proj, proj.active_scene_id, t, 240, 136, false, 2)
        .unwrap();
    let (img2, rep2) = g2
        .render_project_scene_profiled(&restored, restored.active_scene_id, t, 240, 136, false, 2)
        .unwrap();
    assert_eq!(rep1.adaptive_divisor, 2);
    assert!(rep1.active_item_count >= 1);
    assert!(
        rep1.pass_breakdown.len() >= 3,
        "expected LayerComposite + ColorGrade + ACEScg + Spatial360 breakdown, got {:?}",
        rep1.pass_breakdown
    );
    assert_eq!(rep1.width, 240);
    assert_eq!(rep2.width, 240);
    assert_eq!(img1.width, 240);
    assert_eq!(img2.height, 136);

    // HUD を無効にしたフレームと比較して、左上 HUD 領域が実際に描画されていること
    let mut no_hud_proj = proj.clone();
    no_hud_proj.profiler_hud.enabled = false;
    let (img_no_hud, _) = g1
        .render_project_scene_profiled(
            &no_hud_proj,
            no_hud_proj.active_scene_id,
            t,
            240,
            136,
            false,
            2,
        )
        .unwrap();
    assert_ne!(
        img1.to_rgba8_srgb(),
        img_no_hud.to_rgba8_srgb(),
        "Profiler HUD overlay must visibly render onto frame when enabled"
    );

    // 3. v11.0 ゼロコピー GPU/CPU グラフチェーンベンチマーク（全 16 本 WGSL Naga 検証）
    let stats = ve_render::benchmark_v110_zero_copy_graph(160, 90);
    assert_eq!(stats.validated_shader_count, 28);
    assert!(stats.all_shaders_valid);
    assert_eq!(stats.intermediate_cpu_readbacks, 0);
}

#[test]
fn golden_v120_hdr_color_warper_vertical_ruby_repeater_and_bevel() {
    let mut proj = Project::new("GoldenV120", ProjectSettings::default());
    let scene_id = proj.active_scene_id;
    {
        let scene = proj.active_scene_mut().unwrap();
        scene.width = 320;
        scene.height = 180;

        // #65 HDR マスタリング（PQ 1000nit + SDR トリムプレビュー）
        scene.hdr_mastering = ve_core::HdrMasteringConfig {
            enabled: true,
            standard: ve_core::HdrStandard::Hdr10Pq1000,
            mastering_peak_nits: 1000.0,
            sdr_trim_preview: true,
            ..ve_core::HdrMasteringConfig::default()
        };

        // #66 プロ・カラリスト（Power Window + 6x6 Color Warper + Kodak 2383）
        scene.pro_colorist = ve_core::ProColoristConfig {
            enabled: true,
            power_windows: vec![ve_core::PowerWindowGrade::default()],
            color_warper: ve_core::ColorWarperGrid::from_preset(
                ve_core::ColorWarperPreset::TealOrangeCinema,
            ),
            film_print: ve_core::FilmPrintConfig {
                stock: ve_core::FilmPrintStock::Kodak2383D65,
                strength: 0.75,
                density_contrast: 1.08,
                warmth: 0.05,
            },
        };

        // #68 縦書きルビ＋縦中横＋JIS禁則テキスト
        let mut v_text = TimelineItem::new(
            "VerticalRubyTitle",
            RationalTime::ZERO,
            RationalTime::from_seconds(3.0),
            ItemKind::Text {
                content: "<rb>映画<rt>えいが</rt></rb>24時間！".into(),
                font_family: "sans-serif".into(),
                font_size: 24.0,
                color: RgbaColor::WHITE,
                animator: ve_core::TextAnimator::default(),
            },
        );
        v_text.transform.x = 240.0;
        v_text.transform.y = 90.0;
        v_text.vertical_typography = ve_core::VerticalTypographyConfig {
            enabled: true,
            ..ve_core::VerticalTypographyConfig::default()
        };
        scene.layers[0].items.push(v_text);

        // #68 VectorShape 放射リピーター
        let mut rep_item = TimelineItem::new(
            "RadialRepeater",
            RationalTime::ZERO,
            RationalTime::from_seconds(3.0),
            ItemKind::VectorShape {
                config: ve_core::VectorShapeConfig {
                    width: 28.0,
                    height: 28.0,
                    fill: ve_core::VectorFillMode::Solid(RgbaColor {
                        r: 0.25,
                        g: 0.85,
                        b: 0.95,
                        a: 1.0,
                    }),
                    ..ve_core::VectorShapeConfig::default()
                },
            },
        );
        rep_item.transform.x = 85.0;
        rep_item.transform.y = 90.0;
        rep_item.shape_repeater = ve_core::ShapeRepeaterConfig {
            enabled: true,
            pattern: ve_core::RepeaterPattern::Radial,
            copies: 6,
            radius_px: 34.0,
            delay_sec_per_copy: 0.0,
            ..ve_core::ShapeRepeaterConfig::default()
        };
        scene.layers[1].items.push(rep_item);

        // #68 3D 面取り押し出しテキスト
        let mut bevel_3d = TimelineItem::new(
            "Beveled3DTitle",
            RationalTime::ZERO,
            RationalTime::from_seconds(3.0),
            ItemKind::Mesh3D {
                config: ve_core::Mesh3DConfig {
                    preset: ve_core::Mesh3DPreset::ExtrudedText,
                    text_content: "HDR".into(),
                    extrude_depth: 0.35,
                    bevel_size: 0.08,
                    bevel_segments: 3,
                    width: 120.0,
                    height: 80.0,
                    ..ve_core::Mesh3DConfig::default()
                },
            },
        );
        bevel_3d.transform.x = 160.0;
        bevel_3d.transform.y = 90.0;
        scene.layers[2].items.push(bevel_3d);
    }

    let t = RationalTime::from_seconds(0.5);
    let mut g1 = RenderGraph::new();
    let mut g2 = RenderGraph::new();
    let (f1, rep1) = g1
        .render_project_scene_profiled(&proj, scene_id, t, 320, 180, false, 1)
        .unwrap();
    let (f2, _rep2) = g2
        .render_project_scene_profiled(&proj, scene_id, t, 320, 180, false, 1)
        .unwrap();

    // 決定論的完全一致
    assert_eq!(f1.to_rgba8_srgb(), f2.to_rgba8_srgb());
    assert!(
        rep1.pass_breakdown
            .iter()
            .any(|p| p.pass_name == "ProColorist"),
        "expected ProColorist pass timing sample: {:?}",
        rep1.pass_breakdown
    );
    assert!(
        rep1.pass_breakdown
            .iter()
            .any(|p| p.pass_name == "HdrMastering"),
        "expected HdrMastering pass timing sample: {:?}",
        rep1.pass_breakdown
    );

    // 全 12 本 WGSL シェーダー Naga 静的検証（v12.0〜v14.0 を含む）
    let checks = ve_render::validate_all_builtin_wgsl_shaders();
    assert_eq!(checks.len(), 28);
    assert!(checks.iter().all(|c| c.valid));
}

#[test]
fn golden_v130_skinned_3d_volumetric_voronoi_and_exr_relight() {
    let mut proj = Project::new("GoldenV130", ProjectSettings::default());
    let scene_id = proj.active_scene_id;
    {
        let scene = proj.active_scene_mut().unwrap();
        scene.width = 240;
        scene.height = 136;

        // #69 スケルタル 3D キャラクター（LBS + VRM 表情モーフ）
        let mut char_cfg = ve_core::SkinnedCharacter3DConfig {
            preset: ve_core::SkinnedCharPreset::StylizedVtuberVrm,
            pose_preset: ve_core::SkinnedCharPosePreset::WaveGreeting,
            width: 110.0,
            height: 110.0,
            ..ve_core::SkinnedCharacter3DConfig::default()
        };
        char_cfg.morph_weights.insert("Joy".into(), 0.9);
        let mut char_item = TimelineItem::new(
            "SkinnedHeroV13",
            RationalTime::ZERO,
            RationalTime::from_seconds(3.0),
            ItemKind::SkinnedCharacter3D {
                config: Box::new(char_cfg),
            },
        );
        char_item.transform.x = 76.0;
        char_item.transform.y = 68.0;
        scene.layers[0].items.push(char_item);

        // #71 Voronoi 破砕＋流体連成
        let mut fluid_item = TimelineItem::new(
            "FluidDriver",
            RationalTime::ZERO,
            RationalTime::from_seconds(3.0),
            ItemKind::FluidSim {
                config: Box::new(ve_core::FluidSimConfig {
                    width: 80.0,
                    height: 80.0,
                    ..ve_core::FluidSimConfig::default()
                }),
            },
        );
        fluid_item.transform.x = 172.0;
        fluid_item.transform.y = 68.0;
        scene.layers[1].items.push(fluid_item);

        let mut frac_cfg = ve_core::VoronoiFractureConfig::from_preset(
            ve_core::VoronoiFracturePreset::TitleExplosion,
        );
        frac_cfg.width = 110.0;
        frac_cfg.height = 84.0;
        let mut frac_item = TimelineItem::new(
            "VoronoiBlast",
            RationalTime::ZERO,
            RationalTime::from_seconds(3.0),
            ItemKind::VoronoiFracture {
                config: Box::new(frac_cfg),
            },
        );
        frac_item.transform.x = 168.0;
        frac_item.transform.y = 68.0;
        scene.layers[2].items.push(frac_item);

        scene.fluid_coupling.enabled = true;
        // #70 ボリューメトリック VFX + ビジュアル WGSL シェーダーグラフ
        scene.volumetric_vfx =
            ve_core::VolumetricVfxConfig::from_preset(ve_core::VolumetricPreset::CinemaGodFog);
        scene.visual_shader_graph = ve_core::VisualShaderGraphConfig::from_preset(
            ve_core::ShaderGraphPreset::EnergyShieldHex,
        );
        scene.visual_shader_graph.blend_opacity = 0.35;
        // #72 深度/法線マップ駆動 3D リライティング
        scene.photo_relight = ve_core::PhotoRelightConfig {
            enabled: true,
            depth_bokeh_strength: 0.25,
            ..ve_core::PhotoRelightConfig::default()
        };
    }

    let t = RationalTime::from_seconds(0.75);
    let mut g1 = RenderGraph::new();
    let mut g2 = RenderGraph::new();
    let (f1, rep1) = g1
        .render_project_scene_profiled(&proj, scene_id, t, 240, 136, false, 1)
        .unwrap();
    let (f2, _rep2) = g2
        .render_project_scene_profiled(&proj, scene_id, t, 240, 136, false, 1)
        .unwrap();
    assert_eq!(
        f1.to_rgba8_srgb(),
        f2.to_rgba8_srgb(),
        "v13.0 skinned 3D + volumetric + shader graph + voronoi + relight must be bit-for-bit deterministic"
    );
    for expected_pass in ["VolumetricVFX", "VisualShaderGraph", "PhotoRelight3D"] {
        assert!(
            rep1.pass_breakdown
                .iter()
                .any(|p| p.pass_name == expected_pass),
            "expected {expected_pass} pass timing in {:?}",
            rep1.pass_breakdown
        );
    }

    // OpenEXR 16-bit Multi-Channel RLE 往復＋ノード合成評価の検証
    let exr = ve_core::ExrMultiChannelFrame::synthetic_studio_sphere(48, 32);
    let encoded = ve_core::encode_openexr_half_multichannel(&exr).unwrap();
    let decoded = ve_core::decode_openexr_half_multichannel(&encoded).unwrap();
    assert_eq!(decoded.width, 48);
    assert_eq!(decoded.height, 32);

    // 全 12 本組み込み WGSL シェーダー Naga 検証
    let checks = ve_render::validate_all_builtin_wgsl_shaders();
    assert_eq!(checks.len(), 28);
    assert!(checks.iter().all(|c| c.valid));
}

#[test]
fn golden_v140_brand_cvd_wcag_and_wasm_v2() {
    let mut proj = Project::new("GoldenV140", ProjectSettings::default());
    let scene_id = proj.active_scene_id;
    {
        let scene = proj.active_scene_mut().unwrap();
        scene.width = 240;
        scene.height = 136;
        let mut caption = TimelineItem::new(
            "BrandCaption",
            RationalTime::ZERO,
            RationalTime::from_seconds(3.0),
            ItemKind::Text {
                content: "v14.0 Enterprise Studio".into(),
                font_family: "sans-serif".into(),
                font_size: 28.0,
                color: RgbaColor {
                    r: 0.28,
                    g: 0.28,
                    b: 0.30,
                    a: 1.0,
                },
                animator: ve_core::TextAnimator::default(),
            },
        );
        caption.transform.x = 24.0;
        caption.transform.y = 54.0;
        caption.text_style.box_enabled = true;
        caption.text_style.box_color = RgbaColor {
            r: 0.20,
            g: 0.20,
            b: 0.22,
            a: 1.0,
        };
        scene.layers[0].items.push(caption);
    }

    // #76 WCAG AAA 監査 → 1-Undo 自動修正
    let before_wcag = ve_core::audit_scene_wcag_aaa(proj.active_scene().unwrap());
    assert!(!before_wcag.overall_aaa_compliant);
    let mut bus = ve_core::CommandBus::default();
    let fix_cmd = ve_core::build_wcag_aaa_autofix_commands(proj.active_scene().unwrap());
    bus.execute(&mut proj, fix_cmd, ve_core::CommandSource::Gui, None)
        .unwrap();
    let after_wcag = ve_core::audit_scene_wcag_aaa(proj.active_scene().unwrap());
    assert!(after_wcag.overall_aaa_compliant);

    // #73 ブランドデザインシステム 1-Undo 適用
    let brand = ve_core::BrandDesignSystem {
        enabled: true,
        brand_name: "GoldenBrand".into(),
        preset: ve_core::BrandPreset::CyberTech,
        tokens: ve_core::BrandTokenSet::for_preset(ve_core::BrandPreset::CyberTech),
        ..Default::default()
    };
    let brand_cmd = ve_core::build_apply_brand_system_command(&proj, &brand);
    bus.execute(&mut proj, brand_cmd, ve_core::CommandSource::Gui, None)
        .unwrap();

    // #76 CVD シミュレーション ON/OFF 視覚差分検証 & 決定論検証
    let t = RationalTime::from_seconds(0.5);
    let mut g1 = RenderGraph::new();
    let f_normal = g1.render_project_scene(&proj, scene_id, t, false).unwrap();

    proj.accessibility.cvd_simulation = ve_core::ColorVisionDeficiency::Deuteranopia;
    proj.accessibility.contrast_heatmap_overlay = true;
    let mut g2 = RenderGraph::new();
    let mut g3 = RenderGraph::new();
    let (f_cvd_1, rep1) = g2
        .render_project_scene_profiled(&proj, scene_id, t, 240, 136, false, 1)
        .unwrap();
    let (f_cvd_2, _) = g3
        .render_project_scene_profiled(&proj, scene_id, t, 240, 136, false, 1)
        .unwrap();
    assert_eq!(f_cvd_1.to_rgba8_srgb(), f_cvd_2.to_rgba8_srgb());
    assert!(
        rep1.pass_breakdown
            .iter()
            .any(|p| p.pass_name == "AccessibilityCvd"),
        "expected AccessibilityCvd pass in {:?}",
        rep1.pass_breakdown
    );

    let ssim_same = ve_render::compute_image_ssim(&f_cvd_1, &f_cvd_2);
    assert!((ssim_same - 1.0).abs() < 1e-6);
    let ssim_diff = ve_render::compute_image_ssim(&f_normal, &f_cvd_1);
    assert!(ssim_diff <= 1.0 && ssim_diff.is_finite());

    // 全 13 本 WGSL Naga 静的検証
    let checks = ve_render::validate_all_builtin_wgsl_shaders();
    assert_eq!(checks.len(), 28);
    assert!(checks.iter().all(|c| c.valid));
}

#[test]
fn golden_v150_gpu_surface_filmstrip_3dgs_and_atmos() {
    let mut proj = Project::new(
        "GoldenV150",
        ProjectSettings {
            width: 320,
            height: 180,
            ..ProjectSettings::default()
        },
    );
    let scene_id = proj.active_scene_id;
    {
        let scene = proj.active_scene_mut().unwrap();
        let mut gs = TimelineItem::new(
            "3DGS Gem",
            RationalTime::from_seconds(0.0),
            RationalTime::from_seconds(4.0),
            ItemKind::GaussianSplat3D {
                config: Box::new(ve_core::GaussianSplat3DConfig::from_preset(
                    ve_core::GaussianSplatPreset::StudioTurntableGem,
                )),
            },
        );
        gs.transform.x = 0.0;
        gs.transform.y = 0.0;
        scene.layers[0].items.push(gs);
    }

    let t = RationalTime::from_seconds(0.6);
    let mut g1 = RenderGraph::new();
    let mut g2 = RenderGraph::new();
    let f1 = g1
        .render_project_scene_scaled(&proj, scene_id, t, 240, 136, false)
        .unwrap();
    let f2 = g2
        .render_project_scene_scaled(&proj, scene_id, t, 240, 136, false)
        .unwrap();
    assert_eq!(f1.to_rgba8_srgb(), f2.to_rgba8_srgb());
    let visible = f1.pixels.iter().filter(|p| p.a > 0.15).count();
    assert!(
        visible > 200,
        "3DGS scene must draw visible pixels: {visible}"
    );

    // GPU Surface Present 決定論出力 & 16 本 WGSL 検証
    let tel = ve_render::benchmark_gpu_surface_present(3840, 2160, &proj.gpu_surface);
    assert_eq!(tel.validated_wgsl_count, 28);
    assert_eq!(tel.dma_bytes_saved_pct, 100.0);

    // 並列フィルムストリップ生成
    let slots =
        ve_render::generate_filmstrip_thumbnails_parallel(&proj, scene_id, &proj.media_pyramid);
    assert_eq!(slots.len(), proj.media_pyramid.thumbs_per_clip);

    // Dolby Atmos ADM BWF 往復検証
    let atmos = ve_core::SpatialAtmosConfig {
        enabled: true,
        ..Default::default()
    };
    let frames = 9_600usize; // 0.2s @ 48kHz
    let tracks: Vec<Vec<f32>> = atmos
        .objects
        .iter()
        .enumerate()
        .map(|(i, _)| {
            let hz = 220.0 + i as f32 * 110.0;
            (0..frames)
                .map(|n| (2.0 * std::f32::consts::PI * hz * n as f32 / 48_000.0).sin() * 0.4)
                .collect()
        })
        .collect();
    let stereo = ve_audio::render_atmos_binaural_preview_stereo(&atmos, &tracks);
    assert!(stereo.iter().any(|s| s.abs() > 0.005));
    let (chs, pcm) = ve_audio::render_atmos_multichannel_adm_pcm(&atmos, &tracks);
    let wav = ve_core::encode_adm_bwf_wav(&atmos, chs, &pcm).unwrap();
    let summary = ve_core::inspect_adm_bwf_wav(&wav).unwrap();
    assert!(summary.valid_riff_wave && summary.has_bext && summary.has_axml && summary.has_chna);
}

#[test]
fn golden_v160_inpaint_deep_slam_and_camera_raw() {
    let mut proj = Project::new(
        "GoldenV160",
        ProjectSettings {
            width: 240,
            height: 136,
            ..ProjectSettings::default()
        },
    );
    let scene_id = proj.active_scene_id;
    let fps = proj.settings.fps;
    {
        let scene = proj.active_scene_mut().unwrap();
        scene.layers[0].items.push(TimelineItem::new(
            "HeroPlate",
            RationalTime::from_seconds(0.0),
            RationalTime::from_seconds(4.0),
            ItemKind::GaussianSplat3D {
                config: Box::new(ve_core::GaussianSplat3DConfig::from_preset(
                    ve_core::GaussianSplatPreset::StudioTurntableGem,
                )),
            },
        ));
        scene.camera_raw = ve_core::CameraRawDevelopConfig {
            enabled: true,
            exposure_ev: 0.35,
            white_balance_kelvin: 6200.0,
            ..Default::default()
        };
        scene.vfx_inpaint_roto2 = ve_core::AiInpaintRoto2Config {
            enabled: true,
            ..Default::default()
        };
        scene.deep_compositing = ve_core::DeepCompositingConfig {
            enabled: true,
            ..Default::default()
        };
        ve_core::solve_slam_6dof_trajectory(18, fps, &mut scene.slam_ar);
    }

    let t = RationalTime::from_seconds(0.4);
    let mut g1 = RenderGraph::new();
    let mut g2 = RenderGraph::new();
    let (f1, rep1) = g1
        .render_project_scene_profiled(&proj, scene_id, t, 240, 136, false, 1)
        .unwrap();
    let (f2, _) = g2
        .render_project_scene_profiled(&proj, scene_id, t, 240, 136, false, 1)
        .unwrap();
    assert_eq!(f1.to_rgba8_srgb(), f2.to_rgba8_srgb());
    for pass in [
        "CameraRawDevelop",
        "InpaintRotoMatte2",
        "DeepCompositing",
        "Slam6DofAr",
    ] {
        assert!(
            rep1.pass_breakdown.iter().any(|p| p.pass_name == pass),
            "expected {pass} in {:?}",
            rep1.pass_breakdown
        );
    }

    // 全 15 本 WGSL 検証
    let checks = ve_render::validate_all_builtin_wgsl_shaders();
    assert_eq!(checks.len(), 28);
    assert!(checks.iter().all(|c| c.valid));
}

#[test]
fn golden_v170_broadcast_live_caption_mesh_and_color_panel() {
    let mut proj = Project::new(
        "GoldenV170",
        ProjectSettings {
            width: 320,
            height: 180,
            ..ProjectSettings::default()
        },
    );
    let scene_id = proj.active_scene_id;
    {
        let scene = proj.active_scene_mut().unwrap();
        scene.layers[0].items.push(TimelineItem::new(
            "StudioPlate",
            RationalTime::from_seconds(0.0),
            RationalTime::from_seconds(6.0),
            ItemKind::Text {
                content: "LIVE BROADCAST STUDIO v17.0".into(),
                font_family: "sans-serif".into(),
                font_size: 28.0,
                color: ve_core::RgbaColor::WHITE,
                animator: Default::default(),
            },
        ));
        scene.broadcast_bus = ve_core::BroadcastBusConfig {
            enabled: true,
            show_broadcast_hud: true,
            ..Default::default()
        };
        scene.live_multilingual_captions = ve_core::LiveMultilingualCaptionConfig {
            enabled: true,
            split_preview_all_streams: true,
            ..Default::default()
        };
        scene.p2p_mesh_collab = ve_core::P2pMeshCollabConfig {
            enabled: true,
            show_peer_cursors: true,
            ..Default::default()
        };
        scene.color_panel_mapping = ve_core::ColorPanelMappingConfig {
            enabled: true,
            led_feedback_enabled: true,
            ..Default::default()
        };
        scene.color_grade = ve_core::SceneColorGrade {
            enabled: true,
            gain: [1.18, 1.0, 0.92],
            ..Default::default()
        };
    }

    let t = RationalTime::from_seconds(1.0);
    let mut g1 = RenderGraph::new();
    let mut g2 = RenderGraph::new();
    let (f1, rep1) = g1
        .render_project_scene_profiled(&proj, scene_id, t, 320, 180, false, 1)
        .unwrap();
    let (f2, _) = g2
        .render_project_scene_profiled(&proj, scene_id, t, 320, 180, false, 1)
        .unwrap();
    assert_eq!(f1.to_rgba8_srgb(), f2.to_rgba8_srgb());
    for pass in [
        "LiveMultilingualCaptions",
        "BroadcastBusHud",
        "P2pMeshPeerCursors",
        "ColorPanelSurfaceHud",
    ] {
        assert!(
            rep1.pass_breakdown.iter().any(|p| p.pass_name == pass),
            "expected {pass} in {:?}",
            rep1.pass_breakdown
        );
    }

    // SMPTE ST 2110 / NDI UYVY422 パック往復決定論確認
    let uyvy = ve_render::pack_linear_frame_to_st2110_uyvy422(&f1);
    assert_eq!(uyvy.len(), (320 / 2) * 180 * 4);
    let unpacked = ve_render::unpack_st2110_uyvy422_to_linear(&uyvy, 320, 180);
    assert_eq!(unpacked.width, 320);
    assert_eq!(unpacked.height, 180);

    // 全 16 本 WGSL 検証
    let checks = ve_render::validate_all_builtin_wgsl_shaders();
    assert_eq!(checks.len(), 28);
    assert!(checks.iter().all(|c| c.valid));
}

#[test]
fn golden_v180_director_world_dcp_and_pq_archive() {
    let mut proj = Project::new(
        "GoldenV180",
        ProjectSettings {
            width: 320,
            height: 180,
            ..ProjectSettings::default()
        },
    );
    let scene_id = proj.active_scene_id;
    {
        let scene = proj.active_scene_mut().unwrap();
        scene.layers[0].items.push(TimelineItem::new(
            "CinemaTitle",
            RationalTime::from_seconds(0.0),
            RationalTime::from_seconds(8.0),
            ItemKind::Text {
                content: "AUTONOMOUS CINEMA OS v18.0".into(),
                font_family: "sans-serif".into(),
                font_size: 24.0,
                color: ve_core::RgbaColor::WHITE,
                animator: Default::default(),
            },
        ));
        scene.procedural_world = ve_core::parse_world_prompt_to_config(
            "cyberpunk neon city thunderstorm crowd",
            &ve_core::ProceduralWorldConfig::default(),
        );
        scene.autonomous_director = ve_core::AutonomousDirectorConfig {
            enabled: true,
            show_director_hud: true,
            ..Default::default()
        };
        scene.cinema_mastering = ve_core::CinemaMasteringPackageConfig {
            enabled: true,
            xyz_d65_12bit_enabled: true,
            show_dcp_scope_hud: true,
            ..Default::default()
        };
        scene.pq_archive = ve_core::PqArchiveConfig {
            enabled: true,
            last_verified_ok: true,
            ..Default::default()
        };
    }

    let t = RationalTime::from_seconds(1.2);
    let mut g1 = RenderGraph::new();
    let mut g2 = RenderGraph::new();
    let (f1, rep1) = g1
        .render_project_scene_profiled(&proj, scene_id, t, 320, 180, false, 1)
        .unwrap();
    let (f2, _) = g2
        .render_project_scene_profiled(&proj, scene_id, t, 320, 180, false, 1)
        .unwrap();
    assert_eq!(f1.to_rgba8_srgb(), f2.to_rgba8_srgb());
    for pass in [
        "ProceduralWorld3D",
        "AutonomousDirectorHud",
        "DcpImfMastering",
        "PqArchiveSealHud",
    ] {
        assert!(
            rep1.pass_breakdown.iter().any(|p| p.pass_name == pass),
            "expected {pass} in {:?}",
            rep1.pass_breakdown
        );
    }

    // DCI XYZ D65 12-bit 往復確認
    let xyz12 = ve_render::encode_linear_image_to_dcp_xyz12(&f1);
    assert_eq!(xyz12.len(), 320 * 180);
    let back = ve_render::decode_dcp_xyz12_to_linear_image(&xyz12, 320, 180);
    assert_eq!(back.width, 320);

    // 全 17 本 WGSL 検証
    let checks = ve_render::validate_all_builtin_wgsl_shaders();
    assert_eq!(checks.len(), 28);
    assert!(checks.iter().all(|c| c.valid));
}

#[test]
fn golden_v190_optical_flow_icvfx_foley_and_zk_provenance() {
    let mut proj = Project::new(
        "GoldenV190",
        ProjectSettings {
            width: 320,
            height: 180,
            ..ProjectSettings::default()
        },
    );
    let scene_id = proj.active_scene_id;
    let mut bus = ve_core::CommandBus::new();

    // 背景シェイプを追加して Optical Flow / ICVFX / Foley / ZK Provenance をすべて有効化
    {
        let scene = proj.active_scene_mut().unwrap();
        scene.layers[0].items.push(TimelineItem::new(
            "HeroStage",
            RationalTime::from_seconds(0.0),
            RationalTime::from_seconds(4.0),
            ItemKind::Shape {
                shape: ShapeKind::Rectangle,
                width: 240.0,
                height: 120.0,
                color: RgbaColor {
                    r: 0.25,
                    g: 0.55,
                    b: 0.92,
                    a: 1.0,
                },
            },
        ));
    }

    let flow_cfg = ve_core::OpticalFlowV2Config {
        enabled: true,
        target_fps: 240.0,
        ..Default::default()
    };
    let icvfx_cfg = ve_core::VirtualProdIcvfxConfig {
        enabled: true,
        ..Default::default()
    };
    let mut foley_cfg = ve_core::ProceduralFoleyConfig {
        enabled: true,
        ..Default::default()
    };
    ve_core::plan_foley_cues_for_duration(&mut foley_cfg, 4.0);
    let mut zk_cfg = ve_core::ZkProvenanceConfig {
        enabled: true,
        ..Default::default()
    };
    let proof = ve_core::build_zk_provenance_merkle_proof(&zk_cfg, 1);
    assert!(ve_core::verify_zk_provenance_proof(
        &proof,
        &proof.merkle_root_hex
    ));
    zk_cfg.last_merkle_root_hex = proof.merkle_root_hex.clone();
    zk_cfg.last_verified_ok = true;

    for cmd in [
        ve_core::EditCommand::SetOpticalFlowV2 {
            optical_flow_v2: flow_cfg,
        },
        ve_core::EditCommand::SetVirtualProdIcvfx {
            virtual_prod_icvfx: icvfx_cfg,
        },
        ve_core::EditCommand::SetProceduralFoley {
            procedural_foley: foley_cfg.clone(),
        },
        ve_core::EditCommand::SetZkProvenance {
            zk_provenance: zk_cfg,
        },
    ] {
        bus.execute(&mut proj, cmd, ve_core::CommandSource::Gui, None)
            .unwrap();
    }

    let t = RationalTime::from_seconds(0.75);
    let mut g1 = RenderGraph::new();
    let mut g2 = RenderGraph::new();
    let (f1, rep1) = g1
        .render_project_scene_profiled(&proj, scene_id, t, 320, 180, false, 1)
        .unwrap();
    let (f2, _) = g2
        .render_project_scene_profiled(&proj, scene_id, t, 320, 180, false, 1)
        .unwrap();
    assert_eq!(f1.to_rgba8_srgb(), f2.to_rgba8_srgb());
    for pass in [
        "OpticalFlowV2",
        "VirtualProdIcvfx",
        "ProceduralFoleyHud",
        "ZkProvenanceBadge",
    ] {
        assert!(
            rep1.pass_breakdown.iter().any(|p| p.pass_name == pass),
            "expected {pass} in {:?}",
            rep1.pass_breakdown
        );
    }

    // 48kHz Foley 決定論 PCM 確認
    let (l, r, summary) = ve_core::synthesize_procedural_foley_stereo_pcm(&foley_cfg, 1.0);
    assert_eq!(l.len(), 48_000);
    assert_eq!(r.len(), 48_000);
    assert!(summary.peak_dbfs > -40.0);

    // 全 18 本 WGSL 検証
    let checks = ve_render::validate_all_builtin_wgsl_shaders();
    assert_eq!(checks.len(), 28);
    assert!(checks.iter().all(|c| c.valid));
}

#[test]
fn golden_v200_relight_4dgs_acoustic_and_qa_autopilot() {
    let mut proj = Project::new(
        "GoldenV200",
        ProjectSettings {
            width: 320,
            height: 180,
            ..ProjectSettings::default()
        },
    );
    let scene_id = proj.active_scene_id;
    let mut bus = ve_core::CommandBus::new();

    {
        let scene = proj.active_scene_mut().unwrap();
        scene.layers[0].items.push(TimelineItem::new(
            "PortraitSubject",
            RationalTime::from_seconds(0.0),
            RationalTime::from_seconds(4.0),
            ItemKind::Shape {
                shape: ShapeKind::Ellipse,
                width: 140.0,
                height: 140.0,
                color: RgbaColor {
                    r: 0.78,
                    g: 0.54,
                    b: 0.42,
                    a: 1.0,
                },
            },
        ));
    }

    let relight = ve_core::NeuralRelightConfig {
        enabled: true,
        preset: ve_core::RelightPreset::CyberpunkDualRim,
        lamps: ve_core::lamps_for_relight_preset(ve_core::RelightPreset::CyberpunkDualRim),
        ..Default::default()
    };
    let dgs = ve_core::Volumetric4DgsConfig {
        enabled: true,
        deform_mode: ve_core::FourDgsDeformMode::WaveRipple,
        ..Default::default()
    };
    let room = ve_core::AcousticRayRoomConfig {
        enabled: true,
        ..Default::default()
    };
    let qa_report = ve_core::run_multiscene_qa_autopilot(
        &proj,
        &ve_core::QaAutopilotConfig::default(),
        &[0.3, 0.35, 0.38, 0.4],
        -1.5,
        12.0,
    );
    assert!(qa_report.pse_bt1702_pass);
    assert!(qa_report.true_peak_pass);
    let qa_cfg = ve_core::QaAutopilotConfig {
        enabled: true,
        last_pass_score: qa_report.overall_score,
        last_issue_count: qa_report.findings.len() as u32,
        ..Default::default()
    };

    for cmd in [
        ve_core::EditCommand::SetNeuralRelight {
            neural_relight: relight,
        },
        ve_core::EditCommand::SetVolumetric4Dgs {
            volumetric_4dgs: dgs,
        },
        ve_core::EditCommand::SetAcousticRayRoom {
            acoustic_ray_room: room.clone(),
        },
        ve_core::EditCommand::SetQaAutopilot {
            qa_autopilot: qa_cfg,
        },
    ] {
        bus.execute(&mut proj, cmd, ve_core::CommandSource::Gui, None)
            .unwrap();
    }

    let t = RationalTime::from_seconds(0.5);
    let mut g1 = RenderGraph::new();
    let mut g2 = RenderGraph::new();
    let (f1, rep1) = g1
        .render_project_scene_profiled(&proj, scene_id, t, 320, 180, false, 1)
        .unwrap();
    let (f2, _) = g2
        .render_project_scene_profiled(&proj, scene_id, t, 320, 180, false, 1)
        .unwrap();
    assert_eq!(f1.to_rgba8_srgb(), f2.to_rgba8_srgb());
    for pass in [
        "NeuralRelight",
        "Volumetric4Dgs",
        "AcousticRayHud",
        "QaAutopilotHud",
    ] {
        assert!(
            rep1.pass_breakdown.iter().any(|p| p.pass_name == pass),
            "expected {pass} in {:?}",
            rep1.pass_breakdown
        );
    }

    let (ir_l, ir_r, ir_rep) = ve_core::synthesize_room_raytraced_stereo_ir(&room);
    assert_eq!(ir_l.len(), ir_rep.ir_samples_per_ch);
    assert_eq!(ir_r.len(), ir_rep.ir_samples_per_ch);
    assert!(ir_rep.rt60_sabine_sec > 0.2);

    let checks = ve_render::validate_all_builtin_wgsl_shaders();
    assert_eq!(checks.len(), 28);
    assert!(checks.iter().all(|c| c.valid));
}

#[test]
fn golden_v210_lan_fabric_ar_live_dmx_and_pro_qc_scopes() {
    let mut proj = Project::new(
        "GoldenV210",
        ProjectSettings {
            width: 320,
            height: 180,
            ..ProjectSettings::default()
        },
    );
    let scene_id = proj.active_scene_id;
    let mut bus = ve_core::CommandBus::new();

    {
        let scene = proj.active_scene_mut().unwrap();
        scene.layers[0].items.push(TimelineItem::new(
            "HostPresenter",
            RationalTime::from_seconds(0.0),
            RationalTime::from_seconds(4.0),
            ItemKind::Shape {
                shape: ShapeKind::Ellipse,
                width: 130.0,
                height: 150.0,
                color: RgbaColor {
                    r: 0.84,
                    g: 0.58,
                    b: 0.46,
                    a: 1.0,
                },
            },
        ));
    }

    let mut fabric = ve_core::LanRenderFabricConfig {
        enabled: true,
        tile_cols: 4,
        tile_rows: 2,
        ..Default::default()
    };
    fabric.nodes[1].status = ve_core::LanFabricNodeStatus::Offline;
    fabric.nodes[1].last_heartbeat_ms = 0;

    let ar = ve_core::ArLiveStudioConfig {
        enabled: true,
        theme: ve_core::VirtualSetTheme::CyberEsportsArena,
        show_matte_pip: true,
        ..Default::default()
    };
    let dmx = ve_core::StageLightingSyncConfig {
        enabled: true,
        beat_bpm: 128.0,
        ..Default::default()
    };
    let qc = ve_core::ProQcScopeConfig {
        enabled: true,
        target_gamut: ve_core::GamutStandard::DciP3,
        ..Default::default()
    };

    for cmd in [
        ve_core::EditCommand::SetLanRenderFabric {
            lan_render_fabric: fabric.clone(),
        },
        ve_core::EditCommand::SetArLiveStudio { ar_live_studio: ar },
        ve_core::EditCommand::SetStageLightingSync {
            stage_lighting_sync: dmx.clone(),
        },
        ve_core::EditCommand::SetProQcScopes { pro_qc_scopes: qc },
    ] {
        bus.execute(&mut proj, cmd, ve_core::CommandSource::Gui, None)
            .unwrap();
    }

    let t = RationalTime::from_seconds(1.25);
    let mut g1 = RenderGraph::new();
    let mut g2 = RenderGraph::new();
    let (f1, rep1) = g1
        .render_project_scene_profiled(&proj, scene_id, t, 320, 180, false, 1)
        .unwrap();
    let (f2, _) = g2
        .render_project_scene_profiled(&proj, scene_id, t, 320, 180, false, 1)
        .unwrap();
    assert_eq!(f1.to_rgba8_srgb(), f2.to_rgba8_srgb());
    for pass in [
        "ArLiveStudio",
        "LanRenderFabricHud",
        "StageDmxLtcHud",
        "ProQcScopesHud",
    ] {
        assert!(
            rep1.pass_breakdown.iter().any(|p| p.pass_name == pass),
            "expected {pass} in {:?}",
            rep1.pass_breakdown
        );
    }

    let plan = ve_core::schedule_lan_render_tiles(&fabric, 3840, 2160, 2_000, 12);
    assert!(plan.sha256_verified);
    assert!(plan.reassigned_tiles >= 1);

    let dmx_frame = ve_core::generate_dmx_artnet_and_osc_frame(&dmx, 1.25, [0.8, 0.5, 0.3], 3);
    assert_eq!(dmx_frame.artnet_packet_bytes.len(), 530);

    let checks = ve_render::validate_all_builtin_wgsl_shaders();
    assert_eq!(checks.len(), 28);
    assert!(checks.iter().all(|c| c.valid));
}

#[test]
fn golden_v220_openusd_bible_vepatch_and_studio_os_complete() {
    let mut proj = Project::new(
        "GoldenV220Complete",
        ProjectSettings {
            width: 320,
            height: 180,
            ..ProjectSettings::default()
        },
    );
    let scene_id = proj.active_scene_id;
    let mut bus = ve_core::CommandBus::new();

    {
        let scene = proj.active_scene_mut().unwrap();
        scene.target_lufs = Some(-14.0);
        scene.layers[0].items.push(TimelineItem::new(
            "StudioCompleteTitle",
            RationalTime::from_seconds(0.0),
            RationalTime::from_seconds(4.0),
            ItemKind::Shape {
                shape: ShapeKind::Rectangle,
                width: 180.0,
                height: 90.0,
                color: RgbaColor {
                    r: 0.22,
                    g: 0.45,
                    b: 0.85,
                    a: 1.0,
                },
            },
        ));
    }

    let usd = ve_core::OpenUsdStageConfig {
        enabled: true,
        ..Default::default()
    };
    let bible = ve_core::SeriesBibleConfig {
        enabled: true,
        episode_number: 1,
        ..Default::default()
    };
    let vepatch = ve_core::VepatchCollabConfig {
        enabled: true,
        ..Default::default()
    };
    let diag = ve_core::StudioOsDiagnosticConfig {
        enabled: true,
        ..Default::default()
    };

    for cmd in [
        ve_core::EditCommand::SetOpenUsdStage {
            openusd_stage: usd.clone(),
        },
        ve_core::EditCommand::SetSeriesBible {
            series_bible: bible.clone(),
        },
        ve_core::EditCommand::SetVepatchCollab {
            vepatch_collab: vepatch.clone(),
        },
        ve_core::EditCommand::SetStudioOsDiagnostic {
            studio_os_diagnostic: diag.clone(),
        },
    ] {
        bus.execute(&mut proj, cmd, ve_core::CommandSource::Gui, None)
            .unwrap();
    }

    let t = RationalTime::from_seconds(1.0);
    let mut g1 = RenderGraph::new();
    let mut g2 = RenderGraph::new();
    let (f1, rep1) = g1
        .render_project_scene_profiled(&proj, scene_id, t, 320, 180, false, 1)
        .unwrap();
    let (f2, _) = g2
        .render_project_scene_profiled(&proj, scene_id, t, 320, 180, false, 1)
        .unwrap();
    assert_eq!(f1.to_rgba8_srgb(), f2.to_rgba8_srgb());
    for pass in [
        "OpenUsdStageWireframe",
        "SeriesBibleHud",
        "VepatchMergeHud",
        "StudioOsHealthConsoleHud",
    ] {
        assert!(
            rep1.pass_breakdown.iter().any(|p| p.pass_name == pass),
            "expected {pass} in {:?}",
            rep1.pass_breakdown
        );
    }

    let (_usda, usd_rep) = ve_core::verify_openusd_usda_roundtrip(&usd);
    assert!(usd_rep.roundtrip_exact);

    let bible_rep = ve_core::audit_project_against_series_bible(&proj, &bible);
    assert!(bible_rep.passed);

    let (patch, _) = ve_core::build_vepatch_binary(b"hello-world-v21", b"hello-world-v22-complete");
    assert_eq!(
        ve_core::apply_vepatch_binary(b"hello-world-v21", &patch).unwrap(),
        b"hello-world-v22-complete"
    );

    let checks = ve_render::validate_all_builtin_wgsl_shaders();
    assert_eq!(checks.len(), 28);
    assert!(checks.iter().all(|c| c.valid));
}

#[test]
fn golden_v230_spatial_aces20_stem_mixer_and_film_print_lab() {
    let mut proj = Project::new("GoldenV230", ProjectSettings::default());
    let scene_id = proj.active_scene_id;
    let mut bus = ve_core::CommandBus::new();

    if let Some(sc) = proj.active_scene_mut() {
        sc.width = 320;
        sc.height = 180;
        let rect = TimelineItem::new(
            "HeroNeonCard",
            RationalTime::from_seconds(0.0),
            RationalTime::from_seconds(4.0),
            ItemKind::Shape {
                shape: ShapeKind::Rectangle,
                width: 140.0,
                height: 84.0,
                color: RgbaColor {
                    r: 1.25,
                    g: 0.72,
                    b: 0.35,
                    a: 1.0,
                },
            },
        );
        sc.layers[0].items.push(rect);
    }

    let spatial = ve_core::SpatialStereoMvHevcConfig {
        enabled: true,
        layout: ve_core::StereoProjectionLayout::AnaglyphRedCyan,
        ..Default::default()
    };
    let aces20 = ve_core::Aces20ColorConfig {
        enabled: true,
        output_device: ve_core::Aces20OutputDevice::HdrPq1000nit,
        ..Default::default()
    };
    let stems = ve_core::MusicStemMixerConfig {
        enabled: true,
        preset: ve_core::StemRemixPreset::DrumAndBassBoost,
        vocals_gain: 0.75,
        drums_gain: 1.35,
        bass_gain: 1.30,
        other_gain: 0.85,
        ..Default::default()
    };
    let film = ve_core::FilmPrintLabConfig {
        enabled: true,
        stock: ve_core::FilmStockEmulation::Kodak5219_500T,
        ..Default::default()
    };

    for cmd in [
        ve_core::EditCommand::SetSpatialVideoStereo {
            spatial_video_stereo: spatial.clone(),
        },
        ve_core::EditCommand::SetAces20Ocio {
            aces20_ocio: aces20.clone(),
        },
        ve_core::EditCommand::SetMusicStemMixer {
            music_stem_mixer: stems.clone(),
        },
        ve_core::EditCommand::SetFilmPrintLab {
            film_print_lab: film.clone(),
        },
    ] {
        bus.execute(&mut proj, cmd, ve_core::CommandSource::Mcp, None)
            .expect("v23.0 command must execute cleanly");
    }

    let mut graph = RenderGraph::new();
    let t = RationalTime::from_seconds(1.0);
    let (img1, rep1) = graph
        .render_project_scene_profiled(&proj, scene_id, t, 320, 180, false, 1)
        .expect("v23.0 render pass 1");
    let (img2, _rep2) = graph
        .render_project_scene_profiled(&proj, scene_id, t, 320, 180, false, 1)
        .expect("v23.0 render pass 2");

    assert_eq!(
        img1.pixels, img2.pixels,
        "v23.0 render must be bit-for-bit deterministic"
    );
    for pass in [
        "Aces20OcioDrt",
        "FilmPrintLab",
        "SpatialVideoStereo",
        "MusicStemMixerHud",
    ] {
        assert!(
            rep1.pass_breakdown.iter().any(|p| p.pass_name == pass),
            "expected {pass} in {:?}",
            rep1.pass_breakdown
        );
    }

    let spatial_rep = ve_core::analyze_spatial_video_comfort_zone(&spatial, 320, 180);
    assert!(spatial_rep.mv_hevc_metadata_json.contains("MV-HEVC-Stereo"));

    let ocio_rep = ve_core::verify_ocio_v2_roundtrip(&aces20);
    assert!(ocio_rep.roundtrip_exact);

    let film_rep = ve_core::compute_film_lab_frame_metrics(&film, 30);
    assert_eq!(film_rep.gauge_mm, 35);

    let checks = ve_render::validate_all_builtin_wgsl_shaders();
    assert_eq!(checks.len(), 28);
    assert!(checks.iter().all(|c| c.valid));
}

#[test]
fn golden_v240_alembic_multiview_typo_physics_and_broadcast_ttml() {
    let mut proj = Project::new("GoldenV240", ProjectSettings::default());
    let scene_id = proj.active_scene_id;
    let mut bus = ve_core::CommandBus::new();

    if let Some(sc) = proj.active_scene_mut() {
        sc.width = 320;
        sc.height = 180;
        let rect = TimelineItem::new(
            "StageCard",
            RationalTime::from_seconds(0.0),
            RationalTime::from_seconds(4.0),
            ItemKind::Shape {
                shape: ShapeKind::Rectangle,
                width: 140.0,
                height: 84.0,
                color: RgbaColor {
                    r: 0.35,
                    g: 0.65,
                    b: 0.92,
                    a: 1.0,
                },
            },
        );
        sc.layers[0].items.push(rect);
    }

    let abc = ve_core::AlembicFbxConfig {
        enabled: true,
        format: ve_core::Interchange3DFormat::FbxAscii74,
        ..Default::default()
    };
    let mv = ve_core::MultiviewWallConfig {
        enabled: true,
        layout: ve_core::MultiviewGridLayout::Quad2x2,
        program_tile_idx: 0,
        preview_tile_idx: 1,
        ..Default::default()
    };
    let typo = ve_core::TypographyPhysicsConfig {
        enabled: true,
        mode: ve_core::TypographyPhysicsMode::HelixMorph3D,
        text: "V24 STUDIO".into(),
        ..Default::default()
    };
    let sub = ve_core::BroadcastSubtitleConfig {
        enabled: true,
        standard: ve_core::BroadcastSubtitleStandard::Imsc11Text,
        ..Default::default()
    };

    for cmd in [
        ve_core::EditCommand::SetAlembicFbxInterchange {
            alembic_fbx_interchange: abc.clone(),
        },
        ve_core::EditCommand::SetMultiviewWall {
            multiview_wall: mv.clone(),
        },
        ve_core::EditCommand::SetTypographyPhysics {
            typography_physics: typo.clone(),
        },
        ve_core::EditCommand::SetBroadcastSubtitles {
            broadcast_subtitles: sub.clone(),
        },
    ] {
        bus.execute(&mut proj, cmd, ve_core::CommandSource::Mcp, None)
            .expect("v24.0 command must execute cleanly");
    }

    let mut graph = RenderGraph::new();
    let t = RationalTime::from_seconds(1.0);
    let (img1, rep1) = graph
        .render_project_scene_profiled(&proj, scene_id, t, 320, 180, false, 1)
        .expect("v24.0 render pass 1");
    let (img2, _rep2) = graph
        .render_project_scene_profiled(&proj, scene_id, t, 320, 180, false, 1)
        .expect("v24.0 render pass 2");

    assert_eq!(
        img1.pixels, img2.pixels,
        "v24.0 render must be bit-for-bit deterministic"
    );
    for pass in [
        "AlembicFbxWireframe",
        "TypographyPhysics",
        "BroadcastSubtitleHud",
        "MultiviewWall",
    ] {
        assert!(
            rep1.pass_breakdown.iter().any(|p| p.pass_name == pass),
            "expected {pass} in {:?}",
            rep1.pass_breakdown
        );
    }

    let (_ascii, abc_rep) = ve_core::verify_interchange_3d_roundtrip(&abc);
    assert!(abc_rep.roundtrip_exact);

    let mv_rep = ve_core::evaluate_multiview_wall_layout(&mv, 320, 180);
    assert_eq!(mv_rep.active_tile_count, 4);

    let (_xml, sub_rep) = ve_core::verify_broadcast_subtitle_roundtrip(&sub);
    assert!(sub_rep.roundtrip_exact);

    let checks = ve_render::validate_all_builtin_wgsl_shaders();
    assert_eq!(checks.len(), 28);
    assert!(checks.iter().all(|c| c.valid));
}

#[test]
fn golden_v250_colorchecker_rolling_surface_and_multiregion() {
    let mut proj = Project::new("GoldenV250", ProjectSettings::default());
    let scene_id = proj.active_scene_id;
    let mut bus = ve_core::CommandBus::new();

    if let Some(sc) = proj.active_scene_mut() {
        sc.width = 320;
        sc.height = 180;
        let rect = TimelineItem::new(
            "CameraBCard",
            RationalTime::from_seconds(0.0),
            RationalTime::from_seconds(4.0),
            ItemKind::Shape {
                shape: ShapeKind::Rectangle,
                width: 148.0,
                height: 88.0,
                color: RgbaColor {
                    r: 0.42,
                    g: 0.72,
                    b: 0.56,
                    a: 1.0,
                },
            },
        );
        sc.layers[0].items.push(rect);
    }

    let refs = ve_core::colorchecker_24_reference_linear();
    let observed: Vec<[f32; 3]> = refs
        .iter()
        .map(|p| {
            [
                (p[0] * 0.85 + p[1] * 0.06).clamp(0.0, 1.0),
                (p[1] * 1.12).clamp(0.0, 1.0),
                (p[2] * 0.78).clamp(0.0, 1.0),
            ]
        })
        .collect();
    let mut ccm_cfg = ve_core::ColorCheckerMatchConfig {
        enabled: true,
        export_lut_size: 9,
        ..Default::default()
    };
    let (ccm_rep, cube) = ve_core::solve_colorchecker_3x3_ccm(&observed, &ccm_cfg);
    ccm_cfg.ccm_3x3 = ccm_rep.ccm_3x3;
    assert!(ccm_rep.delta_e_after < ccm_rep.delta_e_before * 0.25);
    assert!(cube.contains("LUT_3D_SIZE 9"));

    let rs_cfg = ve_core::RollingShutterBreathingConfig {
        enabled: true,
        readout_time_ms: 15.0,
        pan_velocity_deg_per_sec: 55.0,
        focus_breathing_scale_delta: 0.04,
        ..Default::default()
    };
    let cs_cfg = ve_core::ControlSurfaceV3Config {
        enabled: true,
        protocol: ve_core::ControlSurfaceProtocol::Midi20Ump,
        ..Default::default()
    };
    let loc_cfg = ve_core::MultiRegionLocalizeConfig {
        enabled: true,
        ..Default::default()
    };

    for cmd in [
        ve_core::EditCommand::SetColorCheckerMatch {
            colorchecker_match: ccm_cfg.clone(),
        },
        ve_core::EditCommand::SetRollingShutterFix {
            rolling_shutter_fix: rs_cfg.clone(),
        },
        ve_core::EditCommand::SetControlSurfaceV3 {
            control_surface_v3: cs_cfg.clone(),
        },
        ve_core::EditCommand::SetMultiRegionLocalize {
            multi_region_localize: loc_cfg.clone(),
        },
    ] {
        bus.execute(&mut proj, cmd, ve_core::CommandSource::Mcp, None)
            .expect("v25.0 command must execute cleanly");
    }

    let mut graph = RenderGraph::new();
    let t = RationalTime::from_seconds(1.0);
    let (img1, rep1) = graph
        .render_project_scene_profiled(&proj, scene_id, t, 320, 180, false, 1)
        .expect("v25.0 render pass 1");
    let (img2, _rep2) = graph
        .render_project_scene_profiled(&proj, scene_id, t, 320, 180, false, 1)
        .expect("v25.0 render pass 2");

    assert_eq!(
        img1.pixels, img2.pixels,
        "v25.0 render must be bit-for-bit deterministic"
    );
    for pass in [
        "RollingShutterBreathing",
        "ColorCheckerCcm",
        "ControlSurfaceV3Hud",
        "MultiRegionLocalizeHud",
    ] {
        assert!(
            rep1.pass_breakdown.iter().any(|p| p.pass_name == pass),
            "expected {pass} in {:?}",
            rep1.pass_breakdown
        );
    }

    let rs_rep = ve_core::analyze_rolling_shutter_and_breathing(&rs_cfg, 320, 180);
    assert!(rs_rep.max_skew_px.abs() > 1.0);

    let cs_rep = ve_core::evaluate_control_surface_automation(&cs_cfg);
    assert_eq!(cs_rep.channel_count, 8);
    assert_eq!(cs_rep.packet_bytes_total, 64);

    let loc_rep = ve_core::plan_multi_region_localization_packages(&loc_cfg);
    assert_eq!(loc_rep.region_count, 4);
    assert!(loc_rep.all_within_natural_stretch);

    let checks = ve_render::validate_all_builtin_wgsl_shaders();
    assert_eq!(checks.len(), 28);
    assert!(checks.iter().all(|c| c.valid));
}

#[test]
fn golden_v260_playout_scte35_ltfs_wgsl24_and_studio_os_ultra_certified() {
    let mut proj = Project::new("GoldenV260UltraCertified", ProjectSettings::default());
    let scene_id = proj.active_scene_id;
    let mut bus = ve_core::CommandBus::new();

    if let Some(sc) = proj.active_scene_mut() {
        sc.width = 320;
        sc.height = 180;
        let rect = TimelineItem::new(
            "BroadcastMasterCard",
            RationalTime::from_seconds(0.0),
            RationalTime::from_seconds(4.0),
            ItemKind::Shape {
                shape: ShapeKind::Rectangle,
                width: 160.0,
                height: 92.0,
                color: RgbaColor {
                    r: 0.25,
                    g: 0.58,
                    b: 0.88,
                    a: 1.0,
                },
            },
        );
        sc.layers[0].items.push(rect);
    }

    let playout = ve_core::LivePlayoutConfig {
        enabled: true,
        failover_active: false,
        ..Default::default()
    };
    let vault = ve_core::LtoLtfsVaultConfig {
        enabled: true,
        ..Default::default()
    };
    let bench = ve_core::WgslBenchmarkSuiteConfig {
        enabled: true,
        ..Default::default()
    };
    let cert = ve_core::StudioOsV26CertifiedConfig {
        enabled: true,
        ..Default::default()
    };

    for cmd in [
        ve_core::EditCommand::SetLivePlayout {
            live_playout: playout.clone(),
        },
        ve_core::EditCommand::SetLtoLtfsVault {
            lto_ltfs_vault: vault.clone(),
        },
        ve_core::EditCommand::SetWgslBenchSuite {
            wgsl_bench_suite: bench.clone(),
        },
        ve_core::EditCommand::SetStudioOsV26Certified {
            studio_os_v26_certified: cert.clone(),
        },
    ] {
        bus.execute(&mut proj, cmd, ve_core::CommandSource::Mcp, None)
            .expect("v26.0 command must execute cleanly");
    }

    let mut graph = RenderGraph::new();
    let t = RationalTime::from_seconds(1.0);
    let (img1, rep1) = graph
        .render_project_scene_profiled(&proj, scene_id, t, 320, 180, false, 1)
        .expect("v26.0 render pass 1");
    let (img2, _rep2) = graph
        .render_project_scene_profiled(&proj, scene_id, t, 320, 180, false, 1)
        .expect("v26.0 render pass 2");

    assert_eq!(
        img1.pixels, img2.pixels,
        "v26.0 render must be bit-for-bit deterministic"
    );
    for pass in [
        "LivePlayoutScte35",
        "LtfsVaultHud",
        "WgslBenchHud",
        "StudioOsV26CertifiedHud",
    ] {
        assert!(
            rep1.pass_breakdown.iter().any(|p| p.pass_name == pass),
            "expected {pass} in {:?}",
            rep1.pass_breakdown
        );
    }

    let playout_rep = ve_core::evaluate_playout_automation_schedule(&playout);
    assert!(playout_rep.all_crc32_verified);

    let (_xml, vault_rep) = ve_core::verify_ltfs_vault_archive_roundtrip(&vault);
    assert!(vault_rep.ustar_headers_valid);

    let checks = ve_render::validate_all_builtin_wgsl_shaders();
    assert_eq!(checks.len(), 28);
    assert!(checks.iter().all(|c| c.valid));

    let tuples: Vec<(&str, &str, bool)> = checks
        .iter()
        .map(|c| (c.name, c.milestone, c.valid))
        .collect();
    let bench_rep = ve_core::evaluate_wgsl_pipeline_micro_benchmark(&bench, &tuples);
    assert_eq!(bench_rep.valid_shaders, 28);
    assert!(bench_rep.meets_realtime_budget);

    let cert_rep = ve_core::evaluate_studio_os_v26_certification(&cert, 124, 168, 26, 28);
    assert!(cert_rep.certified_ultra_pass);
    assert_eq!(cert_rep.roadmap_completed, "124/124");
}

#[test]
fn golden_v270_lens_mastering_lipsync_and_interactive_chapters() {
    use ve_core::{
        AnamorphicDesqueeze, AutoLipSyncConfig, CommandBus, CommandSource, EditCommand,
        InteractiveChapterConfig, ItemKind, LensCalibrationPreset, LensDistortionConfig,
        MasteringDynamicsConfig, Project, ProjectSettings, RationalTime, RgbaColor, ShapeKind,
        TextAnimator, TimelineItem, TimelineMarker, Transform2D,
    };

    let mut project = Project::new("V270Golden", ProjectSettings::default());
    let mut bus = CommandBus::default();
    let scene_id = project.scenes[0].id;
    project.scenes[0].width = 160;
    project.scenes[0].height = 96;
    project.scenes[0]
        .markers
        .push(TimelineMarker::new(RationalTime::ZERO, "Intro"));
    project.scenes[0].markers.push(TimelineMarker::new(
        RationalTime::from_seconds(1.5),
        "Feature Demo",
    ));

    let mut bg = TimelineItem::new(
        "BG",
        RationalTime::ZERO,
        RationalTime::from_seconds(4.0),
        ItemKind::Shape {
            shape: ShapeKind::Rectangle,
            width: 140.0,
            height: 76.0,
            color: RgbaColor {
                r: 0.16,
                g: 0.34,
                b: 0.62,
                a: 1.0,
            },
        },
    );
    bg.transform = Transform2D {
        x: 10.0,
        y: 10.0,
        ..Default::default()
    };
    project.scenes[0].layers[0].items.push(bg);
    project.scenes[0].layers[1].items.push(TimelineItem::new(
        "Dialogue",
        RationalTime::ZERO,
        RationalTime::from_seconds(3.0),
        ItemKind::Text {
            content: "あいうえお Cinema".to_string(),
            font_family: "sans-serif".to_string(),
            font_size: 20.0,
            color: RgbaColor::WHITE,
            animator: TextAnimator::default(),
        },
    ));

    let mut lens = LensDistortionConfig {
        enabled: true,
        desqueeze: AnamorphicDesqueeze::Anamorphic150x,
        show_calibration_grid: true,
        ..Default::default()
    };
    LensCalibrationPreset::AnamorphicCinema.apply_to(&mut lens);
    let mast = MasteringDynamicsConfig {
        enabled: true,
        show_meter_hud: true,
        ..Default::default()
    };
    let lip = AutoLipSyncConfig {
        enabled: true,
        show_viseme_hud: true,
        ..Default::default()
    };
    let chap = InteractiveChapterConfig {
        enabled: true,
        show_chapter_hud: true,
        ..Default::default()
    };

    for cmd in [
        EditCommand::SetLensDistortion {
            lens_distortion: lens.clone(),
        },
        EditCommand::SetMasteringDynamics {
            mastering_dynamics: mast.clone(),
        },
        EditCommand::SetAutoLipSync {
            auto_lipsync: lip.clone(),
        },
        EditCommand::SetInteractiveChapters {
            interactive_chapters: chap.clone(),
        },
    ] {
        bus.execute(&mut project, cmd, CommandSource::Mcp, None)
            .expect("v27.0 command must execute");
    }

    let mut rg = RenderGraph::new();
    let t = RationalTime::from_seconds(2.0);
    let (img1, rep1) = rg
        .render_project_scene_profiled(&project, scene_id, t, 160, 96, false, 1)
        .expect("v27.0 render pass 1");
    let (img2, _) = rg
        .render_project_scene_profiled(&project, scene_id, t, 160, 96, false, 1)
        .expect("v27.0 render pass 2");
    assert_eq!(
        img1.pixels, img2.pixels,
        "v27.0 render must be bit-for-bit deterministic"
    );
    for pass in [
        "LensDistortionV270",
        "MasteringDynamicsHud",
        "AutoLipSyncVisemeHud",
        "InteractiveChapterHud",
    ] {
        assert!(
            rep1.pass_breakdown.iter().any(|p| p.pass_name == pass),
            "expected {pass} in {:?}",
            rep1.pass_breakdown
        );
    }

    let cal = ve_core::evaluate_lens_calibration_roundtrip(&lens, 1920, 1080);
    assert!(cal.roundtrip_subpixel_pass);

    let probe = ve_core::synthesize_mastering_probe_signal(48_000, 0.25);
    let (_, mrep) = ve_core::process_multiband_and_true_peak_limiter(&probe, 48_000, &mast);
    assert!(mrep.true_peak_compliant);

    let lrep = ve_core::extract_viseme_timeline_from_scene(&project.scenes[0], &lip);
    assert!(lrep.total_visemes >= 10);

    let crep = ve_core::author_interactive_chapters(&project.scenes[0], &chap);
    assert!(crep.webvtt_roundtrip_ok);

    let checks = ve_render::validate_all_builtin_wgsl_shaders();
    assert_eq!(checks.len(), 28);
    assert!(checks.iter().all(|c| c.valid));
}

#[test]
fn golden_v280_denoise_projection_speech_and_supplemental_imf() {
    use ve_core::{
        CameraProjectionConfig, CommandBus, CommandSource, DenoiseProfile, EditCommand, ItemKind,
        Project, ProjectSettings, ProjectionSurfaceKind, RationalTime, RgbaColor, ShapeKind,
        SpeechEnhancePreset, SpeechEnhancerConfig, SupplementalImfConfig, TemporalDenoiseConfig,
        TimelineItem, Transform2D,
    };

    let mut project = Project::new("V280Golden", ProjectSettings::default());
    let mut bus = CommandBus::default();
    let scene_id = project.scenes[0].id;
    project.scenes[0].width = 160;
    project.scenes[0].height = 96;

    let mut bg = TimelineItem::new(
        "BG",
        RationalTime::ZERO,
        RationalTime::from_seconds(4.0),
        ItemKind::Shape {
            shape: ShapeKind::Rectangle,
            width: 140.0,
            height: 76.0,
            color: RgbaColor {
                r: 0.20,
                g: 0.36,
                b: 0.58,
                a: 1.0,
            },
        },
    );
    bg.transform = Transform2D {
        x: 10.0,
        y: 10.0,
        ..Default::default()
    };
    project.scenes[0].layers[0].items.push(bg);

    let mut den = TemporalDenoiseConfig {
        enabled: true,
        show_split_hud: true,
        ..Default::default()
    };
    DenoiseProfile::LowLightIso6400.apply_to(&mut den);

    let proj_cfg = CameraProjectionConfig {
        enabled: true,
        surface: ProjectionSurfaceKind::CurvedCyclorama,
        camera_pan_deg: 10.0,
        camera_dolly: 0.15,
        show_frustum_hud: true,
        ..Default::default()
    };

    let mut sp = SpeechEnhancerConfig {
        enabled: true,
        show_speech_hud: true,
        ..Default::default()
    };
    SpeechEnhancePreset::InterviewLocation.apply_to(&mut sp);

    let imf = SupplementalImfConfig {
        enabled: true,
        show_imf_hud: true,
        ..Default::default()
    };

    for cmd in [
        EditCommand::SetTemporalDenoise {
            temporal_denoise: den.clone(),
        },
        EditCommand::SetCameraProjection {
            camera_projection: proj_cfg.clone(),
        },
        EditCommand::SetSpeechEnhancer {
            speech_enhancer: sp.clone(),
        },
        EditCommand::SetSupplementalImf {
            supplemental_imf: imf.clone(),
        },
    ] {
        bus.execute(&mut project, cmd, CommandSource::Mcp, None)
            .expect("v28.0 command must execute");
    }

    let mut rg = RenderGraph::new();
    let t = RationalTime::from_seconds(1.5);
    let (img1, rep1) = rg
        .render_project_scene_profiled(&project, scene_id, t, 160, 96, false, 1)
        .expect("v28.0 render pass 1");
    let (img2, _) = rg
        .render_project_scene_profiled(&project, scene_id, t, 160, 96, false, 1)
        .expect("v28.0 render pass 2");
    assert_eq!(
        img1.pixels, img2.pixels,
        "v28.0 render must be bit-for-bit deterministic"
    );
    for pass in [
        "TemporalDenoiseV280",
        "CameraProjectionV280",
        "SpeechEnhancerHud",
        "SupplementalImfHud",
    ] {
        assert!(
            rep1.pass_breakdown.iter().any(|p| p.pass_name == pass),
            "expected {pass} in {:?}",
            rep1.pass_breakdown
        );
    }

    let drep = ve_core::evaluate_temporal_denoise_report(&den, 96, 64);
    assert!(drep.noise_reduction_pct > 20.0);

    let prep = ve_core::evaluate_camera_projection_parallax(&proj_cfg, 1920, 1080);
    assert!(prep.frustum_valid);

    let probe = ve_core::synthesize_speech_probe_signal(48_000, 0.35);
    let (_, srep) = ve_core::process_spectral_speech_enhancer(&probe, 48_000, &sp);
    assert!(srep.snr_improvement_db > 5.0);

    let irep = ve_core::build_supplemental_imp_manifest(&project.scenes[0], &imf);
    assert!(irep.roundtrip_valid);
    assert!(irep.bandwidth_saved_pct > 90.0);

    let checks = ve_render::validate_all_builtin_wgsl_shaders();
    assert_eq!(checks.len(), 28);
    assert!(checks.iter().all(|c| c.valid));
}

#[test]
fn golden_v290_keyer_continuity_daw_and_webrtc() {
    use ve_core::{
        ChromaScreenColor, CommandBus, CommandSource, DawExchangeFormat, DawInterchangeConfig,
        EditCommand, ItemKind, ProChromaKeyerConfig, ProKeyerViewMode, Project, ProjectSettings,
        RationalTime, RgbaColor, ShapeKind, ShotContinuityConfig, TimelineItem, TimelineMarker,
        Transform2D, WebRtcReviewConfig, WebRtcVideoCodec,
    };

    let mut project = Project::new("V290Golden", ProjectSettings::default());
    let mut bus = CommandBus::default();
    let scene_id = project.scenes[0].id;
    project.scenes[0].width = 160;
    project.scenes[0].height = 96;

    // 緑背景 + 肌色前景
    let mut green_bg = TimelineItem::new(
        "GreenScreen",
        RationalTime::ZERO,
        RationalTime::from_seconds(4.0),
        ItemKind::Shape {
            shape: ShapeKind::Rectangle,
            width: 160.0,
            height: 96.0,
            color: RgbaColor {
                r: 0.05,
                g: 0.86,
                b: 0.12,
                a: 1.0,
            },
        },
    );
    green_bg.transform = Transform2D::default();
    let mut fg_subject = TimelineItem::new(
        "Subject",
        RationalTime::ZERO,
        RationalTime::from_seconds(4.0),
        ItemKind::Shape {
            shape: ShapeKind::Rectangle,
            width: 64.0,
            height: 48.0,
            color: RgbaColor {
                r: 0.76,
                g: 0.54,
                b: 0.42,
                a: 1.0,
            },
        },
    );
    fg_subject.transform = Transform2D {
        x: 48.0,
        y: 24.0,
        ..Default::default()
    };
    project.scenes[0].layers[0].items.push(green_bg);
    project.scenes[0].layers[1].items.push(fg_subject);
    project.scenes[0].markers.push(TimelineMarker::new(
        RationalTime::from_seconds(1.0),
        "MixCue1",
    ));

    let keyer = ProChromaKeyerConfig {
        enabled: true,
        screen_color: ChromaScreenColor::GreenScreen,
        view_mode: ProKeyerViewMode::FinalComposite,
        spill_suppression: 0.90,
        edge_decontaminate: 0.70,
        show_matte_hud: true,
        ..Default::default()
    };
    let cont = ShotContinuityConfig {
        enabled: true,
        show_continuity_hud: true,
        ..Default::default()
    };
    let daw = DawInterchangeConfig {
        enabled: true,
        format: DawExchangeFormat::Both,
        project_bpm: 128.0,
        show_daw_hud: true,
        ..Default::default()
    };
    let rtc = WebRtcReviewConfig {
        enabled: true,
        room_id: "golden-room-29".to_string(),
        codec: WebRtcVideoCodec::H264ConstrainedBaseline,
        target_latency_ms: 120,
        show_webrtc_hud: true,
        ..Default::default()
    };

    for cmd in [
        EditCommand::SetProChromaKeyer {
            pro_chroma_keyer: keyer.clone(),
        },
        EditCommand::SetShotContinuity {
            shot_continuity: cont.clone(),
        },
        EditCommand::SetDawInterchange {
            daw_interchange: daw.clone(),
        },
        EditCommand::SetWebRtcReview {
            webrtc_review: rtc.clone(),
        },
    ] {
        bus.execute(&mut project, cmd, CommandSource::Mcp, None)
            .expect("v29.0 command must execute");
    }

    let mut rg = RenderGraph::new();
    let t = RationalTime::from_seconds(1.5);
    let (img1, rep1) = rg
        .render_project_scene_profiled(&project, scene_id, t, 160, 96, false, 1)
        .expect("v29.0 render pass 1");
    let (img2, _) = rg
        .render_project_scene_profiled(&project, scene_id, t, 160, 96, false, 1)
        .expect("v29.0 render pass 2");
    assert_eq!(
        img1.pixels, img2.pixels,
        "v29.0 render must be bit-for-bit deterministic"
    );
    for pass in [
        "ProChromaKeyerV290",
        "ShotContinuityHud",
        "DawInterchangeHud",
        "WebRtcReviewHud",
    ] {
        assert!(
            rep1.pass_breakdown.iter().any(|p| p.pass_name == pass),
            "expected {pass} in {:?}",
            rep1.pass_breakdown
        );
    }

    let krep = ve_core::evaluate_pro_chroma_keyer_quality(&keyer);
    assert!(krep.matte_separation_score > 85.0);
    assert!(krep.spill_reduction_pct > 75.0);

    let crep = ve_core::audit_shot_continuity(&cont);
    assert!(crep.passed);
    assert_eq!(crep.violation_count, 0);

    let drep = ve_core::export_daw_interchange_bundle(&project.scenes[0], &daw);
    assert!(drep.roundtrip_valid);
    assert_eq!(drep.track_count, 4);
    assert_eq!(drep.marker_count, 1);

    let rrep = ve_core::build_whip_sdp_offer(&project.scenes[0], &rtc);
    assert!(rrep.sdp_valid);
    assert!(rrep.meets_latency_target);

    let checks = ve_render::validate_all_builtin_wgsl_shaders();
    assert_eq!(checks.len(), 28);
    assert!(checks.iter().all(|c| c.valid));
}

#[test]
fn golden_v300_hdr_branch_regression_and_apex_certified() {
    use ve_core::{
        ApexCertificationConfig, ApexCertificationTier, BranchMergeStrategy, BranchTimelineConfig,
        CommandBus, CommandSource, EditCommand, HdrCalibrationConfig, HdrMasteringTarget, ItemKind,
        Project, ProjectSettings, RationalTime, RegressionGateProfile, RgbaColor, ShapeKind,
        TimelineItem, Transform2D, ZeroRegressionConfig,
    };

    let mut project = Project::new("V300ApexGolden", ProjectSettings::default());
    let mut bus = CommandBus::default();
    let scene_id = project.scenes[0].id;
    project.scenes[0].width = 160;
    project.scenes[0].height = 96;

    let mut card = TimelineItem::new(
        "ApexHero",
        RationalTime::ZERO,
        RationalTime::from_seconds(4.0),
        ItemKind::Shape {
            shape: ShapeKind::Rectangle,
            width: 120.0,
            height: 64.0,
            color: RgbaColor {
                r: 0.72,
                g: 0.54,
                b: 0.36,
                a: 1.0,
            },
        },
    );
    card.transform = Transform2D {
        x: 20.0,
        y: 16.0,
        ..Default::default()
    };
    project.scenes[0].layers[0].items.push(card);

    let hdr = HdrCalibrationConfig {
        enabled: true,
        target: HdrMasteringTarget::Rec2020Pq1000,
        lut_grid_size: 33,
        delta_e_threshold: 1.5,
        show_delta_e_hud: true,
        ..Default::default()
    };
    let mut br = BranchTimelineConfig {
        enabled: true,
        merge_strategy: BranchMergeStrategy::FastForwardOrThreeWay,
        distributed_cache_replicas: 3,
        enable_wal_journal: true,
        show_branch_hud: true,
        ..Default::default()
    };
    ve_core::create_timeline_snapshot(&project.scenes[0], &mut br, "apex-cut", "Final master");

    let reg = ZeroRegressionConfig {
        enabled: true,
        profile: RegressionGateProfile::StrictReleaseCi,
        show_regression_hud: true,
        ..Default::default()
    };
    let apex = ApexCertificationConfig {
        enabled: true,
        tier: ApexCertificationTier::StudioOsApex140,
        studio_name: "VE Studio Apex".to_string(),
        show_apex_badge_hud: true,
        ..Default::default()
    };

    for cmd in [
        EditCommand::SetHdrCalibration {
            hdr_calibration: hdr.clone(),
        },
        EditCommand::SetBranchTimeline {
            branch_timeline: br.clone(),
        },
        EditCommand::SetZeroRegression {
            zero_regression: reg.clone(),
        },
        EditCommand::SetApexCertification {
            apex_certification: apex.clone(),
        },
    ] {
        bus.execute(&mut project, cmd, CommandSource::Mcp, None)
            .expect("v30.0 command must execute");
    }

    let mut rg = RenderGraph::new();
    let t = RationalTime::from_seconds(1.5);
    let (img1, rep1) = rg
        .render_project_scene_profiled(&project, scene_id, t, 160, 96, false, 1)
        .expect("v30.0 render pass 1");
    let (img2, _) = rg
        .render_project_scene_profiled(&project, scene_id, t, 160, 96, false, 1)
        .expect("v30.0 render pass 2");
    assert_eq!(
        img1.pixels, img2.pixels,
        "v30.0 Apex render must be bit-for-bit deterministic"
    );
    for pass in [
        "HdrCalibrationV300",
        "BranchTimelineHud",
        "ZeroRegressionHud",
        "ApexCertificationHud",
    ] {
        assert!(
            rep1.pass_breakdown.iter().any(|p| p.pass_name == pass),
            "expected {pass} in {:?}",
            rep1.pass_breakdown
        );
    }

    let hrep = ve_core::evaluate_hdr_lut_calibration_v300(&hdr);
    assert!(hrep.passed);
    assert_eq!(hrep.lut_sha256.len(), 64);

    let brep = ve_core::verify_branch_timeline_dag(&project.scenes[0], &br);
    assert!(brep.dag_integrity_valid);
    assert!(brep.crash_recovery_ready);
    assert_eq!(brep.snapshot_count, 2);

    let checks = ve_render::validate_all_builtin_wgsl_shaders();
    assert_eq!(checks.len(), 28);
    assert!(checks.iter().all(|c| c.valid));

    let tuples: Vec<(&str, &str, bool)> = checks
        .iter()
        .map(|c| (c.name, c.milestone, c.valid))
        .collect();
    let rrep = ve_core::evaluate_zero_regression_harness(&reg, &tuples, 184, 30);
    assert!(rrep.all_gates_passed);

    let arep = ve_core::evaluate_studio_os_v30_apex_certification(&apex, 140, 140, 184, 30, 28);
    assert!(arep.certified_apex_pass);
    assert_eq!(arep.roadmap_completed, "140/140");
    assert_eq!(arep.roadmap_pct, 100.0);
}

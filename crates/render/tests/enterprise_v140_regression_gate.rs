//! v14.0 #76: エンタープライズ品質・長期運用自動回帰 CI ゲート
//!
//! 1. v0.1〜v14.0 全 11 代表スキーマフィクスチャの完全マイグレーション＆往復シリアライズ検証
//! 2. フレーム描画決定論（SSIM = 1.0, PSNR = 100 dB）・フレーム描画時間・推定メモリ使用量ゲート
//! 3. 音声 LUFS 範囲ゲート・WCAG 2.1 AAA コントラスト監査・全 12 本 WGSL Naga 検証

use ve_core::{
    BrandDesignSystem, BrandPreset, BrandTokenSet, CommandBus, CommandSource,
    EnterpriseRegressionThresholds, ItemKind, Project, ProjectSettings, RationalTime, RgbaColor,
    ShapeKind, TextAnimator, TimelineItem, build_apply_brand_system_command,
    verify_all_schema_migrations,
};
use ve_render::{run_enterprise_regression_suite, validate_all_builtin_wgsl_shaders};

#[test]
fn enterprise_v140_all_version_migrations_and_ssim_lufs_perf_regression_gate() {
    // 1. v0.1〜v14.0 全スキーマ互換マトリクス
    let mig = verify_all_schema_migrations();
    assert_eq!(mig.tested_versions, 11);
    assert!(
        mig.all_passed,
        "all historical .veproj schemas (v0.1..v14.0) must migrate cleanly: {:?}",
        mig.results
    );

    // 2. 全 20 本の組み込み WGSL シェーダー Naga 検証
    let wgsl = validate_all_builtin_wgsl_shaders();
    assert_eq!(wgsl.len(), 22);
    assert!(
        wgsl.iter().all(|w| w.valid),
        "all 20 builtin WGSL shaders must validate cleanly: {wgsl:?}"
    );

    // 3. ブランド適用済みプロジェクトでの SSIM / PSNR / LUFS / 描画時間 / メモリ / WCAG AAA 回帰ゲート
    let mut proj = Project::new(
        "EnterpriseGateProject",
        ProjectSettings {
            width: 320,
            height: 180,
            ..ProjectSettings::default()
        },
    );
    {
        let scene = proj.active_scene_mut().unwrap();
        scene.layers[0].items.push(TimelineItem::new(
            "BgPanel",
            RationalTime::ZERO,
            RationalTime::from_seconds(4.0),
            ItemKind::Shape {
                shape: ShapeKind::Rectangle,
                width: 320.0,
                height: 180.0,
                color: RgbaColor {
                    r: 0.04,
                    g: 0.06,
                    b: 0.12,
                    a: 1.0,
                },
            },
        ));
        scene.layers[1].items.push(TimelineItem::new(
            "MainCaption",
            RationalTime::ZERO,
            RationalTime::from_seconds(4.0),
            ItemKind::Text {
                content: "Enterprise Quality Gate v14.0".into(),
                font_family: "sans-serif".into(),
                font_size: 28.0,
                color: RgbaColor::WHITE,
                animator: TextAnimator::default(),
            },
        ));
    }

    let brand = BrandDesignSystem {
        enabled: true,
        brand_name: "EnterpriseBrand".into(),
        preset: BrandPreset::CorporateClean,
        tokens: BrandTokenSet::for_preset(BrandPreset::CorporateClean),
        ..Default::default()
    };
    let mut bus = CommandBus::default();
    let cmd = build_apply_brand_system_command(&proj, &brand);
    bus.execute(&mut proj, cmd, CommandSource::Mcp, None)
        .unwrap();

    let thresholds = EnterpriseRegressionThresholds {
        min_determinism_ssim: 0.9999,
        min_determinism_psnr_db: 60.0,
        max_frame_render_ms: 5000.0,
        max_estimated_memory_mib: 512.0,
        min_lufs: -24.0,
        max_lufs: -10.0,
        require_all_migrations: true,
        require_wcag_aaa: true,
    };

    let report =
        run_enterprise_regression_suite(&proj, RationalTime::from_seconds(1.0), &thresholds);
    assert!(
        report.all_gates_passed,
        "enterprise regression gate failed: {:?}",
        report.failed_gates
    );
    assert_eq!(report.determinism_ssim, 1.0);
    assert_eq!(report.determinism_psnr_db, 100.0);
    assert!(report.wcag_audit.overall_aaa_compliant);
}

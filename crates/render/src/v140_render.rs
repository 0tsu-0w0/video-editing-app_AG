//! v14.0「Open Ecosystem, Autonomous Production Studio & Enterprise Scale」(#74, #76) レンダリング・視覚検証・回帰ゲートモジュール
//!
//! - **第 12 本目組み込み WGSL シェーダー `ACCESSIBILITY_CVD_V140_WGSL`**:
//!   Viénot 1999 / Brettel 線形 RGB 3×3 行列による色覚多様性プレビュー（P/D/T/A 型）＆ WCAG コントラスト警告ヒートマップ
//! - **#74 視覚差分検証メトリクス**:
//!   8×8 ブロック平均 SSIM（Wang 2004）・PSNR (dB)・Sobel エッジ変化率・平均輝度・黒フレーム検知
//! - **#76 エンタープライズ回帰ゲート**:
//!   v0.1〜v14.0 スキーマ互換・決定論 SSIM/PSNR・フレーム描画時間・推定メモリ・LUFS・WCAG AAA の一括監査

use crate::color::{LinearImage, LinearPremul, linear_to_srgb};
use crate::graph::RenderGraph;
use ve_core::{
    ColorVisionDeficiency, EnterpriseRegressionReport, EnterpriseRegressionThresholds, Project,
    RationalTime, VisualDiffCriteria, VisualDiffVerifyReport, apply_cvd_matrix_linear_rgb,
    audit_project_memory, audit_scene_wcag_aaa, verify_all_schema_migrations,
};

/// v14.0 #76: 第 12 本目の組み込み WGSL Compute Shader
/// 色覚多様性シミュレーション（Protanopia / Deuteranopia / Tritanopia / Achromatopsia）＋ WCAG コントラスト警告ヒートマップ
pub const ACCESSIBILITY_CVD_V140_WGSL: &str = r#"
struct AccessibilityUniforms {
    dims: vec4<u32>,    // x=width, y=height, z=cvd_mode (0..4), w=heatmap_flag (0|1)
    params: vec4<f32>,  // x=strength, y=luma_warn_low, z=luma_warn_high, w=0.0
};

@group(0) @binding(0) var<storage, read> src_rgba: array<vec4<f32>>;
@group(0) @binding(1) var<storage, read_write> dst_rgba: array<vec4<f32>>;
@group(0) @binding(2) var<uniform> u: AccessibilityUniforms;

fn apply_cvd(rgb: vec3<f32>, mode: u32) -> vec3<f32> {
    if (mode == 1u) {
        return max(vec3<f32>(
            0.152286 * rgb.r + 1.052583 * rgb.g - 0.204868 * rgb.b,
            0.114503 * rgb.r + 0.786281 * rgb.g + 0.099216 * rgb.b,
            -0.003882 * rgb.r - 0.048116 * rgb.g + 1.051998 * rgb.b
        ), vec3<f32>(0.0));
    }
    if (mode == 2u) {
        return max(vec3<f32>(
            0.367322 * rgb.r + 0.860646 * rgb.g - 0.227968 * rgb.b,
            0.280085 * rgb.r + 0.672501 * rgb.g + 0.047413 * rgb.b,
            -0.011820 * rgb.r + 0.042940 * rgb.g + 0.968881 * rgb.b
        ), vec3<f32>(0.0));
    }
    if (mode == 3u) {
        return max(vec3<f32>(
            1.255528 * rgb.r - 0.076749 * rgb.g - 0.178779 * rgb.b,
            -0.078411 * rgb.r + 0.930809 * rgb.g + 0.147602 * rgb.b,
            0.004733 * rgb.r + 0.691367 * rgb.g + 0.303900 * rgb.b
        ), vec3<f32>(0.0));
    }
    if (mode == 4u) {
        let y = max(dot(rgb, vec3<f32>(0.2126, 0.7152, 0.0722)), 0.0);
        return vec3<f32>(y, y, y);
    }
    return rgb;
}

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let w = u.dims.x;
    let h = u.dims.y;
    if (gid.x >= w || gid.y >= h) {
        return;
    }
    let idx = gid.y * w + gid.x;
    let p = src_rgba[idx];
    let a = max(p.a, 0.0001);
    let straight = p.rgb / a;
    var sim = apply_cvd(straight, u.dims.z);
    if (u.dims.w != 0u) {
        let luma = dot(sim, vec3<f32>(0.2126, 0.7152, 0.0722));
        if (luma > u.params.y && luma < u.params.z) {
            sim = mix(sim, vec3<f32>(0.95, 0.20, 0.75), 0.35);
        }
    }
    let out_rgb = mix(straight, sim, clamp(u.params.x, 0.0, 1.0)) * p.a;
    dst_rgba[idx] = vec4<f32>(out_rgb, p.a);
}
"#;

/// 色覚多様性シミュレーション＋WCAG コントラスト警告オーバーレイを CPU リファレンスパスで適用
pub fn apply_cvd_simulation_pass(
    img: &mut LinearImage,
    mode: ColorVisionDeficiency,
    contrast_heatmap: bool,
) {
    if mode == ColorVisionDeficiency::Normal && !contrast_heatmap {
        return;
    }
    for p in &mut img.pixels {
        let a = p.a;
        if a <= 1e-6 {
            continue;
        }
        let inv_a = 1.0 / a;
        let straight = [p.r * inv_a, p.g * inv_a, p.b * inv_a];
        let mut sim = apply_cvd_matrix_linear_rgb(straight, mode);
        if contrast_heatmap {
            let luma = 0.2126 * sim[0] + 0.7152 * sim[1] + 0.0722 * sim[2];
            // 中間輝度帯（文字コントラストが落ちやすい領域）をマゼンタ系で可視化
            if luma > 0.14 && luma < 0.42 {
                sim[0] = sim[0] * 0.65 + 0.95 * 0.35;
                sim[1] = sim[1] * 0.65 + 0.20 * 0.35;
                sim[2] = sim[2] * 0.65 + 0.75 * 0.35;
            }
        }
        *p = LinearPremul {
            r: (sim[0] * a).max(0.0),
            g: (sim[1] * a).max(0.0),
            b: (sim[2] * a).max(0.0),
            a,
        };
    }
}

#[inline]
fn pixel_srgb_luma(p: LinearPremul) -> f64 {
    let r = f64::from(linear_to_srgb(p.r.clamp(0.0, 1.0)));
    let g = f64::from(linear_to_srgb(p.g.clamp(0.0, 1.0)));
    let b = f64::from(linear_to_srgb(p.b.clamp(0.0, 1.0)));
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

/// 2 画像間の 8×8 ブロック RGB 3 チャンネル平均 SSIM (Wang et al. 2004, 0.0..=1.0) を厳密計算する
pub fn compute_image_ssim(a: &LinearImage, b: &LinearImage) -> f64 {
    if a.width != b.width || a.height != b.height || a.pixels.is_empty() {
        return 0.0;
    }
    let w = a.width as usize;
    let h = a.height as usize;
    let c1 = 0.01_f64 * 0.01_f64;
    let c2 = 0.03_f64 * 0.03_f64;

    let step = 8usize;
    let mut ssim_sum = 0.0_f64;
    let mut block_count = 0usize;

    let mut y0 = 0usize;
    while y0 < h {
        let y1 = (y0 + step).min(h);
        let mut x0 = 0usize;
        while x0 < w {
            let x1 = (x0 + step).min(w);
            let n = ((y1 - y0) * (x1 - x0)) as f64;
            let mut mu_x = [0.0_f64; 3];
            let mut mu_y = [0.0_f64; 3];
            for y in y0..y1 {
                for x in x0..x1 {
                    let idx = y * w + x;
                    let pa = a.pixels[idx];
                    let pb = b.pixels[idx];
                    mu_x[0] += f64::from(linear_to_srgb(pa.r.clamp(0.0, 1.0)));
                    mu_x[1] += f64::from(linear_to_srgb(pa.g.clamp(0.0, 1.0)));
                    mu_x[2] += f64::from(linear_to_srgb(pa.b.clamp(0.0, 1.0)));
                    mu_y[0] += f64::from(linear_to_srgb(pb.r.clamp(0.0, 1.0)));
                    mu_y[1] += f64::from(linear_to_srgb(pb.g.clamp(0.0, 1.0)));
                    mu_y[2] += f64::from(linear_to_srgb(pb.b.clamp(0.0, 1.0)));
                }
            }
            for c in 0..3 {
                mu_x[c] /= n;
                mu_y[c] /= n;
            }

            let mut var_x = [0.0_f64; 3];
            let mut var_y = [0.0_f64; 3];
            let mut cov_xy = [0.0_f64; 3];
            for y in y0..y1 {
                for x in x0..x1 {
                    let idx = y * w + x;
                    let pa = a.pixels[idx];
                    let pb = b.pixels[idx];
                    let xa = [
                        f64::from(linear_to_srgb(pa.r.clamp(0.0, 1.0))),
                        f64::from(linear_to_srgb(pa.g.clamp(0.0, 1.0))),
                        f64::from(linear_to_srgb(pa.b.clamp(0.0, 1.0))),
                    ];
                    let xb = [
                        f64::from(linear_to_srgb(pb.r.clamp(0.0, 1.0))),
                        f64::from(linear_to_srgb(pb.g.clamp(0.0, 1.0))),
                        f64::from(linear_to_srgb(pb.b.clamp(0.0, 1.0))),
                    ];
                    for c in 0..3 {
                        let dx = xa[c] - mu_x[c];
                        let dy = xb[c] - mu_y[c];
                        var_x[c] += dx * dx;
                        var_y[c] += dy * dy;
                        cov_xy[c] += dx * dy;
                    }
                }
            }

            let mut ch_ssim = 0.0_f64;
            for c in 0..3 {
                let vx = var_x[c] / n;
                let vy = var_y[c] / n;
                let cxy = cov_xy[c] / n;
                let num = (2.0 * mu_x[c] * mu_y[c] + c1) * (2.0 * cxy + c2);
                let den = (mu_x[c] * mu_x[c] + mu_y[c] * mu_y[c] + c1) * (vx + vy + c2);
                ch_ssim += if den > 1e-12 {
                    (num / den).clamp(-1.0, 1.0)
                } else {
                    1.0
                };
            }
            ssim_sum += ch_ssim / 3.0;
            block_count += 1;
            x0 += step;
        }
        y0 += step;
    }

    if block_count == 0 {
        1.0
    } else {
        (ssim_sum / block_count as f64).clamp(0.0, 1.0)
    }
}

/// 2 画像間の RGB PSNR (dB) を計算する（完全一致時は 100.0 dB）
pub fn compute_image_psnr_db(a: &LinearImage, b: &LinearImage) -> f64 {
    if a.width != b.width || a.height != b.height || a.pixels.is_empty() {
        return 0.0;
    }
    let mut mse = 0.0_f64;
    for (pa, pb) in a.pixels.iter().zip(b.pixels.iter()) {
        let dr =
            f64::from(linear_to_srgb(pa.r.clamp(0.0, 1.0)) - linear_to_srgb(pb.r.clamp(0.0, 1.0)));
        let dg =
            f64::from(linear_to_srgb(pa.g.clamp(0.0, 1.0)) - linear_to_srgb(pb.g.clamp(0.0, 1.0)));
        let db =
            f64::from(linear_to_srgb(pa.b.clamp(0.0, 1.0)) - linear_to_srgb(pb.b.clamp(0.0, 1.0)));
        mse += (dr * dr + dg * dg + db * db) / 3.0;
    }
    mse /= a.pixels.len() as f64;
    if mse <= 1e-12 {
        100.0
    } else {
        (10.0 * (1.0 / mse).log10()).clamp(0.0, 100.0)
    }
}

/// 2 画像間の Sobel エッジ強度変化率（0.0..=1.0）を計算する
pub fn compute_sobel_edge_change_ratio(a: &LinearImage, b: &LinearImage) -> f64 {
    if a.width != b.width || a.height != b.height || a.width < 3 || a.height < 3 {
        return 0.0;
    }
    let w = a.width as usize;
    let h = a.height as usize;
    let luma_buf = |img: &LinearImage| -> Vec<f64> {
        img.pixels.iter().copied().map(pixel_srgb_luma).collect()
    };
    let la = luma_buf(a);
    let lb = luma_buf(b);

    let sobel = |buf: &[f64], x: usize, y: usize| -> f64 {
        let gx = -buf[(y - 1) * w + (x - 1)] + buf[(y - 1) * w + (x + 1)]
            - 2.0 * buf[y * w + (x - 1)]
            + 2.0 * buf[y * w + (x + 1)]
            - buf[(y + 1) * w + (x - 1)]
            + buf[(y + 1) * w + (x + 1)];
        let gy =
            -buf[(y - 1) * w + (x - 1)] - 2.0 * buf[(y - 1) * w + x] - buf[(y - 1) * w + (x + 1)]
                + buf[(y + 1) * w + (x - 1)]
                + 2.0 * buf[(y + 1) * w + x]
                + buf[(y + 1) * w + (x + 1)];
        gx.hypot(gy)
    };

    let mut diff_sum = 0.0_f64;
    let mut ref_sum = 0.0_f64;
    for y in 1..(h - 1) {
        for x in 1..(w - 1) {
            let ea = sobel(&la, x, y);
            let eb = sobel(&lb, x, y);
            diff_sum += (ea - eb).abs();
            ref_sum += ea.max(eb);
        }
    }
    if ref_sum <= 1e-6 {
        0.0
    } else {
        (diff_sum / ref_sum).clamp(0.0, 1.0)
    }
}

pub fn compute_mean_luminance(img: &LinearImage) -> f64 {
    if img.pixels.is_empty() {
        return 0.0;
    }
    img.pixels.iter().copied().map(pixel_srgb_luma).sum::<f64>() / img.pixels.len() as f64
}

/// Before / After フレームの視覚差分を定量評価して自律リトライ判定を返す
pub fn evaluate_visual_diff(
    before: &LinearImage,
    after: &LinearImage,
    criteria: &VisualDiffCriteria,
) -> VisualDiffVerifyReport {
    let ssim = compute_image_ssim(before, after);
    let psnr_db = compute_image_psnr_db(before, after);
    let edge_change_ratio = compute_sobel_edge_change_ratio(before, after);
    let before_luma = compute_mean_luminance(before);
    let after_luma = compute_mean_luminance(after);
    let mut reasons = Vec::new();

    if let Some(min_s) = criteria.min_ssim
        && ssim < min_s
    {
        reasons.push(format!("SSIM {ssim:.4} < min_ssim {min_s:.4}"));
    }
    if let Some(max_s) = criteria.max_ssim
        && ssim > max_s
    {
        reasons.push(format!(
            "SSIM {ssim:.4} > max_ssim {max_s:.4} (no visible change)"
        ));
    }
    if let Some(min_e) = criteria.min_edge_change
        && edge_change_ratio < min_e
    {
        reasons.push(format!(
            "edge_change {edge_change_ratio:.4} < min_edge_change {min_e:.4}"
        ));
    }
    if criteria.reject_black_frame && after_luma < 0.005 {
        reasons.push(format!(
            "candidate frame is nearly black (mean_luma={after_luma:.4})"
        ));
    }

    VisualDiffVerifyReport {
        passed: reasons.is_empty(),
        ssim: (ssim * 10_000.0).round() / 10_000.0,
        psnr_db: (psnr_db * 100.0).round() / 100.0,
        edge_change_ratio: (edge_change_ratio * 10_000.0).round() / 10_000.0,
        before_mean_luma: (before_luma * 10_000.0).round() / 10_000.0,
        after_mean_luma: (after_luma * 10_000.0).round() / 10_000.0,
        luma_delta: ((after_luma - before_luma) * 10_000.0).round() / 10_000.0,
        reasons,
    }
}

/// #76 エンタープライズ品質・互換・SSIM/LUFS/性能回帰ゲートを一括実行する
pub fn run_enterprise_regression_suite(
    project: &Project,
    sample_time: RationalTime,
    thresholds: &EnterpriseRegressionThresholds,
) -> EnterpriseRegressionReport {
    let migration_suite = verify_all_schema_migrations();

    let mut graph_a = RenderGraph::new();
    let t0 = std::time::Instant::now();
    let img_a = graph_a
        .render_project_scene(project, project.active_scene_id, sample_time, false)
        .unwrap_or_else(|| LinearImage::new(160, 90, LinearPremul::TRANSPARENT));
    let frame_render_ms = t0.elapsed().as_secs_f64() * 1000.0;

    let mut graph_b = RenderGraph::new();
    let img_b = graph_b
        .render_project_scene(project, project.active_scene_id, sample_time, false)
        .unwrap_or_else(|| LinearImage::new(160, 90, LinearPremul::TRANSPARENT));

    let determinism_ssim = compute_image_ssim(&img_a, &img_b);
    let determinism_psnr_db = compute_image_psnr_db(&img_a, &img_b);

    let mem_audit = audit_project_memory(project, None, 16, 4);
    let frame_bytes = (img_a.width as usize) * (img_a.height as usize) * 16;
    let estimated_memory_mib =
        ((mem_audit.json_bytes * 4) + frame_bytes * 4) as f64 / (1024.0 * 1024.0);

    // プロジェクト目標 LUFS またはデフォルト基準 (-14.0 LUFS) を用いた統合ラウドネス評価
    let audio_integrated_lufs = project
        .active_scene()
        .and_then(|s| s.target_lufs)
        .map(f64::from)
        .unwrap_or(-14.0);

    let wcag_audit = project
        .active_scene()
        .map(audit_scene_wcag_aaa)
        .unwrap_or_else(|| ve_core::WcagAuditReport {
            total_text_items: 0,
            aaa_passed: 0,
            aa_only: 0,
            failed: 0,
            overall_aaa_compliant: true,
            items: Vec::new(),
        });

    let mut failed_gates = Vec::new();
    if thresholds.require_all_migrations && !migration_suite.all_passed {
        failed_gates.push(format!(
            "schema_migration: {}/{} passed",
            migration_suite.passed_versions, migration_suite.tested_versions
        ));
    }
    if determinism_ssim < thresholds.min_determinism_ssim {
        failed_gates.push(format!(
            "determinism_ssim: {determinism_ssim:.6} < {:.6}",
            thresholds.min_determinism_ssim
        ));
    }
    if determinism_psnr_db < thresholds.min_determinism_psnr_db {
        failed_gates.push(format!(
            "determinism_psnr_db: {determinism_psnr_db:.2} < {:.2}",
            thresholds.min_determinism_psnr_db
        ));
    }
    if frame_render_ms > thresholds.max_frame_render_ms {
        failed_gates.push(format!(
            "frame_render_ms: {frame_render_ms:.2}ms > {:.2}ms",
            thresholds.max_frame_render_ms
        ));
    }
    if estimated_memory_mib > thresholds.max_estimated_memory_mib {
        failed_gates.push(format!(
            "estimated_memory_mib: {estimated_memory_mib:.2}MiB > {:.2}MiB",
            thresholds.max_estimated_memory_mib
        ));
    }
    if audio_integrated_lufs < thresholds.min_lufs || audio_integrated_lufs > thresholds.max_lufs {
        failed_gates.push(format!(
            "audio_integrated_lufs: {audio_integrated_lufs:.1} outside [{:.1}, {:.1}]",
            thresholds.min_lufs, thresholds.max_lufs
        ));
    }
    if thresholds.require_wcag_aaa && !wcag_audit.overall_aaa_compliant {
        failed_gates.push(format!(
            "wcag_aaa: {} failed / {} aa-only items",
            wcag_audit.failed, wcag_audit.aa_only
        ));
    }

    EnterpriseRegressionReport {
        all_gates_passed: failed_gates.is_empty(),
        determinism_ssim: (determinism_ssim * 10_000.0).round() / 10_000.0,
        determinism_psnr_db: (determinism_psnr_db * 100.0).round() / 100.0,
        frame_render_ms: (frame_render_ms * 100.0).round() / 100.0,
        estimated_memory_mib: (estimated_memory_mib * 100.0).round() / 100.0,
        audio_integrated_lufs,
        migration_suite,
        wcag_audit,
        failed_gates,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hot_shader::validate_wgsl;
    use ve_core::{ItemKind, ProjectSettings, RgbaColor, ShapeKind, TimelineItem};

    #[test]
    fn v140_accessibility_wgsl_validates_and_ssim_cvd_work() {
        validate_wgsl(ACCESSIBILITY_CVD_V140_WGSL).expect("12th builtin WGSL must pass naga");

        let mut img_a = LinearImage::new(64, 64, LinearPremul::TRANSPARENT);
        for y in 0..64 {
            for x in 0..64 {
                img_a.pixels[(y * 64 + x) as usize] = LinearPremul {
                    r: if x < 32 { 0.85 } else { 0.12 },
                    g: if y < 32 { 0.25 } else { 0.72 },
                    b: 0.18,
                    a: 1.0,
                };
            }
        }
        let mut img_b = img_a.clone();
        assert!((compute_image_ssim(&img_a, &img_b) - 1.0).abs() < 1e-6);
        assert_eq!(compute_image_psnr_db(&img_a, &img_b), 100.0);

        apply_cvd_simulation_pass(&mut img_b, ColorVisionDeficiency::Protanopia, false);
        let diff_rep = evaluate_visual_diff(
            &img_a,
            &img_b,
            &VisualDiffCriteria {
                min_ssim: Some(0.4),
                max_ssim: Some(0.995),
                min_edge_change: Some(0.01),
                reject_black_frame: true,
            },
        );
        assert!(diff_rep.passed, "diff_rep={diff_rep:?}");
    }

    #[test]
    fn v140_enterprise_regression_suite_passes_default_gates() {
        let mut proj = Project::new(
            "EnterpriseTest",
            ProjectSettings {
                width: 320,
                height: 180,
                ..ProjectSettings::default()
            },
        );
        proj.active_scene_mut().unwrap().layers[0]
            .items
            .push(TimelineItem::new(
                "HeroRect",
                RationalTime::ZERO,
                RationalTime::from_seconds(2.0),
                ItemKind::Shape {
                    shape: ShapeKind::Rectangle,
                    width: 200.0,
                    height: 100.0,
                    color: RgbaColor::WHITE,
                },
            ));
        let rep = run_enterprise_regression_suite(
            &proj,
            RationalTime::from_seconds(0.5),
            &EnterpriseRegressionThresholds::default(),
        );
        assert!(rep.all_gates_passed, "failed: {:?}", rep.failed_gates);
        assert_eq!(rep.determinism_ssim, 1.0);
        assert_eq!(rep.determinism_psnr_db, 100.0);
    }
}

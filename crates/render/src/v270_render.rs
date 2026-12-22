//! v27.0 (#125〜#128): 25本目の組み込み WGSL シェーダー（レンズ歪み＆アナモルフィック・色収差）＋
//! 4 つの決定論レンダリング＆HUD パス。

use crate::color::{LinearImage, LinearPremul};
use ve_core::project::Scene;
use ve_core::time::RationalTime;
use ve_core::v270_lens_mastering_lipsync_chapters::{
    AutoLipSyncConfig, InteractiveChapterConfig, LensDistortionConfig, MasteringDynamicsConfig,
    active_chapter_at_time, author_interactive_chapters, extract_viseme_timeline_from_scene,
    map_lens_uv_channel, process_multiband_and_true_peak_limiter, sample_viseme_at_time,
    synthesize_mastering_probe_signal,
};

/// 25本目の組み込み WGSL シェーダー: Brown-Conrady レンズ歪み補正・アナモルフィックデスクイーズ・R/B 色収差補正 Compute パス
pub const LENS_DISTORTION_V270_WGSL: &str = r#"
struct LensUniforms {
    dims: vec4<u32>,         // width, height, flags (bit0=grid), reserved
    radial: vec4<f32>,       // k1, k2, k3, scale_comp
    tangential: vec4<f32>,   // p1, p2, desqueeze, chromatic_aberration_rb
    center: vec4<f32>,       // center_x, center_y, 0.0, 0.0
};

@group(0) @binding(0) var<storage, read> src_pixels: array<vec4<f32>>;
@group(0) @binding(1) var<storage, read_write> dst_pixels: array<vec4<f32>>;
@group(0) @binding(2) var<uniform> u: LensUniforms;

fn sample_bilinear(uv: vec2<f32>, w: u32, h: u32) -> vec4<f32> {
    if (uv.x < 0.0 || uv.x > 1.0 || uv.y < 0.0 || uv.y > 1.0) {
        return vec4<f32>(0.0, 0.0, 0.0, 1.0);
    }
    let fx = uv.x * f32(w - 1u);
    let fy = uv.y * f32(h - 1u);
    let x0 = u32(floor(fx));
    let y0 = u32(floor(fy));
    let x1 = min(x0 + 1u, w - 1u);
    let y1 = min(y0 + 1u, h - 1u);
    let tx = fx - f32(x0);
    let ty = fy - f32(y0);

    let c00 = src_pixels[y0 * w + x0];
    let c10 = src_pixels[y0 * w + x1];
    let c01 = src_pixels[y1 * w + x0];
    let c11 = src_pixels[y1 * w + x1];
    let top = mix(c00, c10, tx);
    let bot = mix(c01, c11, tx);
    return mix(top, bot, ty);
}

fn distort_uv(u_coord: f32, v_coord: f32, ca_sign: f32) -> vec2<f32> {
    let inv_scale = 1.0 / max(u.radial.w, 0.5);
    let desq = max(u.tangential.z, 1.0);
    let nx = ((u_coord - u.center.x) * 2.0 * inv_scale) / desq;
    let ny = (v_coord - u.center.y) * 2.0 * inv_scale;
    let r2 = nx * nx + ny * ny;
    let r4 = r2 * r2;
    let r6 = r4 * r2;
    let rad = 1.0 + u.radial.x * r2 + u.radial.y * r4 + u.radial.z * r6;
    let xd = nx * rad + 2.0 * u.tangential.x * nx * ny + u.tangential.y * (r2 + 2.0 * nx * nx);
    let yd = ny * rad + u.tangential.x * (r2 + 2.0 * ny * ny) + 2.0 * u.tangential.y * nx * ny;
    let ca = 1.0 + u.tangential.w * ca_sign;
    return vec2<f32>(u.center.x + xd * ca * 0.5, u.center.y + yd * ca * 0.5);
}

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let w = u.dims.x;
    let h = u.dims.y;
    if (gid.x >= w || gid.y >= h) {
        return;
    }
    let u_coord = (f32(gid.x) + 0.5) / f32(w);
    let v_coord = (f32(gid.y) + 0.5) / f32(h);

    let uv_r = distort_uv(u_coord, v_coord, 1.0);
    let uv_g = distort_uv(u_coord, v_coord, 0.0);
    let uv_b = distort_uv(u_coord, v_coord, -1.0);

    let sr = sample_bilinear(uv_r, w, h);
    let sg = sample_bilinear(uv_g, w, h);
    let sb = sample_bilinear(uv_b, w, h);

    var out_px = vec4<f32>(sr.x, sg.y, sb.z, sg.w);
    if ((u.dims.z & 1u) != 0u) {
        let gx = fract(u_coord * 8.0);
        let gy = fract(v_coord * 8.0);
        if (gx < 0.015 || gy < 0.015) {
            out_px = mix(out_px, vec4<f32>(0.15, 0.85, 0.95, 1.0), 0.35);
        }
    }
    dst_pixels[gid.y * w + gid.x] = out_px;
}
"#;

fn sample_bilinear_cpu(src: &LinearImage, u: f32, v: f32) -> LinearPremul {
    if !(0.0..=1.0).contains(&u) || !(0.0..=1.0).contains(&v) || src.width == 0 || src.height == 0 {
        return LinearPremul {
            r: 0.0,
            g: 0.0,
            b: 0.0,
            a: 1.0,
        };
    }
    let fx = u * (src.width.saturating_sub(1)) as f32;
    let fy = v * (src.height.saturating_sub(1)) as f32;
    let x0 = (fx.floor() as u32).min(src.width - 1);
    let y0 = (fy.floor() as u32).min(src.height - 1);
    let x1 = (x0 + 1).min(src.width - 1);
    let y1 = (y0 + 1).min(src.height - 1);
    let tx = fx - x0 as f32;
    let ty = fy - y0 as f32;

    let w = src.width as usize;
    let c00 = src.pixels[y0 as usize * w + x0 as usize];
    let c10 = src.pixels[y0 as usize * w + x1 as usize];
    let c01 = src.pixels[y1 as usize * w + x0 as usize];
    let c11 = src.pixels[y1 as usize * w + x1 as usize];
    let lerp = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let mix = |a: LinearPremul, b: LinearPremul, t: f32| LinearPremul {
        r: lerp(a.r, b.r, t),
        g: lerp(a.g, b.g, t),
        b: lerp(a.b, b.b, t),
        a: lerp(a.a, b.a, t),
    };
    mix(mix(c00, c10, tx), mix(c01, c11, tx), ty)
}

fn fill_rect_alpha(
    canvas: &mut LinearImage,
    x0: u32,
    y0: u32,
    w: u32,
    h: u32,
    color: [f32; 3],
    alpha: f32,
) {
    let x1 = x0.saturating_add(w).min(canvas.width);
    let y1 = y0.saturating_add(h).min(canvas.height);
    let inv = 1.0 - alpha;
    let stride = canvas.width as usize;
    for y in y0.min(canvas.height)..y1 {
        for x in x0.min(canvas.width)..x1 {
            let idx = y as usize * stride + x as usize;
            let mut px = canvas.pixels[idx];
            px.r = px.r * inv + color[0] * alpha;
            px.g = px.g * inv + color[1] * alpha;
            px.b = px.b * inv + color[2] * alpha;
            px.a = px.a.max(alpha);
            canvas.pixels[idx] = px;
        }
    }
}

/// #125: Brown-Conrady レンズ歪み補正・アナモルフィック・R/B 色収差補正（決定論 CPU レンダーパス）
pub fn apply_lens_distortion_v270_pass(canvas: &mut LinearImage, cfg: &LensDistortionConfig) {
    if !cfg.enabled || canvas.width == 0 || canvas.height == 0 {
        return;
    }
    let c = cfg.sanitized();
    let src = canvas.clone();
    let w = canvas.width;
    let h = canvas.height;
    let stride = w as usize;
    let inv_w = 1.0 / w as f32;
    let inv_h = 1.0 / h as f32;

    for y in 0..h {
        let v = (y as f32 + 0.5) * inv_h;
        for x in 0..w {
            let u = (x as f32 + 0.5) * inv_w;
            let (ur, vr) = map_lens_uv_channel(u, v, &c, 1.0);
            let (ug, vg) = map_lens_uv_channel(u, v, &c, 0.0);
            let (ub, vb) = map_lens_uv_channel(u, v, &c, -1.0);

            let pr = sample_bilinear_cpu(&src, ur, vr);
            let pg = sample_bilinear_cpu(&src, ug, vg);
            let pb = sample_bilinear_cpu(&src, ub, vb);

            let mut out = LinearPremul {
                r: pr.r,
                g: pg.g,
                b: pb.b,
                a: pg.a,
            };

            if c.show_calibration_grid {
                let gx = (u * 8.0).fract();
                let gy = (v * 8.0).fract();
                if gx < 0.015 || gy < 0.015 {
                    out.r = out.r * 0.68 + 0.12 * 0.32;
                    out.g = out.g * 0.68 + 0.85 * 0.32;
                    out.b = out.b * 0.68 + 0.95 * 0.32;
                    out.a = 1.0;
                }
            }
            canvas.pixels[y as usize * stride + x as usize] = out;
        }
    }
}

/// #126: マルチバンド・マスタリングコンプ＆True-Peak リミッタ HUD メーター描画
pub fn apply_mastering_dynamics_hud_pass(canvas: &mut LinearImage, cfg: &MasteringDynamicsConfig) {
    if !cfg.enabled || !cfg.show_meter_hud || canvas.width < 64 || canvas.height < 48 {
        return;
    }
    let probe = synthesize_mastering_probe_signal(16_000, 0.12);
    let (_, report) = process_multiband_and_true_peak_limiter(&probe, 16_000, cfg);

    let panel_w = (canvas.width / 4).clamp(44, 180);
    let panel_h = (canvas.height / 6).clamp(28, 84);
    let x0 = canvas.width.saturating_sub(panel_w + 8);
    let y0 = 8;
    fill_rect_alpha(canvas, x0, y0, panel_w, panel_h, [0.04, 0.06, 0.10], 0.80);

    // 3 バンド GR メーター（Low / Mid / High）＋ True-Peak 安全インジケータ
    let bars = [
        (report.low_max_gr_db, [0.22, 0.72, 0.96]),
        (report.mid_max_gr_db, [0.30, 0.88, 0.55]),
        (report.high_max_gr_db, [0.95, 0.76, 0.20]),
        (
            report.limiter_max_gr_db,
            if report.true_peak_compliant {
                [0.20, 0.92, 0.48]
            } else {
                [0.95, 0.22, 0.22]
            },
        ),
    ];
    let row_h = ((panel_h.saturating_sub(8)) / 4).max(3);
    for (idx, (gr_db, color)) in bars.iter().enumerate() {
        let ratio = (gr_db / 12.0).clamp(0.12, 1.0);
        let bw = (((panel_w.saturating_sub(10)) as f32) * ratio).round() as u32;
        let ry = y0 + 4 + (idx as u32) * row_h;
        fill_rect_alpha(
            canvas,
            x0 + 5,
            ry,
            bw.max(4),
            row_h.saturating_sub(2).max(2),
            *color,
            0.90,
        );
    }
}

/// #127: 自動リップシンク音素＆Viseme ライブオーバーレイ HUD パス
pub fn apply_auto_lipsync_viseme_hud_pass(
    canvas: &mut LinearImage,
    scene: &Scene,
    cfg: &AutoLipSyncConfig,
    time: RationalTime,
) {
    if !cfg.enabled || !cfg.show_viseme_hud || canvas.width < 64 || canvas.height < 48 {
        return;
    }
    let report = extract_viseme_timeline_from_scene(scene, cfg);
    let active = sample_viseme_at_time(&report, time.as_seconds() as f32);
    let open = active.map(|s| s.mouth_open).unwrap_or(0.12);
    let round = active.map(|s| s.lip_roundness).unwrap_or(0.25);

    let box_w = (canvas.width / 5).clamp(40, 120);
    let box_h = (canvas.height / 5).clamp(28, 72);
    let x0 = 8;
    let y0 = canvas.height.saturating_sub(box_h + 8);
    fill_rect_alpha(canvas, x0, y0, box_w, box_h, [0.07, 0.05, 0.12], 0.80);

    // 口形インジケータ（開口度＝高さ、丸み＝横幅収縮）
    let mouth_w = (((box_w.saturating_sub(14)) as f32) * (1.0 - round * 0.45))
        .clamp(8.0, box_w as f32) as u32;
    let mouth_h =
        (((box_h.saturating_sub(12)) as f32) * open.max(0.15)).clamp(4.0, box_h as f32) as u32;
    let mx = x0 + (box_w.saturating_sub(mouth_w)) / 2;
    let my = y0 + (box_h.saturating_sub(mouth_h)) / 2;
    fill_rect_alpha(canvas, mx, my, mouth_w, mouth_h, [0.96, 0.42, 0.62], 0.92);
}

/// #128: インタラクティブ動画チャプター進行バー HUD パス
pub fn apply_interactive_chapter_hud_pass(
    canvas: &mut LinearImage,
    scene: &Scene,
    cfg: &InteractiveChapterConfig,
    time: RationalTime,
) {
    if !cfg.enabled || !cfg.show_chapter_hud || canvas.width < 64 || canvas.height < 48 {
        return;
    }
    let report = author_interactive_chapters(scene, cfg);
    if report.chapters.is_empty() {
        return;
    }
    let bar_h = (canvas.height / 24).clamp(4, 12);
    let y0 = canvas.height.saturating_sub(bar_h + 2);
    fill_rect_alpha(
        canvas,
        4,
        y0,
        canvas.width.saturating_sub(8),
        bar_h,
        [0.05, 0.08, 0.12],
        0.78,
    );

    let total = report.total_duration_sec.max(0.1);
    let active_idx = active_chapter_at_time(&report, time)
        .map(|c| c.index)
        .unwrap_or(1);
    let usable_w = canvas.width.saturating_sub(8) as f64;
    for ch in &report.chapters {
        let sx = 4 + ((ch.start_sec / total).clamp(0.0, 1.0) * usable_w).round() as u32;
        let ex = 4 + ((ch.end_sec / total).clamp(0.0, 1.0) * usable_w).round() as u32;
        let seg_w = ex.saturating_sub(sx).saturating_sub(2).max(2);
        let color = if ch.index == active_idx {
            [0.24, 0.86, 0.98]
        } else {
            [0.35, 0.45, 0.58]
        };
        fill_rect_alpha(
            canvas,
            sx,
            y0 + 1,
            seg_w,
            bar_h.saturating_sub(2).max(2),
            color,
            0.92,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hot_shader::validate_wgsl;
    use ve_core::project::{ItemKind, RgbaColor, TextAnimator, TimelineItem};
    use ve_core::time::FrameRate;

    #[test]
    fn v270_25th_wgsl_shader_and_all_four_render_passes_are_deterministic() {
        assert!(
            validate_wgsl(LENS_DISTORTION_V270_WGSL).is_ok(),
            "25th WGSL lens_distortion_v270 must pass naga validation"
        );

        let mut scene = Scene::new("v270", 96, 64, FrameRate::FPS_60);
        scene.layers[0].items.push(TimelineItem::new(
            "Sub",
            RationalTime::ZERO,
            RationalTime::from_seconds(3.0),
            ItemKind::Text {
                content: "あいうえお Hello".to_string(),
                font_family: "sans-serif".to_string(),
                font_size: 20.0,
                color: RgbaColor::WHITE,
                animator: TextAnimator::default(),
            },
        ));

        let mut base = LinearImage::new(
            96,
            64,
            LinearPremul {
                r: 0.25,
                g: 0.35,
                b: 0.45,
                a: 1.0,
            },
        );
        for y in 16..48 {
            for x in 24..72 {
                let idx = y * 96 + x;
                base.pixels[idx] = LinearPremul {
                    r: 0.8,
                    g: 0.5,
                    b: 0.2,
                    a: 1.0,
                };
            }
        }

        let mut a = base.clone();
        let mut b = base.clone();
        let lens = LensDistortionConfig {
            enabled: true,
            ..Default::default()
        };
        let mast = MasteringDynamicsConfig {
            enabled: true,
            ..Default::default()
        };
        let lip = AutoLipSyncConfig {
            enabled: true,
            ..Default::default()
        };
        let chap = InteractiveChapterConfig {
            enabled: true,
            ..Default::default()
        };

        for img in [&mut a, &mut b] {
            apply_lens_distortion_v270_pass(img, &lens);
            apply_mastering_dynamics_hud_pass(img, &mast);
            apply_auto_lipsync_viseme_hud_pass(img, &scene, &lip, RationalTime::from_seconds(0.5));
            apply_interactive_chapter_hud_pass(img, &scene, &chap, RationalTime::from_seconds(0.5));
        }

        assert_eq!(a.pixels, b.pixels);
        assert_ne!(a.pixels, base.pixels);
        assert!(
            a.pixels
                .iter()
                .all(|p| p.r.is_finite() && p.g.is_finite() && p.b.is_finite())
        );
    }
}

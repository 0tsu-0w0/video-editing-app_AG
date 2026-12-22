//! v28.0 (#129〜#132): 26本目の組み込み WGSL シェーダー（時間軸 NLM / エッジ保存デノイズ＆フィルムデグレイン）＋
//! 4 つの決定論レンダリング＆HUD パス。

use crate::color::{LinearImage, LinearPremul};
use ve_core::project::Scene;
use ve_core::v280_denoise_projection_speech_imf::{
    CameraProjectionConfig, SpeechEnhancerConfig, SupplementalImfConfig, TemporalDenoiseConfig,
    build_supplemental_imp_manifest, process_spectral_speech_enhancer, project_camera_parallax_uv,
    synthesize_speech_probe_signal,
};

/// 26本目の組み込み WGSL シェーダー: 時間軸 NLM / エッジ保存バイラテラルデノイズ ＆ フィルムデグレイン Compute パス
pub const TEMPORAL_DENOISE_V280_WGSL: &str = r#"
struct DenoiseUniforms {
    dims: vec4<u32>,    // width, height, flags (bit0=split_hud), temporal_radius
    params: vec4<f32>,  // luma_strength, chroma_strength, edge_sigma, detail_recovery
    extra: vec4<f32>,   // degrain_amount, 0.0, 0.0, 0.0
};

@group(0) @binding(0) var<storage, read> src_pixels: array<vec4<f32>>;
@group(0) @binding(1) var<storage, read_write> dst_pixels: array<vec4<f32>>;
@group(0) @binding(2) var<uniform> u: DenoiseUniforms;

fn rgb_to_ycbcr(c: vec3<f32>) -> vec3<f32> {
    let y = 0.2126 * c.x + 0.7152 * c.y + 0.0722 * c.z;
    let cb = (c.z - y) * 0.5389;
    let cr = (c.x - y) * 0.6350;
    return vec3<f32>(y, cb, cr);
}

fn ycbcr_to_rgb(ycc: vec3<f32>) -> vec3<f32> {
    let r = ycc.x + ycc.z / 0.6350;
    let b = ycc.x + ycc.y / 0.5389;
    let g = (ycc.x - 0.2126 * r - 0.0722 * b) / 0.7152;
    return vec3<f32>(max(r, 0.0), max(g, 0.0), max(b, 0.0));
}

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let w = u.dims.x;
    let h = u.dims.y;
    if (gid.x >= w || gid.y >= h) {
        return;
    }
    let idx = gid.y * w + gid.x;
    let center = src_pixels[idx];
    let c_ycc = rgb_to_ycbcr(center.xyz);

    let inv_2sig2 = 1.0 / max(2.0 * u.params.z * u.params.z, 0.0002);
    var acc_ycc = vec3<f32>(0.0, 0.0, 0.0);
    var w_sum = 0.0;

    for (var dy: i32 = -1; dy <= 1; dy = dy + 1) {
        for (var dx: i32 = -1; dx <= 1; dx = dx + 1) {
            let sx = clamp(i32(gid.x) + dx, 0, i32(w) - 1);
            let sy = clamp(i32(gid.y) + dy, 0, i32(h) - 1);
            let n_px = src_pixels[u32(sy) * w + u32(sx)];
            let n_ycc = rgb_to_ycbcr(n_px.xyz);
            let diff = n_ycc - c_ycc;
            let dist2 = diff.x * diff.x + 0.5 * (diff.y * diff.y + diff.z * diff.z);
            let spatial = select(0.75, 1.0, dx == 0 && dy == 0);
            let wt = exp(-dist2 * inv_2sig2) * spatial;
            acc_ycc = acc_ycc + n_ycc * wt;
            w_sum = w_sum + wt;
        }
    }

    let filt_ycc = acc_ycc / max(w_sum, 0.0001);
    let luma_k = clamp(u.params.x * 0.75 + u.extra.x * 0.25, 0.0, 1.0);
    let chroma_k = clamp(u.params.y, 0.0, 1.0);
    let out_y = mix(c_ycc.x, filt_ycc.x, luma_k) + (c_ycc.x - filt_ycc.x) * (u.params.w * 0.15);
    let out_cb = mix(c_ycc.y, filt_ycc.y, chroma_k);
    let out_cr = mix(c_ycc.z, filt_ycc.z, chroma_k);

    var out_rgb = ycbcr_to_rgb(vec3<f32>(out_y, out_cb, out_cr));
    if ((u.dims.z & 1u) != 0u && gid.x == w / 2u) {
        out_rgb = vec3<f32>(0.20, 0.90, 0.96);
    }
    dst_pixels[idx] = vec4<f32>(out_rgb, center.w);
}
"#;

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

fn sample_bilinear_cpu(src: &LinearImage, u: f32, v: f32) -> LinearPremul {
    if !(0.0..=1.0).contains(&u) || !(0.0..=1.0).contains(&v) || src.width == 0 || src.height == 0 {
        return LinearPremul {
            r: 0.0,
            g: 0.0,
            b: 0.0,
            a: 1.0,
        };
    }
    let fx = u * src.width.saturating_sub(1) as f32;
    let fy = v * src.height.saturating_sub(1) as f32;
    let x0 = (fx.floor() as u32).min(src.width - 1);
    let y0 = (fy.floor() as u32).min(src.height - 1);
    let x1 = (x0 + 1).min(src.width - 1);
    let y1 = (y0 + 1).min(src.height - 1);
    let tx = fx - x0 as f32;
    let ty = fy - y0 as f32;
    let stride = src.width as usize;
    let c00 = src.pixels[y0 as usize * stride + x0 as usize];
    let c10 = src.pixels[y0 as usize * stride + x1 as usize];
    let c01 = src.pixels[y1 as usize * stride + x0 as usize];
    let c11 = src.pixels[y1 as usize * stride + x1 as usize];
    let lerp = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let mix = |a: LinearPremul, b: LinearPremul, t: f32| LinearPremul {
        r: lerp(a.r, b.r, t),
        g: lerp(a.g, b.g, t),
        b: lerp(a.b, b.b, t),
        a: lerp(a.a, b.a, t),
    };
    mix(mix(c00, c10, tx), mix(c01, c11, tx), ty)
}

fn rgb_to_ycc(r: f32, g: f32, b: f32) -> (f32, f32, f32) {
    let y = 0.2126 * r + 0.7152 * g + 0.0722 * b;
    let cb = (b - y) * 0.5389;
    let cr = (r - y) * 0.6350;
    (y, cb, cr)
}

fn ycc_to_rgb(y: f32, cb: f32, cr: f32) -> (f32, f32, f32) {
    let r = (y + cr / 0.6350).max(0.0);
    let b = (y + cb / 0.5389).max(0.0);
    let g = ((y - 0.2126 * r - 0.0722 * b) / 0.7152).max(0.0);
    (r, g, b)
}

/// #129: 時間軸 NLM / エッジ保存バイラテラルデノイズ＆フィルムデグレイン決定論 CPU パス
pub fn apply_temporal_denoise_v280_pass(canvas: &mut LinearImage, cfg: &TemporalDenoiseConfig) {
    if !cfg.enabled || canvas.width == 0 || canvas.height == 0 {
        return;
    }
    let c = cfg.sanitized();
    let src = canvas.clone();
    let w = canvas.width as usize;
    let h = canvas.height as usize;
    let inv_2sig2 = 1.0 / (2.0 * c.edge_preserve_sigma * c.edge_preserve_sigma).max(2e-4);
    let luma_k = (c.luma_strength * 0.75 + c.degrain_amount * 0.25).clamp(0.0, 1.0);
    let chroma_k = c.chroma_strength;

    for y in 0..h {
        for x in 0..w {
            let center = src.pixels[y * w + x];
            let (cy, ccb, ccr) = rgb_to_ycc(center.r, center.g, center.b);
            let mut ay = 0.0_f32;
            let mut acb = 0.0_f32;
            let mut acr = 0.0_f32;
            let mut wsum = 0.0_f32;

            for dy in -1_isize..=1 {
                let sy = (y as isize + dy).clamp(0, (h - 1) as isize) as usize;
                for dx in -1_isize..=1 {
                    let sx = (x as isize + dx).clamp(0, (w - 1) as isize) as usize;
                    let np = src.pixels[sy * w + sx];
                    let (ny, ncb, ncr) = rgb_to_ycc(np.r, np.g, np.b);
                    let dy_v = ny - cy;
                    let dcb = ncb - ccb;
                    let dcr = ncr - ccr;
                    let d2 = dy_v * dy_v + 0.5 * (dcb * dcb + dcr * dcr);
                    let spatial = if dx == 0 && dy == 0 { 1.0 } else { 0.75 };
                    let wt = (-d2 * inv_2sig2).exp() * spatial;
                    ay += ny * wt;
                    acb += ncb * wt;
                    acr += ncr * wt;
                    wsum += wt;
                }
            }

            let inv_w = 1.0 / wsum.max(1e-5);
            let fy = ay * inv_w;
            let fcb = acb * inv_w;
            let fcr = acr * inv_w;

            let oy = cy + (fy - cy) * luma_k + (cy - fy) * (c.detail_recovery * 0.15);
            let ocb = ccb + (fcb - ccb) * chroma_k;
            let ocr = ccr + (fcr - ccr) * chroma_k;
            let (r, g, b) = ycc_to_rgb(oy, ocb, ocr);

            canvas.pixels[y * w + x] = LinearPremul {
                r,
                g,
                b,
                a: center.a,
            };
        }
    }

    if c.show_split_hud && canvas.width >= 32 {
        let mid_x = canvas.width / 2;
        fill_rect_alpha(canvas, mid_x, 0, 1, canvas.height, [0.20, 0.90, 0.96], 0.72);
    }
}

/// #130: 3D カメラプロジェクション＆マットペインティング多層パララックス合成パス
pub fn apply_camera_projection_v280_pass(canvas: &mut LinearImage, cfg: &CameraProjectionConfig) {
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
            // 上部=遠景(空)、下部＋高輝度前景=近景の擬似深度マップで決定論 2.5D パララックスを適用
            let orig = src.pixels[y as usize * stride + x as usize];
            let luma = (0.2126 * orig.r + 0.7152 * orig.g + 0.0722 * orig.b).clamp(0.0, 1.0);
            let depth_01 = ((1.0 - v) * 0.65 + (1.0 - luma) * 0.35).clamp(0.0, 1.0);
            let (su, sv) = project_camera_parallax_uv(u, v, depth_01, &c);
            canvas.pixels[y as usize * stride + x as usize] = sample_bilinear_cpu(&src, su, sv);
        }
    }

    if c.show_frustum_hud && w >= 48 && h >= 32 {
        // 3D プロジェクション視野錐台ガイド枠（四隅インジケータ）
        let m = 6;
        let len = (w / 10).clamp(8, 24);
        fill_rect_alpha(canvas, m, m, len, 2, [0.98, 0.78, 0.22], 0.85);
        fill_rect_alpha(
            canvas,
            w.saturating_sub(m + len),
            m,
            len,
            2,
            [0.98, 0.78, 0.22],
            0.85,
        );
        fill_rect_alpha(
            canvas,
            m,
            h.saturating_sub(m + 2),
            len,
            2,
            [0.98, 0.78, 0.22],
            0.85,
        );
        fill_rect_alpha(
            canvas,
            w.saturating_sub(m + len),
            h.saturating_sub(m + 2),
            len,
            2,
            [0.98, 0.78, 0.22],
            0.85,
        );
    }
}

/// #131: 対話・ナレーションノイズ除去＆デエッサー／デリバーブ HUD パス
pub fn apply_speech_enhancer_hud_pass(canvas: &mut LinearImage, cfg: &SpeechEnhancerConfig) {
    if !cfg.enabled || !cfg.show_speech_hud || canvas.width < 64 || canvas.height < 48 {
        return;
    }
    let probe = synthesize_speech_probe_signal(16_000, 0.15);
    let (_, rep) = process_spectral_speech_enhancer(&probe, 16_000, cfg);

    let bw = (canvas.width / 4).clamp(44, 170);
    let bh = (canvas.height / 7).clamp(24, 68);
    let x0 = 8;
    let y0 = 8;
    fill_rect_alpha(canvas, x0, y0, bw, bh, [0.05, 0.08, 0.13], 0.82);

    let metrics = [
        (
            (rep.snr_improvement_db / 24.0).clamp(0.15, 1.0),
            [0.22, 0.90, 0.56],
        ),
        (
            (rep.deesser_max_gr_db / 12.0).clamp(0.12, 1.0),
            [0.96, 0.62, 0.22],
        ),
        (
            (rep.dereverb_tail_reduction_pct / 80.0).clamp(0.12, 1.0),
            [0.35, 0.76, 0.98],
        ),
    ];
    let row_h = ((bh.saturating_sub(6)) / 3).max(3);
    for (idx, (ratio, col)) in metrics.iter().enumerate() {
        let fw = (((bw.saturating_sub(10)) as f32) * ratio).round() as u32;
        let ry = y0 + 3 + (idx as u32) * row_h;
        fill_rect_alpha(
            canvas,
            x0 + 5,
            ry,
            fw.max(4),
            row_h.saturating_sub(2).max(2),
            *col,
            0.90,
        );
    }
}

/// #132: Supplemental IMP（IMF/CPL 差分パッケージング）検証バッジ HUD パス
pub fn apply_supplemental_imf_hud_pass(
    canvas: &mut LinearImage,
    scene: &Scene,
    cfg: &SupplementalImfConfig,
) {
    if !cfg.enabled || !cfg.show_imf_hud || canvas.width < 64 || canvas.height < 48 {
        return;
    }
    let rep = build_supplemental_imp_manifest(scene, cfg);
    let bw = (canvas.width / 4).clamp(44, 160);
    let bh = (canvas.height / 9).clamp(16, 40);
    let x0 = canvas.width.saturating_sub(bw + 8);
    let y0 = canvas.height.saturating_sub(bh + 18);
    fill_rect_alpha(canvas, x0, y0, bw, bh, [0.06, 0.07, 0.12], 0.82);

    let saved_ratio = (rep.bandwidth_saved_pct / 100.0).clamp(0.1, 1.0);
    let col = if rep.roundtrip_valid {
        [0.24, 0.88, 0.64]
    } else {
        [0.95, 0.25, 0.25]
    };
    let fw = (((bw.saturating_sub(10)) as f32) * saved_ratio).round() as u32;
    fill_rect_alpha(
        canvas,
        x0 + 5,
        y0 + 4,
        fw.max(6),
        bh.saturating_sub(8).max(4),
        col,
        0.92,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hot_shader::validate_wgsl;
    use ve_core::time::FrameRate;

    #[test]
    fn v280_26th_wgsl_shader_and_all_four_render_passes_are_deterministic() {
        assert!(
            validate_wgsl(TEMPORAL_DENOISE_V280_WGSL).is_ok(),
            "26th WGSL temporal_denoise_v280 must pass naga validation"
        );

        let scene = Scene::new("v280", 96, 64, FrameRate::FPS_24);
        let mut base = LinearImage::new(
            96,
            64,
            LinearPremul {
                r: 0.22,
                g: 0.30,
                b: 0.42,
                a: 1.0,
            },
        );
        for y in 12..52 {
            for x in 18..78 {
                let jitter = (((x * 31 + y * 17) % 11) as f32 - 5.0) * 0.025;
                base.pixels[y * 96 + x] = LinearPremul {
                    r: (0.72 + jitter).clamp(0.0, 1.0),
                    g: (0.48 - jitter).clamp(0.0, 1.0),
                    b: (0.28 + jitter * 0.5).clamp(0.0, 1.0),
                    a: 1.0,
                };
            }
        }

        let den = TemporalDenoiseConfig {
            enabled: true,
            ..Default::default()
        };
        let proj = CameraProjectionConfig {
            enabled: true,
            ..Default::default()
        };
        let sp = SpeechEnhancerConfig {
            enabled: true,
            ..Default::default()
        };
        let imf = SupplementalImfConfig {
            enabled: true,
            ..Default::default()
        };

        let mut a = base.clone();
        let mut b = base.clone();
        for img in [&mut a, &mut b] {
            apply_temporal_denoise_v280_pass(img, &den);
            apply_camera_projection_v280_pass(img, &proj);
            apply_speech_enhancer_hud_pass(img, &sp);
            apply_supplemental_imf_hud_pass(img, &scene, &imf);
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

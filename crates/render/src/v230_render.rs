//! v23.0 レンダリングパス群 ＆ 第 21 本目組み込み WGSL Compute シェーダー（#109〜#112）
//!
//! - **#109**: `SPATIAL_STEREO_V230_WGSL`（第 21 本目の組み込み WGSL Compute シェーダー）＆ `apply_spatial_video_stereo_pass`（Side-by-Side / Over-Under / Anaglyph / MV-HEVC 視差合成＆コンフォートゾーン HUD）
//! - **#110**: `apply_aces20_ocio_drt_pass`（ACES 2.0 JMh 知覚色域圧縮＋トーンカーブ＋OCIO v2 HUD）
//! - **#111**: `apply_music_stem_mixer_hud_pass`（4-Stem Vocals/Drums/Bass/Other ミキサーメーター HUD）
//! - **#112**: `apply_film_print_lab_pass`（16mm/35mm/65mm 3 層乳剤グレイン・赤層ハレーション・ゲートウィーブ＆光学ビネット）
//!
//! Pure Rust・ゼロ `unsafe`・追加外部依存ゼロ・完全オフライン決定論実装。

use ve_core::{
    Aces20ColorConfig, FilmPrintLabConfig, FilmStockEmulation, MusicStemMixerConfig,
    SpatialStereoMvHevcConfig, StereoProjectionLayout, analyze_spatial_video_comfort_zone,
    compute_film_gate_weave_offset, evaluate_aces20_drt_pixel,
};

use crate::{LinearImage, LinearPremul};

/// v23.0 #109: 第 21 本目の組み込み WGSL Compute シェーダー —
/// Spatial Video / MV-HEVC ステレオ視差合成＆コンフォートゾーン・セーフウィンドウ解析
pub const SPATIAL_STEREO_V230_WGSL: &str = r#"
struct SpatialStereoParams {
    width: u32,
    height: u32,
    layout_mode: u32,
    disparity_px: f32,
    comfort_passed: u32,
    show_hud: u32,
    _pad0: u32,
    _pad1: u32,
};

@group(0) @binding(0) var<storage, read> src_pixels: array<vec4<f32>>;
@group(0) @binding(1) var<storage, read_write> dst_pixels: array<vec4<f32>>;
@group(0) @binding(2) var<uniform> params: SpatialStereoParams;

fn sample_clamped(x: i32, y: i32) -> vec4<f32> {
    let cx = clamp(x, 0, i32(params.width) - 1);
    let cy = clamp(y, 0, i32(params.height) - 1);
    return src_pixels[u32(cy) * params.width + u32(cx)];
}

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= params.width || gid.y >= params.height) {
        return;
    }
    let idx = gid.y * params.width + gid.x;
    let w = i32(params.width);
    let h = i32(params.height);
    let x = i32(gid.x);
    let y = i32(gid.y);
    let shift = i32(round(params.disparity_px));

    var out_px = src_pixels[idx];
    if (params.layout_mode == 0u) {
        // Side-by-Side
        let half_w = max(w / 2, 1);
        if (x < half_w) {
            out_px = sample_clamped(x * 2, y);
        } else {
            let rx = (x - half_w) * 2 - shift;
            out_px = sample_clamped(rx, y);
        }
    } else if (params.layout_mode == 1u) {
        // Over-Under
        let half_h = max(h / 2, 1);
        if (y < half_h) {
            out_px = sample_clamped(x, y * 2);
        } else {
            out_px = sample_clamped(x - shift, (y - half_h) * 2);
        }
    } else {
        // Anaglyph / MV-HEVC Stereo Preview
        let left_px = sample_clamped(x, y);
        let right_px = sample_clamped(x - shift, y);
        out_px = vec4<f32>(left_px.r, right_px.g, right_px.b, max(left_px.a, right_px.a));
    }

    if (params.show_hud != 0u && gid.y < 6u) {
        let badge = select(vec3<f32>(0.95, 0.25, 0.20), vec3<f32>(0.15, 0.90, 0.55), params.comfort_passed != 0u);
        out_px = vec4<f32>(mix(out_px.rgb, badge, 0.72), 1.0);
    }
    dst_pixels[idx] = out_px;
}
"#;

#[inline]
fn blend_pixel(px: &mut LinearPremul, r: f32, g: f32, b: f32, alpha: f32) {
    let a = alpha.clamp(0.0, 1.0);
    px.r = (px.r * (1.0 - a) + r * a).clamp(0.0, 2.0);
    px.g = (px.g * (1.0 - a) + g * a).clamp(0.0, 2.0);
    px.b = (px.b * (1.0 - a) + b * a).clamp(0.0, 2.0);
    px.a = px.a.max(a).clamp(0.0, 1.0);
}

#[inline]
fn fill_rect(img: &mut LinearImage, rect: [usize; 4], rgba: [f32; 4]) {
    let [x0, y0, x1, y1] = rect;
    let [r, g, b, alpha] = rgba;
    let w = img.width as usize;
    let h = img.height as usize;
    let xe = x1.min(w);
    let ye = y1.min(h);
    for y in y0.min(ye)..ye {
        let row = y * w;
        for x in x0.min(xe)..xe {
            blend_pixel(&mut img.pixels[row + x], r, g, b, alpha);
        }
    }
}

#[inline]
fn sample_clamped(src: &[LinearPremul], w: usize, h: usize, x: isize, y: isize) -> LinearPremul {
    let cx = x.clamp(0, (w.saturating_sub(1)) as isize) as usize;
    let cy = y.clamp(0, (h.saturating_sub(1)) as isize) as usize;
    src[cy * w + cx]
}

/// #109: Spatial Video / MV-HEVC ステレオ視差合成＆コンフォートゾーン HUD パス
pub fn apply_spatial_video_stereo_pass(img: &mut LinearImage, cfg: &SpatialStereoMvHevcConfig) {
    if !cfg.enabled || img.width < 4 || img.height < 4 {
        return;
    }
    let w = img.width as usize;
    let h = img.height as usize;
    let report = analyze_spatial_video_comfort_zone(cfg, img.width, img.height);
    let shift = report.clamped_disparity_px.round() as isize;
    let src = img.pixels.clone();

    match cfg.layout {
        StereoProjectionLayout::SideBySide => {
            let half_w = (w / 2).max(1);
            for y in 0..h {
                let row = y * w;
                for x in 0..w {
                    if x < half_w {
                        img.pixels[row + x] =
                            sample_clamped(&src, w, h, (x * 2) as isize, y as isize);
                    } else {
                        let rx = ((x - half_w) * 2) as isize - shift;
                        img.pixels[row + x] = sample_clamped(&src, w, h, rx, y as isize);
                    }
                }
            }
        }
        StereoProjectionLayout::OverUnder => {
            let half_h = (h / 2).max(1);
            for y in 0..h {
                let row = y * w;
                for x in 0..w {
                    if y < half_h {
                        img.pixels[row + x] =
                            sample_clamped(&src, w, h, x as isize, (y * 2) as isize);
                    } else {
                        img.pixels[row + x] = sample_clamped(
                            &src,
                            w,
                            h,
                            x as isize - shift,
                            ((y - half_h) * 2) as isize,
                        );
                    }
                }
            }
        }
        StereoProjectionLayout::AnaglyphRedCyan | StereoProjectionLayout::MvHevcSpatial => {
            for y in 0..h {
                let row = y * w;
                for x in 0..w {
                    let left = sample_clamped(&src, w, h, x as isize, y as isize);
                    let right = sample_clamped(&src, w, h, x as isize - shift, y as isize);
                    img.pixels[row + x] = LinearPremul {
                        r: left.r,
                        g: right.g,
                        b: right.b,
                        a: left.a.max(right.a),
                    };
                }
            }
        }
    }

    if cfg.show_disparity_hud {
        let bar_h = (h / 18).clamp(4, 14);
        let (cr, cg, cb) = if report.comfort_zone_passed {
            (0.12, 0.88, 0.54)
        } else {
            (0.95, 0.28, 0.18)
        };
        fill_rect(img, [4, 4, (w / 3).max(24), 4 + bar_h], [cr, cg, cb, 0.78]);
    }
}

/// #110: OpenColorIO v2 & ACES 2.0 Output Transform（JMh 知覚色域圧縮 / DRT）パス
pub fn apply_aces20_ocio_drt_pass(img: &mut LinearImage, cfg: &Aces20ColorConfig) {
    if !cfg.enabled || img.pixels.is_empty() {
        return;
    }
    for px in &mut img.pixels {
        let (r, g, b) = evaluate_aces20_drt_pixel(px.r, px.g, px.b, cfg);
        px.r = r;
        px.g = g;
        px.b = b;
    }

    if cfg.show_ocio_hud && img.width >= 32 && img.height >= 24 {
        let w = img.width as usize;
        let h = img.height as usize;
        let x0 = w.saturating_sub((w / 4).max(28) + 4);
        let y0 = 4;
        let y1 = y0 + (h / 20).clamp(4, 12);
        fill_rect(
            img,
            [x0, y0, w.saturating_sub(4), y1],
            [0.20, 0.62, 0.96, 0.75],
        );
    }
}

/// #111: 4-Stem 音楽分離ミキサー（Vocals / Drums / Bass / Other）レベルバー HUD パス
pub fn apply_music_stem_mixer_hud_pass(img: &mut LinearImage, cfg: &MusicStemMixerConfig) {
    if !cfg.enabled || !cfg.show_stem_hud || img.width < 32 || img.height < 24 {
        return;
    }
    let w = img.width as usize;
    let h = img.height as usize;
    let panel_w = (w / 4).clamp(28, 120);
    let panel_h = (h / 5).clamp(16, 48);
    let x0 = 6;
    let y0 = h.saturating_sub(panel_h + 6);
    fill_rect(
        img,
        [x0, y0, x0 + panel_w, y0 + panel_h],
        [0.04, 0.06, 0.10, 0.72],
    );

    let gains = [
        (cfg.vocals_gain.clamp(0.0, 2.0) * 0.5, (0.95, 0.42, 0.68)),
        (cfg.drums_gain.clamp(0.0, 2.0) * 0.5, (0.98, 0.68, 0.18)),
        (cfg.bass_gain.clamp(0.0, 2.0) * 0.5, (0.28, 0.85, 0.46)),
        (cfg.other_gain.clamp(0.0, 2.0) * 0.5, (0.30, 0.72, 0.98)),
    ];
    let col_w = ((panel_w.saturating_sub(10)) / 4).max(3);
    for (idx, (norm, (r, g, b))) in gains.iter().enumerate() {
        let bx0 = x0 + 4 + idx * (col_w + 1);
        let max_bh = panel_h.saturating_sub(6).max(2);
        let bh = ((max_bh as f32) * (*norm).clamp(0.08, 1.0)).round() as usize;
        let by0 = y0 + panel_h.saturating_sub(3 + bh);
        let by1 = y0 + panel_h.saturating_sub(3);
        fill_rect(img, [bx0, by0, bx0 + col_w, by1], [*r, *g, *b, 0.88]);
    }
}

/// 決定論ハッシュ乱数（-1.0 ..= 1.0）
#[inline]
fn det_grain_noise(x: u32, y: u32, frame: u64, channel: u32, seed: u64) -> f32 {
    let mut v = (x as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ (y as u64).wrapping_mul(0xBF58_476D_1CE4_E5B9)
        ^ frame.wrapping_mul(0x94D0_49BB_1331_11EB)
        ^ ((channel as u64) << 48)
        ^ seed;
    v ^= v >> 30;
    v = v.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    v ^= v >> 27;
    v = v.wrapping_mul(0x94D0_49BB_1331_11EB);
    v ^= v >> 31;
    let u = ((v >> 40) as f32) / ((1u32 << 24) as f32);
    u * 2.0 - 1.0
}

/// #112: アナログ 16mm/35mm/65mm フィルム物理（ゲートウィーブ・赤層ハレーション・3 層乳剤グレイン・ビネット）パス
pub fn apply_film_print_lab_pass(
    img: &mut LinearImage,
    cfg: &FilmPrintLabConfig,
    frame_index: u64,
) {
    if !cfg.enabled || img.width < 4 || img.height < 4 {
        return;
    }
    let w = img.width as usize;
    let h = img.height as usize;
    let (dx, dy) = compute_film_gate_weave_offset(cfg, frame_index);
    let idx_dx = dx.round() as isize;
    let idx_dy = dy.round() as isize;
    let src = img.pixels.clone();

    let (gr, gg, gb) = cfg.stock.emulsion_grain_ratios();
    let grain_amp = cfg.grain_amount.clamp(0.0, 1.0) * 0.085;
    let halation = cfg.halation_amount.clamp(0.0, 1.0);
    let vig = cfg.optical_vignette.clamp(0.0, 0.6);
    let is_mono = cfg.stock == FilmStockEmulation::IlfordHp5Mono;
    let cx = (w as f32) * 0.5;
    let cy = (h as f32) * 0.5;
    let max_r2 = (cx * cx + cy * cy).max(1.0);

    for y in 0..h {
        let row = y * w;
        let ny = (y as f32) - cy;
        for x in 0..w {
            let base = sample_clamped(&src, w, h, x as isize + idx_dx, y as isize + idx_dy);

            // 赤層ハレーション：近傍 4 方向の高輝度漏れ込みを赤〜橙へ拡散
            let mut r = base.r;
            let mut g = base.g;
            let mut b = base.b;
            if halation > 1e-4 {
                let n1 = sample_clamped(&src, w, h, x as isize - 2, y as isize);
                let n2 = sample_clamped(&src, w, h, x as isize + 2, y as isize);
                let n3 = sample_clamped(&src, w, h, x as isize, y as isize - 2);
                let n4 = sample_clamped(&src, w, h, x as isize, y as isize + 2);
                let avg_luma = ((n1.r + n2.r + n3.r + n4.r) * 0.25).max(0.0);
                let excess = (avg_luma - 0.55).max(0.0);
                r += excess * halation * 0.42;
                g += excess * halation * 0.14;
            }

            // 3 層乳剤グレイン（ミッドトーン最大分布）
            if grain_amp > 1e-5 {
                let luma = (0.2126 * r + 0.7152 * g + 0.0722 * b).clamp(0.0, 1.0);
                let mid_weight = 1.0 - (2.0 * luma - 1.0).abs() * 0.55;
                let nr =
                    det_grain_noise(x as u32, y as u32, frame_index, 0, cfg.deterministic_seed);
                let ng =
                    det_grain_noise(x as u32, y as u32, frame_index, 1, cfg.deterministic_seed);
                let nb =
                    det_grain_noise(x as u32, y as u32, frame_index, 2, cfg.deterministic_seed);
                r += nr * grain_amp * gr * mid_weight;
                g += ng * grain_amp * gg * mid_weight;
                b += nb * grain_amp * gb * mid_weight;
            }

            // 光学ビネット（cos^2 周辺減光）
            if vig > 1e-5 {
                let nx = (x as f32) - cx;
                let r2_norm = ((nx * nx + ny * ny) / max_r2).clamp(0.0, 1.0);
                let atten = (1.0 - vig * r2_norm).clamp(0.25, 1.0);
                r *= atten;
                g *= atten;
                b *= atten;
            }

            if is_mono {
                let y_mono = (0.299 * r + 0.587 * g + 0.114 * b).clamp(0.0, 1.0);
                r = y_mono;
                g = y_mono;
                b = y_mono;
            }

            img.pixels[row + x] = LinearPremul {
                r: r.clamp(0.0, 1.5),
                g: g.clamp(0.0, 1.5),
                b: b.clamp(0.0, 1.5),
                a: base.a,
            };
        }
    }

    if cfg.show_lab_hud && w >= 32 && h >= 24 {
        let bar_w = (w / 5).clamp(22, 84);
        let bar_h = (h / 20).clamp(4, 12);
        fill_rect(
            img,
            [
                w.saturating_sub(bar_w + 6),
                h.saturating_sub(bar_h + 6),
                w.saturating_sub(6),
                h.saturating_sub(6),
            ],
            [0.94, 0.62, 0.18, 0.80],
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hot_shader::validate_wgsl;

    #[test]
    fn v230_21st_wgsl_shader_and_all_four_render_passes_are_deterministic() {
        validate_wgsl(SPATIAL_STEREO_V230_WGSL)
            .expect("21st WGSL shader SPATIAL_STEREO_V230_WGSL must validate");

        let mut img_a = LinearImage::new(
            160,
            96,
            LinearPremul {
                r: 0.32,
                g: 0.45,
                b: 0.62,
                a: 1.0,
            },
        );
        // 高輝度パッチを配置してハレーション・視差・DRT が確実に発火するようにする
        fill_rect(&mut img_a, [50, 24, 110, 72], [1.4, 0.9, 0.4, 1.0]);
        let mut img_b = img_a.clone();
        let before = img_a.pixels.clone();

        let spatial_cfg = SpatialStereoMvHevcConfig {
            enabled: true,
            layout: StereoProjectionLayout::AnaglyphRedCyan,
            ..Default::default()
        };
        let aces_cfg = Aces20ColorConfig {
            enabled: true,
            ..Default::default()
        };
        let stem_cfg = MusicStemMixerConfig {
            enabled: true,
            ..Default::default()
        };
        let film_cfg = FilmPrintLabConfig {
            enabled: true,
            ..Default::default()
        };

        for img in [&mut img_a, &mut img_b] {
            apply_aces20_ocio_drt_pass(img, &aces_cfg);
            apply_film_print_lab_pass(img, &film_cfg, 12);
            apply_spatial_video_stereo_pass(img, &spatial_cfg);
            apply_music_stem_mixer_hud_pass(img, &stem_cfg);
        }

        assert_eq!(
            img_a.pixels, img_b.pixels,
            "v23.0 render passes must be bit-for-bit deterministic"
        );
        assert_ne!(
            img_a.pixels, before,
            "v23.0 render passes must visibly transform frame"
        );
        assert!(
            img_a
                .pixels
                .iter()
                .all(|p| p.r.is_finite() && p.g.is_finite() && p.b.is_finite() && p.a.is_finite())
        );
    }
}

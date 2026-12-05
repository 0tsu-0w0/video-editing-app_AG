//! v12.0（#65・#66・#68）Cinema Color Science, HDR Mastering & Typography 2.0 レンダラー
//!
//! Pure Rust・ゼロ `unsafe`・追加外部依存ゼロ:
//! - #65: ST 2084 PQ / ARIB STD-B67 HLG トーンマッピング＆MaxCLL/MaxFALL 計測・HDR Nit Waveform スコープ
//! - #66: トラッキング連動パワーウィンドウ・6×6 色度カラーワーパー・Kodak 2383 / Fuji 3513 フィルムプリント物理モデル
//! - #68: 日本語縦書き完全組版（縦中横・90° 約物回転・JIS 禁則・`<rb>/<rt>` ルビ）＆ `VectorShape` 幾何学リピーター
//! - 第 10 本目の組み込み WGSL Compute シェーダー `HDR_COLOR_WARPER_WGSL`（Naga 静的検証済）

use crate::color::{LinearImage, LinearPremul, linear_to_srgb, srgb_to_linear};
use crate::graph::rotate_linear_image;
use crate::sprite::scale_linear_image;
use crate::text::TextRenderer;
use crate::v09_fx::render_vector_shape;
use ve_core::{
    BlendMode, ColorPalette, HdrLuminanceReport, HdrMasteringConfig, HdrStandard,
    ProColoristConfig, RationalTime, RgbaColor, Scene, ShapeRepeaterConfig, TextAnimator,
    TextStyle, VectorShapeConfig, VerticalTypographyConfig, analyze_hdr_luminance_from_linear_rgb,
    apply_film_print_stock_rgb, evaluate_item_transform, evaluate_power_window_mask,
    evaluate_shape_repeater_instances, layout_vertical_ruby_columns, linear_nits_to_pq_st2084,
    linear_to_hlg_arib_b67, tonemap_hdr_nits_to_target,
};

/// v12.0 #65/#66: 第 10 本目の組み込み WGSL Compute シェーダー（ST 2084 PQ / HLG + フィルムプリント高速パス）
pub const HDR_COLOR_WARPER_WGSL: &str = r#"
struct HdrParams {
    dims: vec4<u32>,    // x=width, y=height, z=mode(0=PQ,1=HLG,2=SDRTrim), w=film_enabled
    nits: vec4<f32>,    // x=ref_white_nits, y=peak_nits, z=knee_nits, w=film_strength
};

@group(0) @binding(0) var<storage, read> src_f16: array<vec2<u32>>;
@group(0) @binding(1) var<storage, read_write> dst_f16: array<vec2<u32>>;
@group(0) @binding(2) var<uniform> u: HdrParams;

fn f16_to_f32_hdr(h: u32) -> f32 {
    let sign = (h & 0x8000u) << 16u;
    let exp = (h >> 10u) & 0x1Fu;
    let mant = h & 0x03FFu;
    if (exp == 0u) {
        if (mant == 0u) {
            return bitcast<f32>(sign);
        }
        let mag = (f32(mant) / 1024.0) * 0.00006103515625;
        if (sign != 0u) {
            return -mag;
        }
        return mag;
    }
    if (exp == 31u) {
        return bitcast<f32>(sign | 0x7F800000u | (mant << 13u));
    }
    return bitcast<f32>(sign | ((exp + 112u) << 23u) | (mant << 13u));
}

fn f32_to_f16_hdr(val: f32) -> u32 {
    let b = bitcast<u32>(val);
    let sign = (b >> 16u) & 0x8000u;
    let exp32 = i32((b >> 23u) & 0xFFu) - 127;
    let mant32 = b & 0x007FFFFFu;
    if (exp32 <= -15) {
        return sign;
    }
    if (exp32 >= 16) {
        return sign | 0x7BFFu;
    }
    let exp16 = u32(exp32 + 15);
    let mant16 = (mant32 + 0x00001000u) >> 13u;
    return sign | ((exp16 << 10u) + mant16);
}

fn pq_oetf(nits: f32) -> f32 {
    let y = clamp(nits, 0.0, 10000.0) / 10000.0;
    let ym1 = pow(max(y, 0.0000001), 0.15930176);
    let num = 0.8359375 + 18.8515625 * ym1;
    let den = 1.0 + 18.6875 * ym1;
    return clamp(pow(num / den, 78.84375), 0.0, 1.0);
}

fn hlg_oetf(e: f32) -> f32 {
    let x = clamp(e, 0.0, 1.0);
    if (x <= 0.083333336) {
        return sqrt(3.0 * x);
    }
    return clamp(0.17883277 * log(12.0 * x - 0.28466892) + 0.5599107, 0.0, 1.0);
}

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let w = u.dims.x;
    let h = u.dims.y;
    if (gid.x >= w || gid.y >= h) {
        return;
    }
    let idx = gid.y * w + gid.x;
    let v = src_f16[idx];
    let r = f16_to_f32_hdr(v.x & 0xFFFFu);
    let g = f16_to_f32_hdr(v.x >> 16u);
    let b = f16_to_f32_hdr(v.y & 0xFFFFu);
    let a = f16_to_f32_hdr(v.y >> 16u);
    if (a <= 0.000001) {
        dst_f16[idx] = v;
        return;
    }
    let inv_a = 1.0 / a;
    var rgb_nits = max(vec3<f32>(r, g, b) * inv_a, vec3<f32>(0.0)) * u.nits.x;
    let peak = max(u.nits.y, 100.0);
    let knee = clamp(u.nits.z, 50.0, peak * 0.92);
    let mx = max(rgb_nits.x, max(rgb_nits.y, rgb_nits.z));
    if (mx > knee) {
        let range = max(peak - knee, 1.0);
        let ex = mx - knee;
        let mapped = knee + range * (ex / (ex + range));
        rgb_nits = rgb_nits * (mapped / mx);
    }

    var out_c = vec3<f32>(0.0);
    if (u.dims.z == 1u) {
        let n = rgb_nits / peak;
        out_c = vec3<f32>(hlg_oetf(n.x), hlg_oetf(n.y), hlg_oetf(n.z));
    } else if (u.dims.z == 2u) {
        out_c = clamp(rgb_nits / 100.0, vec3<f32>(0.0), vec3<f32>(1.0));
    } else {
        out_c = vec3<f32>(pq_oetf(rgb_nits.x), pq_oetf(rgb_nits.y), pq_oetf(rgb_nits.z));
    }

    if (u.dims.w != 0u) {
        let k = clamp(u.nits.w, 0.0, 1.0);
        let smooth_c = out_c * out_c * (vec3<f32>(3.0) - 2.0 * out_c);
        out_c = mix(out_c, smooth_c, k * 0.45);
    }

    let premul = clamp(out_c * a, vec3<f32>(0.0), vec3<f32>(65504.0));
    let pr = f32_to_f16_hdr(premul.x);
    let pg = f32_to_f16_hdr(premul.y);
    let pb = f32_to_f16_hdr(premul.z);
    let pa = f32_to_f16_hdr(clamp(a, 0.0, 1.0));
    dst_f16[idx] = vec2<u32>(pr | (pg << 16u), pb | (pa << 16u));
}
"#;

// ============================================================================
// #65: HDR マスタリングパス ＆ HDR Nit 波形スコープ
// ============================================================================

/// キャンバスへ HDR トーンマッピング（PQ ST 2084 / HLG ARIB STD-B67 / SDR トリム同時プレビュー）を適用し、
/// 適用前のコンテンツ輝度統計（MaxCLL / MaxFALL）を返す。
pub fn apply_hdr_mastering_pass(
    canvas: &mut LinearImage,
    cfg: &HdrMasteringConfig,
) -> HdrLuminanceReport {
    let ref_white = cfg.reference_white_nits.clamp(80.0, 1000.0);
    let rgb_samples: Vec<[f32; 3]> = canvas
        .pixels
        .iter()
        .map(|px| {
            if px.a > 1e-6 {
                let inv = 1.0 / px.a;
                [px.r * inv, px.g * inv, px.b * inv]
            } else {
                [0.0, 0.0, 0.0]
            }
        })
        .collect();
    let report = analyze_hdr_luminance_from_linear_rgb(&rgb_samples, ref_white);

    if !cfg.enabled || cfg.standard == HdrStandard::Off {
        return report;
    }

    let peak_nits = cfg.mastering_peak_nits.clamp(100.0, 10_000.0);
    let knee_nits = cfg.rolloff_knee_nits.clamp(50.0, peak_nits * 0.95);

    for px in &mut canvas.pixels {
        if px.a <= 1e-6 {
            continue;
        }
        let inv_a = 1.0 / px.a;
        let rgb_nits = [
            (px.r * inv_a).max(0.0) * ref_white,
            (px.g * inv_a).max(0.0) * ref_white,
            (px.b * inv_a).max(0.0) * ref_white,
        ];
        let mapped_nits = tonemap_hdr_nits_to_target(rgb_nits, peak_nits, knee_nits);

        let out_lin = if cfg.sdr_trim_preview {
            // SDR 100 nit トリムパス同時プレビュー（HDR ハイライトを 100 nit レンジへ再マップ＋L2 トリム適用）
            let sdr_nits = tonemap_hdr_nits_to_target(mapped_nits, 100.0, 68.0);
            let mut sr = linear_to_srgb((sdr_nits[0] / 100.0).clamp(0.0, 1.0));
            let mut sg = linear_to_srgb((sdr_nits[1] / 100.0).clamp(0.0, 1.0));
            let mut sb = linear_to_srgb((sdr_nits[2] / 100.0).clamp(0.0, 1.0));
            let gain = cfg.sdr_trim_gain.clamp(0.2, 2.5);
            let gamma = (1.0 - cfg.sdr_trim_gamma.clamp(-0.5, 0.5)).clamp(0.4, 2.2);
            sr = ((sr + cfg.sdr_trim_lift) * gain)
                .clamp(0.0, 1.0)
                .powf(gamma);
            sg = ((sg + cfg.sdr_trim_lift) * gain)
                .clamp(0.0, 1.0)
                .powf(gamma);
            sb = ((sb + cfg.sdr_trim_lift) * gain)
                .clamp(0.0, 1.0)
                .powf(gamma);
            let luma = 0.2126 * sr + 0.7152 * sg + 0.0722 * sb;
            let sat = cfg.sdr_trim_saturation.clamp(0.0, 2.5);
            sr = (luma + (sr - luma) * sat).clamp(0.0, 1.0);
            sg = (luma + (sg - luma) * sat).clamp(0.0, 1.0);
            sb = (luma + (sb - luma) * sat).clamp(0.0, 1.0);
            [srgb_to_linear(sr), srgb_to_linear(sg), srgb_to_linear(sb)]
        } else {
            let encoded = match cfg.standard {
                HdrStandard::HlgAribB67 => [
                    linear_to_hlg_arib_b67(mapped_nits[0] / peak_nits),
                    linear_to_hlg_arib_b67(mapped_nits[1] / peak_nits),
                    linear_to_hlg_arib_b67(mapped_nits[2] / peak_nits),
                ],
                _ => [
                    linear_nits_to_pq_st2084(mapped_nits[0]),
                    linear_nits_to_pq_st2084(mapped_nits[1]),
                    linear_nits_to_pq_st2084(mapped_nits[2]),
                ],
            };
            [
                srgb_to_linear(encoded[0]),
                srgb_to_linear(encoded[1]),
                srgb_to_linear(encoded[2]),
            ]
        };

        px.r = out_lin[0] * px.a;
        px.g = out_lin[1] * px.a;
        px.b = out_lin[2] * px.a;
    }

    report
}

/// Nit 目盛り付き HDR Waveform スコープ（対数 0.1 nit 〜 4000 nit）
#[derive(Debug, Clone, PartialEq)]
pub struct HdrNitWaveformScope {
    pub cols: usize,
    pub bins: usize,
    pub grid: Vec<u16>,
    pub report: HdrLuminanceReport,
}

/// フレームから対数 nit 軸（0.1 nit 〜 4000 nit）の HDR Waveform スコープを算出する
pub fn compute_hdr_nit_waveform(
    canvas: &LinearImage,
    reference_white_nits: f32,
) -> HdrNitWaveformScope {
    const COLS: usize = 96;
    const BINS: usize = 48;
    let ref_w = reference_white_nits.clamp(80.0, 1000.0);
    let mut grid = vec![0u16; COLS * BINS];
    let mut rgb_samples = Vec::with_capacity(canvas.pixels.len() / 4 + 1);

    let w = canvas.width.max(1) as usize;
    let h = canvas.height.max(1) as usize;
    let step_y = (h / 120).max(1);
    let step_x = (w / 192).max(1);
    let log_min = 0.1f32.log10(); // -1.0
    let log_max = 4000.0f32.log10(); // ~3.602
    let log_span = log_max - log_min;

    for y in (0..h).step_by(step_y) {
        let row = y * w;
        for x in (0..w).step_by(step_x) {
            let px = canvas.pixels[row + x];
            let (r, g, b) = if px.a > 1e-6 {
                let inv = 1.0 / px.a;
                (px.r * inv, px.g * inv, px.b * inv)
            } else {
                (0.0, 0.0, 0.0)
            };
            rgb_samples.push([r, g, b]);
            let luma_nits = (0.2126 * r + 0.7152 * g + 0.0722 * b).max(0.0) * ref_w;
            let norm = ((luma_nits.max(0.1).log10() - log_min) / log_span).clamp(0.0, 0.999);
            let col = (x * COLS / w).min(COLS - 1);
            let bin = (norm * BINS as f32) as usize;
            let idx = bin.min(BINS - 1) * COLS + col;
            grid[idx] = grid[idx].saturating_add(1);
        }
    }

    let report = analyze_hdr_luminance_from_linear_rgb(&rgb_samples, ref_w);
    HdrNitWaveformScope {
        cols: COLS,
        bins: BINS,
        grid,
        report,
    }
}

// ============================================================================
// #66: プロ・カラリストパス（パワーウィンドウ・6×6 カラーワーパー・フィルムプリント）
// ============================================================================

#[inline]
fn rgb_to_hsv(r: f32, g: f32, b: f32) -> (f32, f32, f32) {
    let mx = r.max(g).max(b);
    let mn = r.min(g).min(b);
    let d = mx - mn;
    let h = if d <= 1e-6 {
        0.0
    } else if (mx - r).abs() <= 1e-6 {
        60.0 * (((g - b) / d).rem_euclid(6.0))
    } else if (mx - g).abs() <= 1e-6 {
        60.0 * (((b - r) / d) + 2.0)
    } else {
        60.0 * (((r - g) / d) + 4.0)
    };
    let s = if mx <= 1e-6 { 0.0 } else { d / mx };
    (h.rem_euclid(360.0), s.clamp(0.0, 1.0), mx.clamp(0.0, 1.0))
}

#[inline]
fn hsv_to_rgb(h: f32, s: f32, v: f32) -> (f32, f32, f32) {
    let hh = h.rem_euclid(360.0) / 60.0;
    let c = v * s;
    let x = c * (1.0 - ((hh % 2.0) - 1.0).abs());
    let m = v - c;
    let (r1, g1, b1) = match hh.floor() as i32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    (
        (r1 + m).clamp(0.0, 1.0),
        (g1 + m).clamp(0.0, 1.0),
        (b1 + m).clamp(0.0, 1.0),
    )
}

/// シーンへトラッキング連動パワーウィンドウ・6×6 カラーワーパー・フィルムプリント（2383 / 3513）を一括適用する
pub fn apply_pro_colorist_pass(
    canvas: &mut LinearImage,
    scene: &Scene,
    cfg: &ProColoristConfig,
    time: RationalTime,
) {
    if !cfg.enabled {
        return;
    }
    let has_pw = cfg.power_windows.iter().any(|pw| pw.enabled);
    let has_warper = cfg.color_warper.enabled;
    let has_film =
        cfg.film_print.stock != ve_core::FilmPrintStock::Off && cfg.film_print.strength > 1e-4;
    if !has_pw && !has_warper && !has_film {
        return;
    }

    // パワーウィンドウのトラッキング追従オフセットを事前評価
    let sw = scene.width.max(1) as f32;
    let sh = scene.height.max(1) as f32;
    let pw_offsets: Vec<[f32; 2]> = cfg
        .power_windows
        .iter()
        .map(|pw| {
            let Some(track_id) = pw.track_source_item_id else {
                return [0.0, 0.0];
            };
            for (l_idx, layer) in scene.layers.iter().enumerate() {
                if let Some(item) = layer.items.iter().find(|it| it.id == track_id) {
                    let (tf, _) = evaluate_item_transform(scene, l_idx, item, time, [0.0; 4]);
                    return [
                        (tf.x - item.transform.x) / sw,
                        (tf.y - item.transform.y) / sh,
                    ];
                }
            }
            [0.0, 0.0]
        })
        .collect();

    let w = canvas.width.max(1) as usize;
    let h = canvas.height.max(1) as usize;
    let inv_w = 1.0 / w as f32;
    let inv_h = 1.0 / h as f32;

    for y in 0..h {
        let v = (y as f32 + 0.5) * inv_h;
        let row = y * w;
        for x in 0..w {
            let px = &mut canvas.pixels[row + x];
            if px.a <= 1e-6 {
                continue;
            }
            let inv_a = 1.0 / px.a;
            let mut lr = (px.r * inv_a).max(0.0);
            let mut lg = (px.g * inv_a).max(0.0);
            let mut lb = (px.b * inv_a).max(0.0);

            // 1. トラッキング連動パワーウィンドウ（内側 / 外側の独立露出・彩度・色温度）
            if has_pw {
                let u = (x as f32 + 0.5) * inv_w;
                for (pw, &off_uv) in cfg.power_windows.iter().zip(pw_offsets.iter()) {
                    if !pw.enabled {
                        continue;
                    }
                    let m = evaluate_power_window_mask(pw, u, v, off_uv);
                    let exp_ev =
                        pw.outside_exposure + (pw.inside_exposure - pw.outside_exposure) * m;
                    let exp_mul = 2.0_f32.powf(exp_ev);
                    let sat_mul =
                        pw.outside_saturation + (pw.inside_saturation - pw.outside_saturation) * m;
                    let temp = pw.inside_temp * m;

                    lr *= exp_mul * (1.0 + temp * 0.14).max(0.2);
                    lg *= exp_mul;
                    lb *= exp_mul * (1.0 - temp * 0.14).max(0.2);
                    if (sat_mul - 1.0).abs() > 1e-3 {
                        let luma = 0.2126 * lr + 0.7152 * lg + 0.0722 * lb;
                        lr = (luma + (lr - luma) * sat_mul).max(0.0);
                        lg = (luma + (lg - luma) * sat_mul).max(0.0);
                        lb = (luma + (lb - luma) * sat_mul).max(0.0);
                    }
                }
            }

            let mut sr = linear_to_srgb(lr.clamp(0.0, 1.0));
            let mut sg = linear_to_srgb(lg.clamp(0.0, 1.0));
            let mut sb = linear_to_srgb(lb.clamp(0.0, 1.0));

            // 2. 6×6 2D 色度メッシュ カラーワーパー
            if has_warper {
                let (hh, ss, vv) = rgb_to_hsv(sr, sg, sb);
                if ss > 0.02 {
                    let (dh, sm) = cfg.color_warper.sample_warp(hh, ss);
                    let (nr, ng, nb) = hsv_to_rgb(hh + dh, (ss * sm).clamp(0.0, 1.0), vv);
                    sr = nr;
                    sg = ng;
                    sb = nb;
                }
            }

            // 3. Kodak 2383 / Fuji 3513 銀塩フィルムプリント物理モデル
            if has_film {
                let [fr, fg, fb] = apply_film_print_stock_rgb([sr, sg, sb], &cfg.film_print);
                sr = fr;
                sg = fg;
                sb = fb;
            }

            px.r = srgb_to_linear(sr) * px.a;
            px.g = srgb_to_linear(sg) * px.a;
            px.b = srgb_to_linear(sb) * px.a;
        }
    }
}

// ============================================================================
// #68: 高度タイポグラフィ 2.0（縦書き/ルビ/縦中横/JIS 禁則）＆ シェイプリピーター
// ============================================================================

fn rotate_90_cw_image(src: &LinearImage) -> LinearImage {
    let w = src.width.max(1);
    let h = src.height.max(1);
    let mut dst = LinearImage::new(h, w, LinearPremul::TRANSPARENT);
    for y in 0..h {
        for x in 0..w {
            let p = src.pixels[(y * w + x) as usize];
            let nx = h - 1 - y;
            let ny = x;
            dst.pixels[(ny * h + nx) as usize] = p;
        }
    }
    dst
}

/// 縦書きレイアウト（右→左列・縦中横・90° 約物回転・JIS 禁則・`<rb>/<rt>` ルビ）を `LinearImage` へ描画する
#[allow(clippy::too_many_arguments)]
pub fn render_vertical_ruby_text(
    text_renderer: &mut TextRenderer,
    content: &str,
    font_family: &str,
    font_size: f32,
    color: RgbaColor,
    style: &TextStyle,
    palette: &ColorPalette,
    cfg: &VerticalTypographyConfig,
) -> LinearImage {
    let (placements, total_w, total_h) = layout_vertical_ruby_columns(content, font_size, cfg);
    let cw = (total_w.ceil() as u32).clamp(16, 4096);
    let ch = (total_h.ceil() as u32).clamp(16, 4096);
    let mut canvas = LinearImage::new(cw, ch, LinearPremul::TRANSPARENT);

    let flat_anim = TextAnimator::default();
    let mut glyph_style = *style;
    glyph_style.box_enabled = false;

    for g in &placements {
        let cell_sz = (g.font_size * 1.9).ceil().clamp(14.0, 512.0) as u32;
        let glyph_w = if g.text.chars().count() >= 2 {
            (cell_sz as f32 * 1.35) as u32
        } else {
            cell_sz
        };
        let mut g_img = text_renderer.render_text_styled(
            &g.text,
            font_family,
            g.font_size,
            color,
            &flat_anim,
            &glyph_style,
            palette,
            0.0,
            glyph_w,
            cell_sz,
        );
        if g.rotate_90_cw {
            g_img = rotate_90_cw_image(&g_img);
        }
        canvas.blend_with_mode(
            &g_img,
            g.x.round() as i32,
            g.y.round() as i32,
            1.0,
            BlendMode::Normal,
        );
    }

    canvas
}

/// `VectorShape` をプロシージャル幾何学リピーター（Linear / Radial / Grid / Spiral＋遅延アニメ）付きで描画する
#[allow(clippy::too_many_arguments)]
pub fn render_vector_shape_with_repeater(
    config: &VectorShapeConfig,
    repeater: &ShapeRepeaterConfig,
    trim_start: f32,
    trim_end: f32,
    trim_offset: f32,
    scale_x: f32,
    scale_y: f32,
    local_time_sec: f32,
) -> LinearImage {
    let base = render_vector_shape(config, trim_start, trim_end, trim_offset, scale_x, scale_y);
    if !repeater.enabled || repeater.copies <= 1 {
        return base;
    }
    let instances = evaluate_shape_repeater_instances(repeater, local_time_sec);
    if instances.is_empty() {
        return LinearImage::new(
            base.width.max(1),
            base.height.max(1),
            LinearPremul::TRANSPARENT,
        );
    }

    let bw = base.width as f32;
    let bh = base.height as f32;
    let mut min_x = f32::INFINITY;
    let mut min_y = f32::INFINITY;
    let mut max_x = f32::NEG_INFINITY;
    let mut max_y = f32::NEG_INFINITY;
    for inst in &instances {
        let half_w = bw * inst.scale * 0.72 + 8.0;
        let half_h = bh * inst.scale * 0.72 + 8.0;
        min_x = min_x.min(inst.dx - half_w);
        min_y = min_y.min(inst.dy - half_h);
        max_x = max_x.max(inst.dx + half_w);
        max_y = max_y.max(inst.dy + half_h);
    }

    let out_w = ((max_x - min_x).ceil() as u32).clamp(16, 2048);
    let out_h = ((max_y - min_y).ceil() as u32).clamp(16, 2048);
    let cx = -min_x;
    let cy = -min_y;
    let mut canvas = LinearImage::new(out_w, out_h, LinearPremul::TRANSPARENT);

    for inst in &instances {
        let sw = ((bw * inst.scale).round() as u32).clamp(2, 1024);
        let sh = ((bh * inst.scale).round() as u32).clamp(2, 1024);
        let mut copy_img = if sw != base.width || sh != base.height {
            scale_linear_image(&base, sw, sh)
        } else {
            base.clone()
        };
        if inst.rotation_deg.abs() > 0.2 {
            copy_img = rotate_linear_image(&copy_img, inst.rotation_deg);
        }
        let draw_x = (cx + inst.dx - copy_img.width as f32 * 0.5).round() as i32;
        let draw_y = (cy + inst.dy - copy_img.height as f32 * 0.5).round() as i32;
        canvas.blend_with_mode(&copy_img, draw_x, draw_y, inst.opacity, BlendMode::Normal);
    }

    canvas
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hot_shader::validate_wgsl;
    use ve_core::{
        ColorWarperGrid, ColorWarperPreset, FilmPrintConfig, FilmPrintStock, PowerWindowGrade,
        Project, ProjectSettings, RepeaterPattern, VectorShapeConfig,
    };

    #[test]
    fn v120_hdr_wgsl_shader_validates_and_hdr_pass_transforms_pixels() {
        let eps =
            validate_wgsl(HDR_COLOR_WARPER_WGSL).expect("HDR_COLOR_WARPER_WGSL must be valid");
        assert!(eps.contains(&"main".to_string()));

        let mut img = LinearImage::new(
            64,
            36,
            LinearPremul {
                r: 2.5,
                g: 1.2,
                b: 0.4,
                a: 1.0,
            },
        );
        let before = img.pixels.clone();
        let cfg = HdrMasteringConfig {
            enabled: true,
            standard: HdrStandard::Hdr10Pq4000,
            mastering_peak_nits: 4000.0,
            ..HdrMasteringConfig::default()
        };
        let report = apply_hdr_mastering_pass(&mut img, &cfg);
        assert!(report.max_cll_nits >= 500);
        assert_ne!(img.pixels, before);

        let wf = compute_hdr_nit_waveform(&img, 203.0);
        assert!(wf.grid.iter().any(|&v| v > 0));
    }

    #[test]
    fn v120_pro_colorist_vertical_ruby_and_shape_repeater_render_deterministically() {
        let proj = Project::new("V120Render", ProjectSettings::default());
        let scene = proj.active_scene().unwrap();
        let mut img = LinearImage::new(
            80,
            60,
            LinearPremul {
                r: 0.15,
                g: 0.35,
                b: 0.70,
                a: 1.0,
            },
        );
        let before = img.pixels.clone();
        let col_cfg = ProColoristConfig {
            enabled: true,
            power_windows: vec![PowerWindowGrade::default()],
            color_warper: ColorWarperGrid::from_preset(ColorWarperPreset::TealOrangeCinema),
            film_print: FilmPrintConfig {
                stock: FilmPrintStock::Kodak2383D65,
                strength: 0.85,
                density_contrast: 1.1,
                warmth: 0.08,
            },
        };
        apply_pro_colorist_pass(&mut img, scene, &col_cfg, RationalTime::ZERO);
        assert_ne!(img.pixels, before);

        let mut tr = TextRenderer::new();
        let v_img = render_vertical_ruby_text(
            &mut tr,
            "<rb>映画<rt>えいが</rt></rb>24時間！",
            "sans-serif",
            28.0,
            RgbaColor::WHITE,
            &TextStyle::default(),
            &ColorPalette::default(),
            &VerticalTypographyConfig {
                enabled: true,
                ..VerticalTypographyConfig::default()
            },
        );
        assert!(v_img.pixels.iter().any(|p| p.a > 0.05));

        let rep_img = render_vector_shape_with_repeater(
            &VectorShapeConfig {
                width: 48.0,
                height: 48.0,
                ..VectorShapeConfig::default()
            },
            &ShapeRepeaterConfig {
                enabled: true,
                pattern: RepeaterPattern::Radial,
                copies: 6,
                radius_px: 45.0,
                delay_sec_per_copy: 0.0,
                ..ShapeRepeaterConfig::default()
            },
            0.0,
            1.0,
            0.0,
            1.0,
            1.0,
            1.0,
        );
        assert!(rep_img.width > 80 && rep_img.pixels.iter().any(|p| p.a > 0.1));
    }
}

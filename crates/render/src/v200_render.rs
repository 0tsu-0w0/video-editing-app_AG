//! v20.0「Neural Relighting, 4DGS Volumetric Editing & Spatial Audio 2.0」（#97〜#100）
//! レンダリング・第 18 本目 WGSL シェーダーモジュール
//!
//! - **第 18 本目組み込み WGSL シェーダー `INTRINSIC_RELIGHT_V200_WGSL`**:
//!   単一フレームの固有画像分解（Albedo / Shading / Specular 分離）と
//!   擬似法線勾配に基づく 3 点仮想照明（Diffuse + Blinn-Phong Specular + Rim）Compute Shader
//! - **#97**: 固有画像分解＆決定論ポートレート再ライティングパス (`apply_neural_relight_pass`)
//! - **#98**: 3DGS/4DGS 非破壊彫刻＆時間変形ガウススプラット描画パス (`apply_volumetric_4dgs_pass`)
//! - **#99**: 物理音響レイトレーシング室内残響（3D 部屋平面図・反射光線・ドップラー HUD）(`apply_acoustic_ray_hud_pass`)
//! - **#100**: マルチシーン一括 QA オートパイロット（スコア＆ステータスバッジ HUD）(`apply_qa_autopilot_hud_pass`)
//!
//! Pure Rust・ゼロ `unsafe`・追加外部依存ゼロ・完全オフライン決定論実装。

use crate::color::LinearImage;
use ve_core::{
    AcousticRayRoomConfig, NeuralRelightConfig, QaAutopilotConfig, Volumetric4DgsConfig,
    compute_doppler_pitch_ratio, decompose_intrinsic_luma_buffers, evaluate_4dgs_splats_at_time,
    kelvin_to_linear_rgb,
};

/// v20.0 #97: 第 18 本目の組み込み WGSL Compute Shader
/// 輝度勾配からの擬似法線推定・固有アルベド分離・3 点仮想照明（拡散＋鏡面＋リム）を実行する。
pub const INTRINSIC_RELIGHT_V200_WGSL: &str = r#"
struct RelightParams {
    dims: vec4<u32>,         // x = width, y = height, z = lamp_count (1..3), w = split_hud
    tuning: vec4<f32>,       // x = albedo_preserve, y = specular_boost, z = ambient_fill, w = normal_strength
    lamp0_dir: vec4<f32>,    // xyz = normalized dir, w = intensity
    lamp0_col: vec4<f32>,    // rgb = linear tint, w = is_rim (0/1)
    lamp1_dir: vec4<f32>,
    lamp1_col: vec4<f32>,
    lamp2_dir: vec4<f32>,
    lamp2_col: vec4<f32>,
};

@group(0) @binding(0) var<storage, read> src_rgba: array<vec4<f32>>;
@group(0) @binding(1) var<storage, read_write> dst_rgba: array<vec4<f32>>;
@group(0) @binding(2) var<uniform> params: RelightParams;

fn luma_of(c: vec3<f32>) -> f32 {
    return max(0.0, 0.2126 * c.x + 0.7152 * c.y + 0.0722 * c.z);
}

fn eval_lamp(n: vec3<f32>, ldir: vec4<f32>, lcol: vec4<f32>, spec_boost: f32) -> vec3<f32> {
    let l = normalize(ldir.xyz);
    let ndl = max(0.0, dot(n, l));
    let v = vec3<f32>(0.0, 0.0, 1.0);
    let h = normalize(l + v);
    let spec = pow(max(0.0, dot(n, h)), 24.0) * spec_boost * 0.45;
    let fresnel = pow(1.0 - max(0.0, n.z), 2.5);
    let rim = select(0.0, fresnel * (0.4 + 0.6 * ndl), lcol.w > 0.5);
    return lcol.xyz * ldir.w * (ndl * 0.75 + spec + rim);
}

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let w = params.dims.x;
    let h = params.dims.y;
    if (gid.x >= w || gid.y >= h) {
        return;
    }
    let idx = gid.y * w + gid.x;
    let px = src_rgba[idx];
    let xm = select(0u, gid.x - 1u, gid.x > 0u);
    let xp = min(gid.x + 1u, w - 1u);
    let ym = select(0u, gid.y - 1u, gid.y > 0u);
    let yp = min(gid.y + 1u, h - 1u);

    let lx_m = luma_of(src_rgba[gid.y * w + xm].xyz);
    let lx_p = luma_of(src_rgba[gid.y * w + xp].xyz);
    let ly_m = luma_of(src_rgba[ym * w + gid.x].xyz);
    let ly_p = luma_of(src_rgba[yp * w + gid.x].xyz);

    let ns = clamp(params.tuning.w, 0.0, 2.0) * 1.8;
    let n = normalize(vec3<f32>((lx_m - lx_p) * ns, (ly_m - ly_p) * ns, 0.65));

    let cur_luma = max(luma_of(px.xyz), 0.05);
    let albedo = mix(px.xyz, px.xyz / (cur_luma * 0.85 + 0.15), clamp(params.tuning.x, 0.0, 1.0));

    var light = vec3<f32>(clamp(params.tuning.z, 0.0, 1.0));
    let cnt = params.dims.z;
    if (cnt >= 1u) {
        light = light + eval_lamp(n, params.lamp0_dir, params.lamp0_col, params.tuning.y);
    }
    if (cnt >= 2u) {
        light = light + eval_lamp(n, params.lamp1_dir, params.lamp1_col, params.tuning.y);
    }
    if (cnt >= 3u) {
        light = light + eval_lamp(n, params.lamp2_dir, params.lamp2_col, params.tuning.y);
    }

    let relit = clamp(albedo * light, vec3<f32>(0.0), vec3<f32>(4.0));
    dst_rgba[idx] = vec4<f32>(relit, px.w);
}
"#;

#[inline]
fn blend_pixel(img: &mut LinearImage, x: i32, y: i32, color: [f32; 3], alpha: f32) {
    if x < 0 || y < 0 || x >= img.width as i32 || y >= img.height as i32 {
        return;
    }
    let a = alpha.clamp(0.0, 1.0);
    let idx = y as usize * img.width as usize + x as usize;
    let dst = &mut img.pixels[idx];
    dst.r = dst.r * (1.0 - a) + color[0] * a;
    dst.g = dst.g * (1.0 - a) + color[1] * a;
    dst.b = dst.b * (1.0 - a) + color[2] * a;
    dst.a = (dst.a * (1.0 - a) + a).clamp(0.0, 1.0);
}

fn draw_rect_fill(
    img: &mut LinearImage,
    x0: i32,
    y0: i32,
    w: i32,
    h: i32,
    color: [f32; 3],
    alpha: f32,
) {
    let x1 = (x0 + w).min(img.width as i32);
    let y1 = (y0 + h).min(img.height as i32);
    for y in y0.max(0)..y1 {
        for x in x0.max(0)..x1 {
            blend_pixel(img, x, y, color, alpha);
        }
    }
}

fn draw_line(
    img: &mut LinearImage,
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
    color: [f32; 3],
    alpha: f32,
) {
    let dx = (x1 - x0).abs();
    let dy = (y1 - y0).abs();
    let steps = dx.max(dy).max(1);
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let x = (x0 as f32 + (x1 - x0) as f32 * t).round() as i32;
        let y = (y0 as f32 + (y1 - y0) as f32 * t).round() as i32;
        blend_pixel(img, x, y, color, alpha);
    }
}

/// #97: 固有画像分解（Albedo / Shading / Specular）＆ 決定論 3 点再ライティングパス
pub fn apply_neural_relight_pass(img: &mut LinearImage, cfg: &NeuralRelightConfig) {
    if !cfg.enabled || img.width < 4 || img.height < 4 {
        return;
    }
    let w = img.width as usize;
    let h = img.height as usize;
    let rgb: Vec<[f32; 3]> = img.pixels.iter().map(|p| [p.r, p.g, p.b]).collect();
    let (albedo, shading, specular, _summary) = decompose_intrinsic_luma_buffers(&rgb, w, h);

    // 事前計算された光源方向＆リニア色
    let lamps: Vec<([f32; 3], [f32; 3], f32, bool)> = cfg
        .lamps
        .iter()
        .map(|l| {
            let az = l.azimuth_deg.to_radians();
            let el = l.elevation_deg.to_radians();
            let dir = [el.cos() * az.sin(), -el.sin(), el.cos() * az.cos()];
            let k_rgb = kelvin_to_linear_rgb(l.kelvin);
            let col = [
                k_rgb[0] * l.rgb_tint[0],
                k_rgb[1] * l.rgb_tint[1],
                k_rgb[2] * l.rgb_tint[2],
            ];
            (dir, col, l.intensity.clamp(0.0, 4.0), l.is_rim)
        })
        .collect();

    let alb_mix = cfg.albedo_preserve.clamp(0.0, 1.0);
    let spec_boost = cfg.specular_boost.clamp(0.0, 2.0);
    let amb = cfg.ambient_fill.clamp(0.0, 1.0);
    let n_str = cfg.normal_detail_strength.clamp(0.0, 2.0) * 2.2;

    for y in 0..h {
        let ym = y.saturating_sub(1);
        let yp = (y + 1).min(h - 1);
        for x in 0..w {
            let xm = x.saturating_sub(1);
            let xp = (x + 1).min(w - 1);
            let idx = y * w + x;

            let gx = (shading[y * w + xp] - shading[y * w + xm]) * n_str;
            let gy = (shading[yp * w + x] - shading[ym * w + x]) * n_str;
            let nz = 0.65f32;
            let inv_len = 1.0 / (gx * gx + gy * gy + nz * nz).sqrt().max(1e-5);
            let nx = -gx * inv_len;
            let ny = -gy * inv_len;
            let nzv = nz * inv_len;

            let mut lr = amb;
            let mut lg = amb;
            let mut lb = amb;
            let fresnel = (1.0 - nzv.max(0.0)).powf(2.2);

            for &(dir, col, inten, is_rim) in &lamps {
                let ndl = (nx * dir[0] + ny * dir[1] + nzv * dir[2]).max(0.0);
                // Half-vector with view (0,0,1)
                let hx = dir[0];
                let hy = dir[1];
                let hz = dir[2] + 1.0;
                let h_inv = 1.0 / (hx * hx + hy * hy + hz * hz).sqrt().max(1e-5);
                let ndh = (nx * hx * h_inv + ny * hy * h_inv + nzv * hz * h_inv).max(0.0);
                let sp = ndh.powf(20.0) * spec_boost * 0.45;
                let rim = if is_rim {
                    fresnel * (0.4 + 0.6 * ndl)
                } else {
                    0.0
                };
                let term = inten * (ndl * 0.72 + sp + rim);
                lr += col[0] * term;
                lg += col[1] * term;
                lb += col[2] * term;
            }

            let orig = rgb[idx];
            let a = albedo[idx];
            let base = [
                orig[0] * (1.0 - alb_mix) + a[0] * alb_mix,
                orig[1] * (1.0 - alb_mix) + a[1] * alb_mix,
                orig[2] * (1.0 - alb_mix) + a[2] * alb_mix,
            ];
            let sp_orig = specular[idx] * spec_boost * 0.5;

            if cfg.show_intrinsic_split_hud && x < w / 3 {
                // 左 1/3: Albedo 層確認
                img.pixels[idx].r = a[0].clamp(0.0, 2.0);
                img.pixels[idx].g = a[1].clamp(0.0, 2.0);
                img.pixels[idx].b = a[2].clamp(0.0, 2.0);
            } else if cfg.show_intrinsic_split_hud && x < (w * 2) / 3 {
                // 中央 1/3: Shading + Specular 層確認
                let sv = (shading[idx] + specular[idx]).clamp(0.0, 2.0);
                img.pixels[idx].r = sv;
                img.pixels[idx].g = sv;
                img.pixels[idx].b = sv;
            } else {
                img.pixels[idx].r = (base[0] * lr + sp_orig).clamp(0.0, 3.0);
                img.pixels[idx].g = (base[1] * lg + sp_orig).clamp(0.0, 3.0);
                img.pixels[idx].b = (base[2] * lb + sp_orig).clamp(0.0, 3.0);
            }
        }
    }
}

/// #98: 3DGS/4DGS ボリューメトリック彫刻＆時間変形ガウススプラット描画パス
pub fn apply_volumetric_4dgs_pass(
    img: &mut LinearImage,
    cfg: &Volumetric4DgsConfig,
    time_sec: f64,
) {
    if !cfg.enabled || img.width < 8 || img.height < 8 {
        return;
    }
    let w = img.width as f32;
    let h = img.height as f32;
    let cx = w * 0.5;
    let cy = h * 0.5;
    let scale_px = w.min(h) * 0.42;

    let splats = evaluate_4dgs_splats_at_time(cfg, time_sec);
    for sp in &splats {
        let persp = 1.6 / (2.2 - sp.pos[2]).clamp(0.6, 4.0);
        let sx = cx + sp.pos[0] * scale_px * persp;
        let sy = cy - sp.pos[1] * scale_px * persp;
        let rad = (sp.scale * scale_px * persp).clamp(1.2, 12.0);
        let r_i = rad.ceil() as i32;
        let ix = sx.round() as i32;
        let iy = sy.round() as i32;

        for dy in -r_i..=r_i {
            for dx in -r_i..=r_i {
                let d2 = (dx * dx + dy * dy) as f32 / (rad * rad);
                if d2 > 1.0 {
                    continue;
                }
                let g = (-d2 * 2.8).exp() * sp.opacity * 0.72;
                blend_pixel(img, ix + dx, iy + dy, sp.color, g);
            }
        }
    }

    if cfg.show_4dgs_hud {
        let bw = (img.width as i32 / 5).clamp(24, 92);
        draw_rect_fill(img, 4, 18, bw, 9, [0.06, 0.05, 0.14], 0.8);
        let ratio = (splats.len() as f32 / cfg.splat_count.max(1) as f32).clamp(0.05, 1.0);
        draw_rect_fill(
            img,
            6,
            20,
            ((bw - 4) as f32 * ratio).round() as i32,
            5,
            [0.64, 0.42, 1.0],
            0.92,
        );
    }
}

/// #99: 物理音響レイトレーシング室内残響（トップダウン部屋マップ＆反射光線・ドップラー HUD）
pub fn apply_acoustic_ray_hud_pass(
    img: &mut LinearImage,
    cfg: &AcousticRayRoomConfig,
    time_sec: f64,
) {
    if !cfg.enabled || !cfg.show_acoustic_hud || img.width < 16 || img.height < 16 {
        return;
    }
    let w = img.width as i32;
    let h = img.height as i32;
    let box_w = (w / 5).clamp(28, 84);
    let box_h = (h / 4).clamp(22, 64);
    let x0 = w - box_w - 4;
    let y0 = h - box_h - 4;

    draw_rect_fill(img, x0, y0, box_w, box_h, [0.04, 0.07, 0.12], 0.82);
    // 部屋外枠
    draw_line(img, x0, y0, x0 + box_w - 1, y0, [0.3, 0.78, 0.96], 0.9);
    draw_line(
        img,
        x0,
        y0 + box_h - 1,
        x0 + box_w - 1,
        y0 + box_h - 1,
        [0.3, 0.78, 0.96],
        0.9,
    );
    draw_line(img, x0, y0, x0, y0 + box_h - 1, [0.3, 0.78, 0.96], 0.9);
    draw_line(
        img,
        x0 + box_w - 1,
        y0,
        x0 + box_w - 1,
        y0 + box_h - 1,
        [0.3, 0.78, 0.96],
        0.9,
    );

    let lx = cfg.room_dims_m[0].max(1.0);
    let ly = cfg.room_dims_m[1].max(1.0);
    let sx =
        x0 + ((cfg.source_pos_m[0] / lx).clamp(0.08, 0.92) * (box_w - 2) as f32).round() as i32;
    let sy =
        y0 + ((cfg.source_pos_m[1] / ly).clamp(0.08, 0.92) * (box_h - 2) as f32).round() as i32;
    let rx =
        x0 + ((cfg.listener_pos_m[0] / lx).clamp(0.08, 0.92) * (box_w - 2) as f32).round() as i32;
    let ry =
        y0 + ((cfg.listener_pos_m[1] / ly).clamp(0.08, 0.92) * (box_h - 2) as f32).round() as i32;

    // 一次反射レイ（上壁・左壁）＋直接音レイ
    let pulse = 0.55 + 0.45 * (time_sec as f32 * 3.0).sin().abs();
    draw_line(img, sx, sy, rx, ry, [0.98, 0.85, 0.25], pulse);
    draw_line(img, sx, sy, (sx + rx) / 2, y0 + 1, [0.22, 0.88, 0.96], 0.55);
    draw_line(img, (sx + rx) / 2, y0 + 1, rx, ry, [0.22, 0.88, 0.96], 0.55);
    draw_line(img, sx, sy, x0 + 1, (sy + ry) / 2, [0.22, 0.88, 0.96], 0.55);
    draw_line(img, x0 + 1, (sy + ry) / 2, rx, ry, [0.22, 0.88, 0.96], 0.55);

    // 音源ドット（ドップラー接近で赤寄り・遠ざかりで青寄り）
    let dop = if cfg.doppler_enabled {
        compute_doppler_pitch_ratio(cfg.source_pos_m, cfg.source_vel_mps, cfg.listener_pos_m)
    } else {
        1.0
    };
    let src_col = if dop > 1.005 {
        [1.0, 0.38, 0.28]
    } else if dop < 0.995 {
        [0.25, 0.65, 1.0]
    } else {
        [0.98, 0.82, 0.22]
    };
    draw_rect_fill(img, sx - 1, sy - 1, 3, 3, src_col, 0.98);
    draw_rect_fill(img, rx - 1, ry - 1, 3, 3, [0.22, 0.96, 0.55], 0.98);
}

/// #100: マルチシーン一括 QA オートパイロット（スコアゲージ＆警告ステータス HUD）
pub fn apply_qa_autopilot_hud_pass(img: &mut LinearImage, cfg: &QaAutopilotConfig) {
    if !cfg.enabled || !cfg.show_qa_hud || img.width < 12 || img.height < 12 {
        return;
    }
    let w = img.width as i32;
    let bw = (w / 5).clamp(24, 92);
    let bh = 10;
    let x0 = w - bw - 4;
    let y0 = 18;
    draw_rect_fill(img, x0, y0, bw, bh, [0.05, 0.06, 0.10], 0.84);

    let score_norm = (cfg.last_pass_score / 100.0).clamp(0.05, 1.0);
    let bar_col = if cfg.last_issue_count == 0 && cfg.last_pass_score >= 90.0 {
        [0.18, 0.94, 0.54]
    } else if cfg.last_pass_score >= 60.0 {
        [0.98, 0.78, 0.18]
    } else {
        [0.98, 0.26, 0.26]
    };
    draw_rect_fill(
        img,
        x0 + 2,
        y0 + 2,
        ((bw - 4) as f32 * score_norm).round() as i32,
        bh - 4,
        bar_col,
        0.95,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::color::LinearPremul;
    use crate::hot_shader::validate_wgsl;

    #[test]
    fn v200_wgsl_shader_and_all_four_render_passes_are_deterministic() {
        validate_wgsl(INTRINSIC_RELIGHT_V200_WGSL)
            .expect("18th WGSL shader INTRINSIC_RELIGHT_V200_WGSL must pass Naga validation");

        let mut base = LinearImage::new(64, 36, LinearPremul::TRANSPARENT);
        for y in 0..36u32 {
            for x in 0..64u32 {
                let idx = (y * 64 + x) as usize;
                base.pixels[idx] = LinearPremul {
                    r: 0.2 + 0.6 * (x as f32 / 64.0),
                    g: 0.15 + 0.5 * (y as f32 / 36.0),
                    b: 0.35,
                    a: 1.0,
                };
            }
        }

        let mut img1 = base.clone();
        let mut img2 = base.clone();
        let relight = NeuralRelightConfig {
            enabled: true,
            ..NeuralRelightConfig::default()
        };
        let dgs = Volumetric4DgsConfig {
            enabled: true,
            ..Volumetric4DgsConfig::default()
        };
        let room = AcousticRayRoomConfig {
            enabled: true,
            ..AcousticRayRoomConfig::default()
        };
        let qa = QaAutopilotConfig {
            enabled: true,
            last_pass_score: 92.0,
            last_issue_count: 1,
            ..QaAutopilotConfig::default()
        };

        for img in [&mut img1, &mut img2] {
            apply_neural_relight_pass(img, &relight);
            apply_volumetric_4dgs_pass(img, &dgs, 0.5);
            apply_acoustic_ray_hud_pass(img, &room, 0.5);
            apply_qa_autopilot_hud_pass(img, &qa);
        }

        assert_eq!(img1.pixels, img2.pixels);
        assert_ne!(img1.pixels, base.pixels);
        assert!(
            img1.pixels
                .iter()
                .all(|p| p.r.is_finite() && p.g.is_finite() && p.b.is_finite() && p.a.is_finite())
        );
    }
}

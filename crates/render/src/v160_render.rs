//! v16.0「Cinema VFX Studio Pro」(#81〜#84) レンダリングエンジン
//!
//! - **#81 ローカル AI インペインティング（動画オブジェクト除去）＆ ロトマット 2.0 (`apply_inpaint_and_roto_matte_2_pass`)**
//! - **#82 マルチレイヤー Deep Compositing（深度サンプル合成 `apply_deep_compositing_pass`）**
//! - **#83 6DoF SLAM カメラトラッキング ＆ AR オクルージョン合成 (`apply_slam_ar_occlusion_pass`)**
//! - **#84 Camera RAW / CinemaDNG / ARRIRAW 互換デベイヤ（第 14 WGSL シェーダー `RAW_DEBAYER_V160_WGSL` ＆ 5×5 Malvar-He-Cutler 現像 `develop_raw_bayer_frame_to_linear` / `apply_camera_raw_develop_pass`）**
//!
//! Pure Rust・ゼロ `unsafe`・追加外部依存ゼロ・完全オフライン決定論実装。

use crate::color::{LinearImage, LinearPremul};
use ve_core::{
    AiInpaintRoto2Config, CameraRawDevelopConfig, DeepCompositingConfig, DeepSample, InpaintMethod,
    RawBayerFrame, Slam6DofConfig, compute_wb_kelvin_multipliers, debayer_bayer_malvar_he_cutler,
    estimate_roto_matte2_alpha, evaluate_inpaint_mask_weight, evaluate_slam_pose_at_time,
    flatten_deep_pixel, merge_deep_pixel_samples, parse_cinema_dng_raw,
};

/// v16.0 #84: Camera RAW / CinemaDNG 5×5 Malvar-He-Cutler デベイヤ ＋ WB / EV / ACEScg 3×3 行列
/// 14 本目の組み込み WGSL Compute Shader（Naga 静的検証対象）
pub const RAW_DEBAYER_V160_WGSL: &str = r#"
struct RawDebayerUniforms {
    dims: vec4<u32>,      // x=width, y=height, z=cfa_packed(u8x4), w=output_acescg(0/1)
    levels: vec4<f32>,    // x=black_level, y=inv_range, z=exposure_mult, w=highlight_recovery
    wb_shadow: vec4<f32>, // x=wb_r, y=wb_g, z=wb_b, w=shadow_lift
    mat_row0: vec4<f32>,
    mat_row1: vec4<f32>,
    mat_row2: vec4<f32>,
};

@group(0) @binding(0) var<storage, read> raw_u32: array<u32>;
@group(0) @binding(1) var<storage, read_write> out_rgba: array<vec4<f32>>;
@group(0) @binding(2) var<uniform> u: RawDebayerUniforms;

fn sample_raw(ix: i32, iy: i32, w: i32, h: i32) -> f32 {
    let cx = u32(clamp(ix, 0, max(w - 1, 0)));
    let cy = u32(clamp(iy, 0, max(h - 1, 0)));
    let v = f32(raw_u32[cy * u32(w) + cx]);
    return clamp((v - u.levels.x) * u.levels.y, 0.0, 1.5);
}

fn cfa_ch(x: u32, y: u32) -> u32 {
    let idx = ((y & 1u) * 2u + (x & 1u)) * 8u;
    return (u.dims.z >> idx) & 0xFFu;
}

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let w = u.dims.x;
    let h = u.dims.y;
    if (gid.x >= w || gid.y >= h) {
        return;
    }
    let iw = i32(w);
    let ih = i32(h);
    let ix = i32(gid.x);
    let iy = i32(gid.y);

    let c = sample_raw(ix, iy, iw, ih);
    let n1 = sample_raw(ix, iy - 1, iw, ih);
    let s1 = sample_raw(ix, iy + 1, iw, ih);
    let w1 = sample_raw(ix - 1, iy, iw, ih);
    let e1 = sample_raw(ix + 1, iy, iw, ih);
    let nw = sample_raw(ix - 1, iy - 1, iw, ih);
    let ne = sample_raw(ix + 1, iy - 1, iw, ih);
    let sw = sample_raw(ix - 1, iy + 1, iw, ih);
    let se = sample_raw(ix + 1, iy + 1, iw, ih);
    let n2 = sample_raw(ix, iy - 2, iw, ih);
    let s2 = sample_raw(ix, iy + 2, iw, ih);
    let w2 = sample_raw(ix - 2, iy, iw, ih);
    let e2 = sample_raw(ix + 2, iy, iw, ih);

    let ch = cfa_ch(gid.x, gid.y);
    var rgb = vec3<f32>(c, c, c);
    if (ch == 0u) {
        let g = (4.0 * c + 2.0 * (n1 + s1 + w1 + e1) - (n2 + s2 + w2 + e2)) * 0.125;
        let b = (6.0 * c + 2.0 * (nw + ne + sw + se) - 1.5 * (n2 + s2 + w2 + e2)) * 0.125;
        rgb = vec3<f32>(c, max(g, 0.0), max(b, 0.0));
    } else if (ch == 2u) {
        let g = (4.0 * c + 2.0 * (n1 + s1 + w1 + e1) - (n2 + s2 + w2 + e2)) * 0.125;
        let r = (6.0 * c + 2.0 * (nw + ne + sw + se) - 1.5 * (n2 + s2 + w2 + e2)) * 0.125;
        rgb = vec3<f32>(max(r, 0.0), max(g, 0.0), c);
    } else {
        let left_ch = cfa_ch(gid.x ^ 1u, gid.y);
        let horiz = (5.0 * c + 4.0 * (w1 + e1) - (nw + ne + sw + se) - (w2 + e2) + 0.5 * (n2 + s2)) * 0.125;
        let vert = (5.0 * c + 4.0 * (n1 + s1) - (nw + ne + sw + se) - (n2 + s2) + 0.5 * (w2 + e2)) * 0.125;
        if (left_ch == 0u) {
            rgb = vec3<f32>(max(horiz, 0.0), c, max(vert, 0.0));
        } else {
            rgb = vec3<f32>(max(vert, 0.0), c, max(horiz, 0.0));
        }
    }

    rgb = rgb * u.wb_shadow.xyz * u.levels.z;
    // シャドウリフト & ハイライトロールオフ復元
    let lift = u.wb_shadow.w * 0.08;
    rgb = rgb + vec3<f32>(lift) * (vec3<f32>(1.0) - clamp(rgb, vec3<f32>(0.0), vec3<f32>(1.0)));
    let hr = u.levels.w;
    if (hr > 0.001) {
        let knee = 1.0 - hr * 0.35;
        rgb = rgb / (vec3<f32>(1.0) + max(rgb - vec3<f32>(knee), vec3<f32>(0.0)) * (1.2 * hr));
    }

    if (u.dims.w != 0u) {
        let mr = dot(u.mat_row0.xyz, rgb);
        let mg = dot(u.mat_row1.xyz, rgb);
        let mb = dot(u.mat_row2.xyz, rgb);
        rgb = max(vec3<f32>(mr, mg, mb), vec3<f32>(0.0));
    }

    out_rgba[gid.y * w + gid.x] = vec4<f32>(rgb, 1.0);
}
"#;

// ============================================================================
// #81: ローカル AI インペインティング（動画オブジェクト除去）＆ ロトマット 2.0
// ============================================================================

/// 動画オブジェクト除去インペインティング ＆ トリマップ対応ロトマット 2.0 パス
pub fn apply_inpaint_and_roto_matte_2_pass(img: &mut LinearImage, cfg: &AiInpaintRoto2Config) {
    if !cfg.enabled && !cfg.roto_matte2.enabled {
        return;
    }
    let w = img.width;
    let h = img.height;
    if w < 4 || h < 4 {
        return;
    }

    // 1. オブジェクト除去インペインティング（周囲 8 方向非マスク境界サンプルによる決定論パッチ補完）
    if cfg.enabled && cfg.regions.iter().any(|r| r.enabled) {
        let src = img.pixels.clone();
        let max_step = cfg.search_radius_px.clamp(4, 64) as i32;
        let dirs: [(i32, i32); 8] = [
            (1, 0),
            (-1, 0),
            (0, 1),
            (0, -1),
            (1, 1),
            (-1, 1),
            (1, -1),
            (-1, -1),
        ];

        for y in 0..h {
            let v = (y as f32 + 0.5) / h as f32;
            for x in 0..w {
                let u = (x as f32 + 0.5) / w as f32;
                let mask_w = evaluate_inpaint_mask_weight(cfg, u, v, w);
                if mask_w <= 0.005 {
                    continue;
                }
                let mut acc_r = 0.0_f32;
                let mut acc_g = 0.0_f32;
                let mut acc_b = 0.0_f32;
                let mut acc_a = 0.0_f32;
                let mut w_sum = 0.0_f32;

                for &(dx, dy) in &dirs {
                    let mut step = 2i32;
                    while step <= max_step * 2 {
                        let sx = (x as i32 + dx * step).clamp(0, (w - 1) as i32) as u32;
                        let sy = (y as i32 + dy * step).clamp(0, (h - 1) as i32) as u32;
                        let su = (sx as f32 + 0.5) / w as f32;
                        let sv = (sy as f32 + 0.5) / h as f32;
                        let sm = evaluate_inpaint_mask_weight(cfg, su, sv, w);
                        if sm < 0.05 {
                            let sp = src[(sy * w + sx) as usize];
                            let dist_w = match cfg.method {
                                InpaintMethod::SpatioTemporalPatchMatch => {
                                    1.0 / (1.0 + step as f32 * 0.4)
                                }
                                InpaintMethod::EdgeGuidedDiffusion => {
                                    1.0 / (1.0 + (step * step) as f32 * 0.06)
                                }
                                InpaintMethod::BackgroundCleanPlate => 1.0,
                            };
                            acc_r += sp.r * dist_w;
                            acc_g += sp.g * dist_w;
                            acc_b += sp.b * dist_w;
                            acc_a += sp.a * dist_w;
                            w_sum += dist_w;
                            break;
                        }
                        step += 2;
                    }
                }

                if w_sum > 1e-5 {
                    let fill_r = acc_r / w_sum;
                    let fill_g = acc_g / w_sum;
                    let fill_b = acc_b / w_sum;
                    let fill_a = acc_a / w_sum;
                    let dst = &mut img.pixels[(y * w + x) as usize];
                    let t = mask_w;
                    dst.r = dst.r * (1.0 - t) + fill_r * t;
                    dst.g = dst.g * (1.0 - t) + fill_g * t;
                    dst.b = dst.b * (1.0 - t) + fill_b * t;
                    dst.a = (dst.a * (1.0 - t) + fill_a * t).clamp(0.0, 1.0);
                }
            }
        }
    }

    // 2. ロトマット 2.0（トリマップ境界エッジ最適化＋髪の毛ディテール復元＋スピル抑制）
    if cfg.roto_matte2.enabled {
        let src = img.pixels.clone();
        let despill = cfg.roto_matte2.despill_strength.clamp(0.0, 1.0);
        for y in 0..h {
            let v = (y as f32 + 0.5) / h as f32;
            let ym = y.saturating_sub(1);
            let yp = (y + 1).min(h - 1);
            for x in 0..w {
                let u = (x as f32 + 0.5) / w as f32;
                let xm = x.saturating_sub(1);
                let xp = (x + 1).min(w - 1);
                let idx = (y * w + x) as usize;
                let px = src[idx];
                let luma = |p: LinearPremul| 0.2126 * p.r + 0.7152 * p.g + 0.0722 * p.b;
                let gx =
                    (luma(src[(y * w + xp) as usize]) - luma(src[(y * w + xm) as usize])).abs();
                let gy =
                    (luma(src[(yp * w + x) as usize]) - luma(src[(ym * w + x) as usize])).abs();
                let grad = (gx + gy).clamp(0.0, 1.0);

                let inv_a = if px.a > 1e-4 { 1.0 / px.a } else { 1.0 };
                let ur = (px.r * inv_a).clamp(0.0, 4.0);
                let mut ug = (px.g * inv_a).clamp(0.0, 4.0);
                let ub = (px.b * inv_a).clamp(0.0, 4.0);

                let matte = estimate_roto_matte2_alpha([ur, ug, ub], u, v, grad, &cfg.roto_matte2);
                if despill > 0.001 {
                    let avg_rb = 0.5 * (ur + ub);
                    if ug > avg_rb {
                        ug = ug - (ug - avg_rb) * despill * (1.0 - matte * 0.5);
                    }
                }
                let new_a = (px.a * matte).clamp(0.0, 1.0);
                img.pixels[idx] = LinearPremul {
                    r: ur * new_a,
                    g: ug * new_a,
                    b: ub * new_a,
                    a: new_a,
                };
            }
        }
    }
}

// ============================================================================
// #82: マルチレイヤー Deep Compositing（深度サンプル合成）
// ============================================================================

/// 現フレームと Deep ボリューメトリック霧／深度層を厳密深度マージして平坦化する
pub fn apply_deep_compositing_pass(img: &mut LinearImage, cfg: &DeepCompositingConfig) {
    if !cfg.enabled {
        return;
    }
    let w = img.width;
    let h = img.height;
    let fog_near = cfg.fog_z_near.max(0.1);
    let fog_far = cfg.fog_z_far.max(fog_near + 0.2);
    let fog_density = cfg.fog_density.clamp(0.0, 0.95);

    for y in 0..h {
        let ny = (y as f32 + 0.5) / h.max(1) as f32;
        for x in 0..w {
            let nx = (x as f32 + 0.5) / w.max(1) as f32;
            let idx = (y * w + x) as usize;
            let px = img.pixels[idx];

            // シーン要素の擬似 Z 深度（画面中央・高輝度ほど手前）
            let luma = (0.2126 * px.r + 0.7152 * px.g + 0.0722 * px.b).clamp(0.0, 1.0);
            let radial = ((nx - 0.5).powi(2) + (ny - 0.5).powi(2)).sqrt();
            let z_fg = (1.6 + radial * 3.8 + (1.0 - luma) * 1.4).clamp(0.4, 9.0);
            let fg_sample = DeepSample {
                z_front: z_fg,
                z_back: z_fg + 0.12,
                r: px.r,
                g: px.g,
                b: px.b,
                a: px.a.clamp(0.0, 1.0),
            };

            let merged = if cfg.fog_layer_enabled && fog_density > 0.001 {
                let fog_a = (fog_density * (0.45 + 0.55 * ny)).clamp(0.0, 0.92);
                let fog_sample = DeepSample {
                    z_front: fog_near,
                    z_back: fog_far,
                    r: cfg.fog_color[0] * fog_a,
                    g: cfg.fog_color[1] * fog_a,
                    b: cfg.fog_color[2] * fog_a,
                    a: fog_a,
                };
                merge_deep_pixel_samples(
                    &[fog_sample],
                    &[fg_sample],
                    cfg.merge_mode,
                    cfg.max_samples_per_pixel,
                )
            } else {
                vec![fg_sample]
            };

            if cfg.depth_slice_viz {
                let heat =
                    (merged.len() as f32 / cfg.max_samples_per_pixel.max(1) as f32).clamp(0.0, 1.0);
                img.pixels[idx] = LinearPremul {
                    r: heat,
                    g: (1.0 - (heat - 0.5).abs() * 2.0).clamp(0.0, 1.0),
                    b: 1.0 - heat,
                    a: 1.0,
                };
            } else {
                let flat = flatten_deep_pixel(&merged);
                img.pixels[idx] = LinearPremul {
                    r: flat[0],
                    g: flat[1],
                    b: flat[2],
                    a: flat[3],
                };
            }
        }
    }
}

// ============================================================================
// #83: 6DoF SLAM カメラトラッキング ＆ AR オクルージョン合成
// ============================================================================

/// 6DoF SLAM カメラ軌跡に基づく地面グリッド・疎特徴点・深度 AR オクルージョン合成パス
pub fn apply_slam_ar_occlusion_pass(img: &mut LinearImage, cfg: &Slam6DofConfig, time_sec: f64) {
    if !cfg.enabled {
        return;
    }
    let w = img.width;
    let h = img.height;
    if w < 16 || h < 16 {
        return;
    }
    let (cam_pos, cam_ypr) = evaluate_slam_pose_at_time(cfg, time_sec);
    let yaw = cam_ypr[0].to_radians();
    let pitch = cam_ypr[1].to_radians();
    let focal = (w as f32)
        * (cfg.camera_model.focal_length_mm.clamp(8.0, 300.0)
            / cfg.camera_model.sensor_width_mm.max(1.0));
    let cx = w as f32 * cfg.camera_model.principal_x_norm;
    let cy = h as f32 * cfg.camera_model.principal_y_norm;

    let project = |p: [f32; 3]| -> Option<(f32, f32, f32)> {
        let dx = p[0] - cam_pos[0];
        let dy = p[1] - cam_pos[1];
        let dz = p[2] - cam_pos[2];
        // Yaw → Pitch 逆回転でカメラ座標へ変換
        let x1 = dx * yaw.cos() - dz * yaw.sin();
        let z1 = dx * yaw.sin() + dz * yaw.cos();
        let y2 = dy * pitch.cos() - z1 * pitch.sin();
        let z2 = dy * pitch.sin() + z1 * pitch.cos();
        let depth = -z2;
        if depth <= 0.2 {
            return None;
        }
        let sx = cx + (x1 / depth) * focal;
        let sy = cy - (y2 / depth) * focal;
        Some((sx, sy, depth))
    };

    // 1. 地面平面グリッド描画（AR 接地確認用）
    if cfg.draw_ground_grid {
        let gy = cfg.ground_plane.height_y;
        for gx in -3..=3 {
            for step in 0..24 {
                let gz = -1.2 - step as f32 * 0.25;
                if let Some((sx, sy, depth)) = project([gx as f32 * 0.5, gy, gz]) {
                    let ix = sx.round() as i32;
                    let iy = sy.round() as i32;
                    if ix >= 0 && iy >= 0 && (ix as u32) < w && (iy as u32) < h {
                        let idx = (iy as u32 * w + ix as u32) as usize;
                        let px = &mut img.pixels[idx];
                        let luma = 0.2126 * px.r + 0.7152 * px.g + 0.0722 * px.b;
                        // AR オクルージョン: 実写前景（高輝度/不透明）がカメラ手前ならグリッドを隠蔽
                        let occluded = cfg.ar_occlusion_enabled
                            && px.a > 0.65
                            && luma + cfg.occlusion_depth_bias > 0.58
                            && depth > 2.2;
                        if !occluded {
                            let a = 0.55_f32;
                            px.r = 0.15 * a + px.r * (1.0 - a);
                            px.g = 0.88 * a + px.g * (1.0 - a);
                            px.b = 0.95 * a + px.b * (1.0 - a);
                            px.a = (a + px.a * (1.0 - a)).clamp(0.0, 1.0);
                        }
                    }
                }
            }
        }
    }

    // 2. 疎 3D SLAM 特徴点オーバーレイ
    if cfg.draw_feature_overlay {
        for pt in &cfg.sparse_points {
            if let Some((sx, sy, _)) = project(pt.position) {
                let ix = sx.round() as i32;
                let iy = sy.round() as i32;
                for oy in -1..=1 {
                    for ox in -1..=1 {
                        let px_i = ix + ox;
                        let py_i = iy + oy;
                        if px_i >= 0 && py_i >= 0 && (px_i as u32) < w && (py_i as u32) < h {
                            let dst = &mut img.pixels[(py_i as u32 * w + px_i as u32) as usize];
                            dst.r = pt.color_rgb[0] * 0.85 + dst.r * 0.15;
                            dst.g = pt.color_rgb[1] * 0.85 + dst.g * 0.15;
                            dst.b = pt.color_rgb[2] * 0.85 + dst.b * 0.15;
                            dst.a = 1.0;
                        }
                    }
                }
            }
        }
    }
}

// ============================================================================
// #84: Camera RAW / CinemaDNG / ARRIRAW 互換デベイヤ ＆ ログパイプライン
// ============================================================================

fn develop_linear_rgb(rgb: [f32; 3], cfg: &CameraRawDevelopConfig) -> [f32; 3] {
    let wb = compute_wb_kelvin_multipliers(cfg.white_balance_kelvin, cfg.tint);
    let ev_mult = 2.0_f32.powf(cfg.exposure_ev.clamp(-4.0, 4.0));
    let mut r = (rgb[0] * wb[0] * ev_mult).max(0.0);
    let mut g = (rgb[1] * wb[1] * ev_mult).max(0.0);
    let mut b = (rgb[2] * wb[2] * ev_mult).max(0.0);

    // シャドウ持ち上げ
    let lift = cfg.shadow_lift.clamp(0.0, 1.0) * 0.08;
    r += lift * (1.0 - r.clamp(0.0, 1.0));
    g += lift * (1.0 - g.clamp(0.0, 1.0));
    b += lift * (1.0 - b.clamp(0.0, 1.0));

    // ハイライトロールオフ復元
    let hr = cfg.highlight_recovery.clamp(0.0, 1.0);
    if hr > 1e-4 {
        let knee = 1.0 - hr * 0.35;
        let roll = |v: f32| v / (1.0 + (v - knee).max(0.0) * (1.2 * hr));
        r = roll(r);
        g = roll(g);
        b = roll(b);
    }

    // クロマノイズ低減（彩度極小成分の平滑緩和）
    let cd = cfg.chroma_denoise.clamp(0.0, 1.0);
    if cd > 1e-4 {
        let luma = 0.2126 * r + 0.7152 * g + 0.0722 * b;
        let keep = 1.0 - cd * 0.12;
        r = luma + (r - luma) * keep;
        g = luma + (g - luma) * keep;
        b = luma + (b - luma) * keep;
    }

    // カメラプロファイル → ACEScg 3×3 行列
    if cfg.output_acescg {
        let m = cfg.profile.color_matrix_to_acescg();
        let mr = (m[0][0] * r + m[0][1] * g + m[0][2] * b).max(0.0);
        let mg = (m[1][0] * r + m[1][1] * g + m[1][2] * b).max(0.0);
        let mb = (m[2][0] * r + m[2][1] * g + m[2][2] * b).max(0.0);
        [mr, mg, mb]
    } else {
        [r.max(0.0), g.max(0.0), b.max(0.0)]
    }
}

/// Bayer RAW フレームを 5×5 Malvar-He-Cutler デベイヤ＋非破壊 RAW 現像して `LinearImage` を生成する
pub fn develop_raw_bayer_frame_to_linear(
    raw: &RawBayerFrame,
    cfg: &CameraRawDevelopConfig,
) -> LinearImage {
    let debayered = debayer_bayer_malvar_he_cutler(raw);
    let mut img = LinearImage::new(raw.width, raw.height, LinearPremul::TRANSPARENT);
    for (dst, rgb) in img.pixels.iter_mut().zip(debayered) {
        let dev = develop_linear_rgb(rgb, cfg);
        *dst = LinearPremul {
            r: dev[0],
            g: dev[1],
            b: dev[2],
            a: 1.0,
        };
    }
    img
}

/// シーンの非破壊 Camera RAW 現像パス（外部 `.dng` 指定時はデベイヤ合成、未指定時はシーンへ RAW カラー現像を適用）
pub fn apply_camera_raw_develop_pass(img: &mut LinearImage, cfg: &CameraRawDevelopConfig) {
    if !cfg.enabled {
        return;
    }
    if !cfg.raw_file_path.trim().is_empty()
        && let Ok(bytes) = std::fs::read(cfg.raw_file_path.trim())
        && let Ok(raw) = parse_cinema_dng_raw(&bytes)
    {
        let developed = develop_raw_bayer_frame_to_linear(&raw, cfg);
        let scaled = crate::sprite::scale_linear_image(&developed, img.width, img.height);
        *img = scaled;
        return;
    }

    for px in &mut img.pixels {
        if px.a <= 1e-5 {
            continue;
        }
        let inv_a = 1.0 / px.a;
        let dev = develop_linear_rgb([px.r * inv_a, px.g * inv_a, px.b * inv_a], cfg);
        px.r = dev[0] * px.a;
        px.g = dev[1] * px.a;
        px.b = dev[2] * px.a;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hot_shader::validate_wgsl;
    use ve_core::{
        BayerPattern, FrameRate, generate_synthetic_bayer_raw, solve_slam_6dof_trajectory,
    };

    #[test]
    fn v160_raw_wgsl_inpaint_deep_slam_and_debayer_all_work() {
        // 1. #84 第 14 本目 WGSL 静的検証
        validate_wgsl(RAW_DEBAYER_V160_WGSL)
            .expect("RAW_DEBAYER_V160_WGSL must pass naga validation");

        // 2. #84 Bayer RAW デベイヤ現像
        let raw = generate_synthetic_bayer_raw(48, 32, BayerPattern::Rggb, 14);
        let raw_cfg = CameraRawDevelopConfig {
            enabled: true,
            exposure_ev: 0.5,
            white_balance_kelvin: 6500.0,
            ..Default::default()
        };
        let mut img = develop_raw_bayer_frame_to_linear(&raw, &raw_cfg);
        assert_eq!((img.width, img.height), (48, 32));
        assert!(
            img.pixels
                .iter()
                .all(|p| p.r.is_finite() && p.g.is_finite() && p.b.is_finite())
        );

        // 3. #81 AI インペインティング & ロトマット 2.0
        let inp_cfg = AiInpaintRoto2Config {
            enabled: true,
            ..Default::default()
        };
        apply_inpaint_and_roto_matte_2_pass(&mut img, &inp_cfg);

        // 4. #82 Deep Compositing
        let deep_cfg = DeepCompositingConfig {
            enabled: true,
            ..Default::default()
        };
        apply_deep_compositing_pass(&mut img, &deep_cfg);

        // 5. #83 6DoF SLAM & AR Occlusion
        let mut slam_cfg = Slam6DofConfig::default();
        let rep = solve_slam_6dof_trajectory(16, FrameRate::FPS_30, &mut slam_cfg);
        assert_eq!(rep.keyframe_count, 16);
        apply_slam_ar_occlusion_pass(&mut img, &slam_cfg, 0.2);
        assert!(img.pixels.iter().any(|p| p.a > 0.5));
    }
}

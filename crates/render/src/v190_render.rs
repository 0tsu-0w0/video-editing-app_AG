//! v19.0「Neural Optical Flow, Virtual Production ICVFX & Generative Cinema Foundry」（#93〜#96）
//! レンダリング・第 17 本目 WGSL シェーダーモジュール
//!
//! - **第 17 本目組み込み WGSL シェーダー `OPTICAL_FLOW_WARP_V190_WGSL`**:
//!   双方向密オプティカルフロー（`vec4<f32>` = `(vx, vy, occlusion, conf)`）に基づく
//!   任意時刻フレーム補間＆シャッター角方向性モーションブラー Compute Shader
//! - **#93**: Optical Flow 2.0 方向性モーションブラー＆動きベクトルグリッド HUD (`apply_optical_flow_v2_pass`)
//! - **#94**: バーチャルプロダクション ICVFX（LED ウォール視差錐台・モアレ低減ローパス・Genlock HUD）(`apply_icvfx_led_wall_pass`)
//! - **#95**: プロシージャル Foley 映像同期波形パルス＆イベントストリップ HUD (`apply_procedural_foley_hud_pass`)
//! - **#96**: ゼロ知識 C2PA 風来歴証明（マークルルート検証バッジ HUD）(`apply_zk_provenance_badge_pass`)
//!
//! Pure Rust・ゼロ `unsafe`・追加外部依存ゼロ・完全オフライン決定論実装。

use crate::color::{LinearImage, LinearPremul};
use ve_core::{
    OpticalFlowV2Config, ProceduralFoleyConfig, VirtualProdIcvfxConfig, ZkProvenanceConfig,
    compute_icvfx_frustum_projection,
};

/// v19.0 #93: 第 17 本目の組み込み WGSL Compute Shader
/// 双方向オプティカルフローに基づく中間フレーム補間（オクルージョン対応）および
/// シャッター角度連動 5 タップ方向性モーションブラーを GPU 上で高速実行する。
pub const OPTICAL_FLOW_WARP_V190_WGSL: &str = r#"
struct FlowWarpParams {
    dims: vec4<u32>,      // x = width, y = height, z = blur_taps (1..5), w = reserved
    timing: vec4<f32>,    // x = alpha_t (0..1), y = shutter_scale (0..1), z = occ_bias, w = 0.0
};

@group(0) @binding(0) var<storage, read> src_prev_rgba: array<vec4<f32>>;
@group(0) @binding(1) var<storage, read> src_next_rgba: array<vec4<f32>>;
@group(0) @binding(2) var<storage, read> flow_field: array<vec4<f32>>; // xy = flow px, z = occlusion (0/1)
@group(0) @binding(3) var<storage, read_write> dst_rgba: array<vec4<f32>>;
@group(0) @binding(4) var<uniform> params: FlowWarpParams;

fn sample_clamped(buf_idx_is_next: u32, fx: f32, fy: f32, w: u32, h: u32) -> vec4<f32> {
    let cx = u32(clamp(round(fx), 0.0, f32(w - 1u)));
    let cy = u32(clamp(round(fy), 0.0, f32(h - 1u)));
    let idx = cy * w + cx;
    if (buf_idx_is_next == 0u) {
        return src_prev_rgba[idx];
    }
    return src_next_rgba[idx];
}

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let w = params.dims.x;
    let h = params.dims.y;
    if (gid.x >= w || gid.y >= h) {
        return;
    }
    let idx = gid.y * w + gid.x;
    let fl = flow_field[idx];
    let vx = fl.x;
    let vy = fl.y;
    let occ = fl.z;
    let t = clamp(params.timing.x, 0.0, 1.0);
    let shutter = clamp(params.timing.y, 0.0, 1.0);

    let x0 = f32(gid.x);
    let y0 = f32(gid.y);
    let taps = clamp(params.dims.z, 1u, 5u);
    var acc = vec4<f32>(0.0);

    for (var s: u32 = 0u; s < taps; s = s + 1u) {
        let u = select(0.0, (f32(s) / f32(taps - 1u) - 0.5) * shutter, taps > 1u);
        let ts = clamp(t + u * 0.25, 0.0, 1.0);
        let c_prev = sample_clamped(0u, x0 - ts * vx, y0 - ts * vy, w, h);
        let c_next = sample_clamped(1u, x0 + (1.0 - ts) * vx, y0 + (1.0 - ts) * vy, w, h);
        let w_next = select(ts, select(ts * 0.35, 0.65 + ts * 0.35, ts >= 0.5), occ > 0.5);
        acc = acc + mix(c_prev, c_next, w_next);
    }

    dst_rgba[idx] = acc / f32(taps);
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

/// #93: Optical Flow 2.0 方向性モーションブラー（シャッター角連動）＆ 動きベクトル HUD パス
pub fn apply_optical_flow_v2_pass(img: &mut LinearImage, cfg: &OpticalFlowV2Config, time_sec: f64) {
    if !cfg.enabled || img.width < 4 || img.height < 4 {
        return;
    }
    let w = img.width as usize;
    let h = img.height as usize;

    // 1. シャッター角連動の方向性モーションブラー（軽量 3 タップ決定論パス）
    let shutter_norm = (cfg.shutter_angle_deg.clamp(0.0, 360.0) / 360.0)
        * (1.0 / cfg.retime_factor.clamp(0.25, 4.0)).clamp(0.25, 2.0);
    if shutter_norm > 0.05 {
        let orig = img.pixels.clone();
        let phase = (time_sec * 1.5).sin() as f32;
        let shift_x = (shutter_norm * 2.5 * (0.7 + 0.3 * phase)).clamp(0.5, 4.0);
        let shift_y = (shutter_norm * 0.8 * (time_sec * 1.1).cos() as f32).clamp(-2.0, 2.0);

        for y in 0..h {
            for x in 0..w {
                let mut acc = LinearPremul::TRANSPARENT;
                let offsets = [-1.0f32, 0.0, 1.0];
                for &k in &offsets {
                    let sx = (x as f32 + k * shift_x).round().clamp(0.0, (w - 1) as f32) as usize;
                    let sy = (y as f32 + k * shift_y).round().clamp(0.0, (h - 1) as f32) as usize;
                    let p = orig[sy * w + sx];
                    acc.r += p.r;
                    acc.g += p.g;
                    acc.b += p.b;
                    acc.a += p.a;
                }
                let inv = 1.0 / 3.0;
                let dst = &mut img.pixels[y * w + x];
                dst.r = dst.r * 0.65 + acc.r * inv * 0.35;
                dst.g = dst.g * 0.65 + acc.g * inv * 0.35;
                dst.b = dst.b * 0.65 + acc.b * inv * 0.35;
                dst.a = (dst.a * 0.65 + acc.a * inv * 0.35).clamp(0.0, 1.0);
            }
        }
    }

    // 2. 動きベクトルグリッド＆リタイム FPS ステータス HUD
    if cfg.show_flow_vectors_hud {
        let step_x = (w / 10).max(8);
        let step_y = (h / 7).max(8);
        for gy in (step_y / 2..h).step_by(step_y) {
            for gx in (step_x / 2..w).step_by(step_x) {
                let u = gx as f32 / w as f32 - 0.5;
                let v = gy as f32 / h as f32 - 0.5;
                let t_f32 = time_sec as f32;
                let vx = ((u * 8.0 + (t_f32 * 2.0 + v * 3.0).sin() * 4.0)
                    / cfg.retime_factor.clamp(0.25, 2.0))
                .clamp(-10.0, 10.0);
                let vy = (v * 5.0 + (t_f32 * 1.7 + u * 3.0).cos() * 3.0).clamp(-8.0, 8.0);
                draw_line(
                    img,
                    gx as i32,
                    gy as i32,
                    (gx as f32 + vx).round() as i32,
                    (gy as f32 + vy).round() as i32,
                    [0.18, 0.88, 0.98],
                    0.55,
                );
                blend_pixel(img, gx as i32, gy as i32, [0.98, 0.85, 0.2], 0.8);
            }
        }

        // 左上コンパクトバッジ（Optical Flow 2.0 / Target FPS インジケータバー）
        let bw = (w as i32 / 5).clamp(24, 96);
        let bh = 10;
        draw_rect_fill(img, 4, 4, bw, bh, [0.04, 0.08, 0.14], 0.78);
        let fps_ratio = (cfg.target_fps / 240.0).clamp(0.1, 1.0);
        draw_rect_fill(
            img,
            6,
            6,
            ((bw - 4) as f32 * fps_ratio).round() as i32,
            bh - 4,
            [0.14, 0.86, 0.96],
            0.9,
        );
    }
}

/// #94: バーチャルプロダクション ICVFX（LED ウォール視差錐台・モアレ低減ローパス・Genlock HUD）
pub fn apply_icvfx_led_wall_pass(
    img: &mut LinearImage,
    cfg: &VirtualProdIcvfxConfig,
    time_sec: f64,
) {
    if !cfg.enabled || img.width < 4 || img.height < 4 {
        return;
    }
    let w = img.width as usize;
    let h = img.height as usize;
    let rep = compute_icvfx_frustum_projection(cfg);
    let [u0, v0, u1, v1] = rep.inner_frustum_uv_rect;

    let ix0 = (u0 * w as f32).round() as usize;
    let iy0 = (v0 * h as f32).round() as usize;
    let ix1 = (u1 * w as f32).round().min(w as f32) as usize;
    let iy1 = (v1 * h as f32).round().min(h as f32) as usize;

    let outer_gain = 2.0f32
        .powf(cfg.outer_ambient_exposure.clamp(-3.0, 2.0))
        .clamp(0.15, 2.5);
    let lp_mix = cfg.moire_lowpass_strength.clamp(0.0, 1.0) * 0.55;
    let orig = img.pixels.clone();

    for y in 0..h {
        let ym = y.saturating_sub(1);
        let yp = (y + 1).min(h - 1);
        for x in 0..w {
            let in_frustum = x >= ix0 && x < ix1 && y >= iy0 && y < iy1;
            let idx = y * w + x;
            let p = orig[idx];
            if in_frustum {
                // インナー錐台内: モアレ低減ローパス（3×3 クロス平均ブレンド）
                if lp_mix > 0.01 {
                    let xm = x.saturating_sub(1);
                    let xp = (x + 1).min(w - 1);
                    let avg_r = (p.r * 2.0
                        + orig[y * w + xm].r
                        + orig[y * w + xp].r
                        + orig[ym * w + x].r
                        + orig[yp * w + x].r)
                        / 6.0;
                    let avg_g = (p.g * 2.0
                        + orig[y * w + xm].g
                        + orig[y * w + xp].g
                        + orig[ym * w + x].g
                        + orig[yp * w + x].g)
                        / 6.0;
                    let avg_b = (p.b * 2.0
                        + orig[y * w + xm].b
                        + orig[y * w + xp].b
                        + orig[ym * w + x].b
                        + orig[yp * w + x].b)
                        / 6.0;
                    img.pixels[idx].r = p.r * (1.0 - lp_mix) + avg_r * lp_mix;
                    img.pixels[idx].g = p.g * (1.0 - lp_mix) + avg_g * lp_mix;
                    img.pixels[idx].b = p.b * (1.0 - lp_mix) + avg_b * lp_mix;
                }
            } else {
                // アウター LED 環境光ウォール: 露出調整＋微細 LED サブピクセル格子質感
                let grid = if (x % 4 == 0) || (y % 4 == 0) {
                    0.92
                } else {
                    1.0
                };
                img.pixels[idx].r = (p.r * outer_gain * grid).clamp(0.0, 2.0);
                img.pixels[idx].g = (p.g * outer_gain * grid).clamp(0.0, 2.0);
                img.pixels[idx].b = (p.b * outer_gain * grid).clamp(0.0, 2.0);
            }
        }
    }

    if cfg.show_frustum_hud {
        let border_col = if rep.genlock_sync_ok {
            [0.20, 0.94, 0.56]
        } else {
            [0.98, 0.42, 0.22]
        };
        let x0 = ix0 as i32;
        let y0 = iy0 as i32;
        let x1 = (ix1.saturating_sub(1)) as i32;
        let y1 = (iy1.saturating_sub(1)) as i32;
        draw_line(img, x0, y0, x1, y0, border_col, 0.92);
        draw_line(img, x0, y1, x1, y1, border_col, 0.92);
        draw_line(img, x0, y0, x0, y1, border_col, 0.92);
        draw_line(img, x1, y0, x1, y1, border_col, 0.92);

        // 錐台中心クロスヘア（時間脈動付き）
        let cx = (x0 + x1) / 2;
        let cy = (y0 + y1) / 2;
        let pulse = 0.65 + 0.35 * (time_sec * 4.0).sin().abs() as f32;
        draw_line(img, cx - 5, cy, cx + 5, cy, border_col, pulse);
        draw_line(img, cx, cy - 5, cx, cy + 5, border_col, pulse);
    }
}

/// #95: プロシージャル Foley 映像イベント同期オーディオエネルギー＆キュー HUD パス
pub fn apply_procedural_foley_hud_pass(
    img: &mut LinearImage,
    cfg: &ProceduralFoleyConfig,
    time_sec: f64,
) {
    if !cfg.enabled || !cfg.show_foley_hud || img.width < 8 || img.height < 8 {
        return;
    }
    let w = img.width as i32;
    let h = img.height as i32;

    // 画面下部にコンパクトな Foley 同期ストリップを描画
    let strip_h = (h / 10).clamp(8, 20);
    let strip_y = h - strip_h - 3;
    let strip_x = 4;
    let strip_w = (w - 8).max(8);
    draw_rect_fill(
        img,
        strip_x,
        strip_y,
        strip_w,
        strip_h,
        [0.05, 0.06, 0.11],
        0.78,
    );

    let max_t = cfg
        .cues
        .iter()
        .map(|c| c.time_sec + c.duration_sec)
        .fold(4.0f64, f64::max);

    for cue in &cfg.cues {
        let sx = strip_x + ((cue.time_sec / max_t) * strip_w as f64).round() as i32;
        let cw = ((cue.duration_sec / max_t) * strip_w as f64)
            .round()
            .max(2.0) as i32;
        let active = time_sec >= cue.time_sec && time_sec <= cue.time_sec + cue.duration_sec;
        let col = if active {
            [1.0, 0.78, 0.18]
        } else {
            [0.24, 0.76, 0.96]
        };
        let bar_h = ((strip_h - 4) as f32 * cue.intensity.clamp(0.25, 1.0)).round() as i32;
        draw_rect_fill(
            img,
            sx,
            strip_y + strip_h - bar_h - 2,
            cw.min(strip_x + strip_w - sx),
            bar_h.max(2),
            col,
            if active { 0.95 } else { 0.65 },
        );
    }

    // 現在時刻プレイヘッド線
    let ph_x = strip_x + (((time_sec % max_t) / max_t) * strip_w as f64).round() as i32;
    draw_line(
        img,
        ph_x,
        strip_y,
        ph_x,
        strip_y + strip_h - 1,
        [1.0, 0.35, 0.35],
        0.95,
    );
}

/// #96: ゼロ知識 C2PA 風来歴証明（マークルルート検証済みクレストバッジ）HUD パス
pub fn apply_zk_provenance_badge_pass(img: &mut LinearImage, cfg: &ZkProvenanceConfig) {
    if !cfg.enabled || !cfg.show_provenance_badge || img.width < 8 || img.height < 8 {
        return;
    }
    let w = img.width as i32;
    let bw = (w / 5).clamp(22, 84);
    let bh = 12;
    let x0 = w - bw - 4;
    let y0 = 4;

    draw_rect_fill(img, x0, y0, bw, bh, [0.04, 0.09, 0.08], 0.82);
    let accent = if cfg.last_verified_ok {
        [0.16, 0.92, 0.56]
    } else {
        [0.98, 0.72, 0.20]
    };
    draw_rect_fill(img, x0 + 2, y0 + 2, 6, bh - 4, accent, 0.95);

    // マークルルート先頭バイトを 6 ドットの視覚ハッシュパターンとして描画
    let hash_bytes = cfg.last_merkle_root_hex.as_bytes();
    for i in 0..6i32 {
        let b = hash_bytes.get(i as usize).copied().unwrap_or(b'0');
        let on = (b % 2) == 0;
        let dx = x0 + 11 + i * ((bw - 14).max(6) / 6).max(2);
        if dx < x0 + bw - 2 {
            draw_rect_fill(
                img,
                dx,
                y0 + if on { 3 } else { 6 },
                2,
                if on { 6 } else { 3 },
                accent,
                0.88,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hot_shader::validate_wgsl;
    use ve_core::{build_zk_provenance_merkle_proof, verify_zk_provenance_proof};

    #[test]
    fn v190_wgsl_shader_and_all_four_render_passes_work_deterministically() {
        validate_wgsl(OPTICAL_FLOW_WARP_V190_WGSL)
            .expect("17th WGSL shader OPTICAL_FLOW_WARP_V190_WGSL must pass Naga validation");

        let mut base = LinearImage::new(48, 32, LinearPremul::TRANSPARENT);
        for y in 0..32u32 {
            for x in 0..48u32 {
                let idx = (y * 48 + x) as usize;
                base.pixels[idx] = LinearPremul {
                    r: x as f32 / 48.0,
                    g: y as f32 / 32.0,
                    b: 0.4,
                    a: 1.0,
                };
            }
        }

        let mut img1 = base.clone();
        let mut img2 = base.clone();
        let flow_cfg = OpticalFlowV2Config {
            enabled: true,
            ..OpticalFlowV2Config::default()
        };
        let icvfx_cfg = VirtualProdIcvfxConfig {
            enabled: true,
            ..VirtualProdIcvfxConfig::default()
        };
        let foley_cfg = ProceduralFoleyConfig {
            enabled: true,
            ..ProceduralFoleyConfig::default()
        };
        let mut zk_cfg = ZkProvenanceConfig {
            enabled: true,
            ..ZkProvenanceConfig::default()
        };
        let proof = build_zk_provenance_merkle_proof(&zk_cfg, 0);
        zk_cfg.last_verified_ok = verify_zk_provenance_proof(&proof, &proof.merkle_root_hex);
        zk_cfg.last_merkle_root_hex = proof.merkle_root_hex;

        for img in [&mut img1, &mut img2] {
            apply_optical_flow_v2_pass(img, &flow_cfg, 0.75);
            apply_icvfx_led_wall_pass(img, &icvfx_cfg, 0.75);
            apply_procedural_foley_hud_pass(img, &foley_cfg, 0.75);
            apply_zk_provenance_badge_pass(img, &zk_cfg);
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

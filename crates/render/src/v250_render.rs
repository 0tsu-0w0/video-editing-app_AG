//! v25.0 レンダリングパス群 ＆ 第 23 本目組み込み WGSL Compute シェーダー（#117〜#120）
//!
//! - **#117**: `COLORCHECKER_CCM_V250_WGSL`（第 23 本目の組み込み WGSL Compute シェーダー）＆ `apply_colorchecker_ccm_pass`（ColorChecker 24 パッチ 3×3 CCM 色合わせ＋チャート HUD）
//! - **#118**: `apply_rolling_shutter_breathing_pass`（CMOS 走査線シアー＆フォーカスブリージング補正ワープ）
//! - **#119**: `apply_control_surface_v3_hud_pass`（MIDI 2.0 / Mackie HUI / EuCon 8-ch モーターフェーダーバンク HUD）
//! - **#120**: `apply_multi_region_localize_hud_pass`（マルチリージョン自動ローカライズ進行バッジ HUD）
//!
//! Pure Rust・ゼロ `unsafe`・追加外部依存ゼロ・完全オフライン決定論実装。

use ve_core::{
    ColorCheckerMatchConfig, ControlSurfaceV3Config, MultiRegionLocalizeConfig,
    RollingShutterBreathingConfig, SensorReadoutDirection, analyze_rolling_shutter_and_breathing,
    colorchecker_24_reference_linear, plan_multi_region_localization_packages,
};

use crate::{LinearImage, LinearPremul};

/// v25.0 #117: 第 23 本目の組み込み WGSL Compute シェーダー —
/// ColorChecker 24 パッチ最小二乗 3×3 CCM リニア空間カラーマッチ＆ブレンド
pub const COLORCHECKER_CCM_V250_WGSL: &str = r#"
struct CcmMatchParams {
    width: u32,
    height: u32,
    strength: f32,
    show_hud: u32,
    row0: vec4<f32>,
    row1: vec4<f32>,
    row2: vec4<f32>,
};

@group(0) @binding(0) var<storage, read> src_pixels: array<vec4<f32>>;
@group(0) @binding(1) var<storage, read_write> dst_pixels: array<vec4<f32>>;
@group(0) @binding(2) var<uniform> params: CcmMatchParams;

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= params.width || gid.y >= params.height) {
        return;
    }
    let idx = gid.y * params.width + gid.x;
    let src = src_pixels[idx];
    let rgb = src.rgb;
    let mr = dot(params.row0.xyz, rgb);
    let mg = dot(params.row1.xyz, rgb);
    let mb = dot(params.row2.xyz, rgb);
    let matched = clamp(vec3<f32>(mr, mg, mb), vec3<f32>(0.0), vec3<f32>(2.0));
    let k = clamp(params.strength, 0.0, 1.0);
    let out_rgb = mix(rgb, matched, k);
    dst_pixels[idx] = vec4<f32>(out_rgb, src.a);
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

/// #117: ColorChecker 24 パッチ 3×3 CCM リニア色合わせ＆ミニチャート HUD パス
pub fn apply_colorchecker_ccm_pass(img: &mut LinearImage, cfg: &ColorCheckerMatchConfig) {
    if !cfg.enabled || img.pixels.is_empty() {
        return;
    }
    let m = cfg.ccm_3x3;
    let k = cfg.match_strength.clamp(0.0, 1.0);
    for px in &mut img.pixels {
        let mr = (m[0] * px.r + m[1] * px.g + m[2] * px.b).clamp(0.0, 2.0);
        let mg = (m[3] * px.r + m[4] * px.g + m[5] * px.b).clamp(0.0, 2.0);
        let mb = (m[6] * px.r + m[7] * px.g + m[8] * px.b).clamp(0.0, 2.0);
        px.r = px.r * (1.0 - k) + mr * k;
        px.g = px.g * (1.0 - k) + mg * k;
        px.b = px.b * (1.0 - k) + mb * k;
    }

    if cfg.show_chart_hud && img.width >= 48 && img.height >= 32 {
        let refs = colorchecker_24_reference_linear();
        let cell = ((img.width as usize) / 48).clamp(3, 8);
        let x0 = 6;
        let y0 = 6;
        fill_rect(
            img,
            [x0 - 2, y0 - 2, x0 + cell * 6 + 7, y0 + cell * 4 + 5],
            [0.03, 0.03, 0.04, 0.80],
        );
        for (idx, col) in refs.iter().enumerate() {
            let cx = x0 + (idx % 6) * (cell + 1);
            let cy = y0 + (idx / 6) * (cell + 1);
            fill_rect(
                img,
                [cx, cy, cx + cell, cy + cell],
                [col[0], col[1], col[2], 0.92],
            );
        }
    }
}

/// #118: スマートローリングシャッター＆レンズブリージング補正ワープパス
pub fn apply_rolling_shutter_breathing_pass(
    img: &mut LinearImage,
    cfg: &RollingShutterBreathingConfig,
) {
    if !cfg.enabled || img.width < 8 || img.height < 8 {
        return;
    }
    let w = img.width as usize;
    let h = img.height as usize;
    let rep = analyze_rolling_shutter_and_breathing(cfg, img.width, img.height);
    let src = img.pixels.clone();

    let cx = (w as f32) * 0.5;
    let cy = (h as f32) * 0.5;
    let inv_scale = 1.0 / (rep.breathing_compensation_scale * rep.safe_crop_zoom).max(0.25);

    for y in 0..h {
        let yn = (y as f32) / ((h - 1).max(1) as f32) - 0.5;
        let row = y * w;
        for x in 0..w {
            let xn = (x as f32) / ((w - 1).max(1) as f32) - 0.5;
            let (skew_dx, skew_dy) = match cfg.readout_direction {
                SensorReadoutDirection::TopToBottom => (-yn * rep.max_skew_px, 0.0),
                SensorReadoutDirection::BottomToTop => (yn * rep.max_skew_px, 0.0),
                SensorReadoutDirection::LeftToRight => (0.0, -xn * rep.max_skew_px),
            };
            let sx = (cx + ((x as f32) - cx) * inv_scale + skew_dx).round() as isize;
            let sy = (cy + ((y as f32) - cy) * inv_scale + skew_dy).round() as isize;
            img.pixels[row + x] = sample_clamped(&src, w, h, sx, sy);
        }
    }

    if cfg.show_warp_hud && w >= 32 && h >= 24 {
        fill_rect(
            img,
            [w.saturating_sub(36), 6, w.saturating_sub(6), 14],
            [0.24, 0.88, 0.72, 0.82],
        );
    }
}

/// #119: コントロールサーフェス 3.0（8-ch モーターフェーダーバンク）HUD パス
pub fn apply_control_surface_v3_hud_pass(img: &mut LinearImage, cfg: &ControlSurfaceV3Config) {
    if !cfg.enabled || !cfg.show_fader_hud || img.width < 48 || img.height < 32 {
        return;
    }
    let w = img.width as usize;
    let h = img.height as usize;
    let panel_w = (w / 3).clamp(44, 140);
    let panel_h = (h / 5).clamp(20, 48);
    let x0 = 6;
    let y0 = h.saturating_sub(panel_h + 6);
    fill_rect(
        img,
        [x0, y0, x0 + panel_w, y0 + panel_h],
        [0.04, 0.05, 0.08, 0.78],
    );

    let count = cfg.channels.len().clamp(1, 8);
    let slot_w = ((panel_w.saturating_sub(8)) / count).max(3);
    for (i, ch) in cfg.channels.iter().take(count).enumerate() {
        let bx0 = x0 + 4 + i * slot_w;
        let max_bh = panel_h.saturating_sub(6).max(4);
        let bh = ((max_bh as f32) * ch.fader_norm.clamp(0.05, 1.0)).round() as usize;
        let by1 = y0 + panel_h.saturating_sub(3);
        let by0 = by1.saturating_sub(bh);
        let col = if ch.mute {
            [0.55, 0.20, 0.20, 0.85]
        } else if ch.touch_writing {
            [0.98, 0.34, 0.22, 0.92]
        } else {
            [0.25, 0.82, 0.96, 0.88]
        };
        fill_rect(
            img,
            [bx0, by0, bx0 + slot_w.saturating_sub(1).max(2), by1],
            col,
        );
    }
}

/// #120: マルチリージョン自動ローカライズ・パッケージャ HUD パス
pub fn apply_multi_region_localize_hud_pass(
    img: &mut LinearImage,
    cfg: &MultiRegionLocalizeConfig,
) {
    if !cfg.enabled || !cfg.show_localize_hud || img.width < 40 || img.height < 24 {
        return;
    }
    let w = img.width as usize;
    let h = img.height as usize;
    let rep = plan_multi_region_localization_packages(cfg);
    let badge_w = (w / 4).clamp(28, 110);
    let badge_h = (h / 16).clamp(6, 14);
    let col = if rep.all_within_natural_stretch {
        [0.16, 0.88, 0.52, 0.82]
    } else {
        [0.96, 0.58, 0.14, 0.86]
    };
    fill_rect(
        img,
        [
            w.saturating_sub(badge_w + 6),
            h.saturating_sub(badge_h + 6),
            w.saturating_sub(6),
            h.saturating_sub(6),
        ],
        col,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hot_shader::validate_wgsl;

    #[test]
    fn v250_23rd_wgsl_shader_and_all_four_render_passes_are_deterministic() {
        validate_wgsl(COLORCHECKER_CCM_V250_WGSL)
            .expect("23rd WGSL shader COLORCHECKER_CCM_V250_WGSL must validate");

        let mut img_a = LinearImage::new(
            160,
            96,
            LinearPremul {
                r: 0.28,
                g: 0.42,
                b: 0.54,
                a: 1.0,
            },
        );
        fill_rect(&mut img_a, [40, 20, 120, 76], [0.90, 0.50, 0.22, 1.0]);
        let mut img_b = img_a.clone();
        let before = img_a.pixels.clone();

        let ccm_cfg = ColorCheckerMatchConfig {
            enabled: true,
            ccm_3x3: [1.08, -0.04, 0.0, -0.02, 0.96, 0.02, 0.0, -0.03, 1.12],
            ..Default::default()
        };
        let rs_cfg = RollingShutterBreathingConfig {
            enabled: true,
            ..Default::default()
        };
        let surf_cfg = ControlSurfaceV3Config {
            enabled: true,
            ..Default::default()
        };
        let loc_cfg = MultiRegionLocalizeConfig {
            enabled: true,
            ..Default::default()
        };

        for img in [&mut img_a, &mut img_b] {
            apply_rolling_shutter_breathing_pass(img, &rs_cfg);
            apply_colorchecker_ccm_pass(img, &ccm_cfg);
            apply_control_surface_v3_hud_pass(img, &surf_cfg);
            apply_multi_region_localize_hud_pass(img, &loc_cfg);
        }

        assert_eq!(
            img_a.pixels, img_b.pixels,
            "v25.0 render passes must be deterministic"
        );
        assert_ne!(
            img_a.pixels, before,
            "v25.0 render passes must visibly modify frame"
        );
        assert!(
            img_a
                .pixels
                .iter()
                .all(|p| p.r.is_finite() && p.g.is_finite() && p.b.is_finite() && p.a.is_finite())
        );
    }
}

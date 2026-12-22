//! v29.0 (#133〜#136): 27本目の組み込み WGSL シェーダー（プロ・クロマキーヤー＆スピル抑制／エッジデコンタミネーション）＋
//! 4 つの決定論レンダリング＆HUD パス。

use crate::color::{LinearImage, LinearPremul};
use ve_core::project::Scene;
use ve_core::v290_keyer_continuity_daw_webrtc::{
    DawInterchangeConfig, ProChromaKeyerConfig, ProKeyerViewMode, ShotContinuityConfig,
    WebRtcReviewConfig, audit_shot_continuity, build_whip_sdp_offer,
    evaluate_pro_chroma_keyer_quality, evaluate_pro_keyer_pixel, export_daw_interchange_bundle,
};

/// 27本目の組み込み WGSL シェーダー: プロ・クロマキーヤー＆スピル抑制／エッジデコンタミネーション Compute パス
pub const PRO_CHROMA_KEYER_V290_WGSL: &str = r#"
struct KeyerUniforms {
    dims: vec4<u32>,    // width, height, screen_color (0=green, 1=blue, 2=custom), view_mode (0=final, 1=alpha, 2=spill, 3=status)
    params: vec4<f32>,  // clip_black, clip_white, spill_suppression, edge_decontaminate
    custom: vec4<f32>,  // custom_r, custom_g, custom_b, screen_balance
};

@group(0) @binding(0) var<storage, read> src_pixels: array<vec4<f32>>;
@group(0) @binding(1) var<storage, read_write> dst_pixels: array<vec4<f32>>;
@group(0) @binding(2) var<uniform> u: KeyerUniforms;

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let w = u.dims.x;
    let h = u.dims.y;
    if (gid.x >= w || gid.y >= h) {
        return;
    }
    let idx = gid.y * w + gid.x;
    let px = src_pixels[idx];
    let r = px.x;
    let g = px.y;
    let b = px.z;
    let bal = clamp(u.custom.w, 0.0, 1.0);
    let screen_kind = u.dims.z;
    let view_mode = u.dims.w;

    var raw_fg = 1.0;
    var spill_raw = 0.0;

    if (screen_kind == 0u) {
        let sec = r * bal + b * (1.0 - bal);
        spill_raw = max(g - sec, 0.0);
        raw_fg = clamp(1.0 - spill_raw * 1.85, 0.0, 1.0);
    } else if (screen_kind == 1u) {
        let sec = r * bal + g * (1.0 - bal);
        spill_raw = max(b - sec, 0.0);
        raw_fg = clamp(1.0 - spill_raw * 1.85, 0.0, 1.0);
    } else {
        let dr = r - u.custom.x;
        let dg = g - u.custom.y;
        let db = b - u.custom.z;
        let dist = sqrt(dr * dr + dg * dg + db * db);
        spill_raw = max(0.65 - dist, 0.0);
        raw_fg = clamp(dist, 0.0, 1.0);
    }

    let denom = max(u.params.y - u.params.x, 0.02);
    let alpha = clamp((raw_fg - u.params.x) / denom, 0.0, 1.0);
    let edge_factor = clamp(4.0 * alpha * (1.0 - alpha), 0.0, 1.0);
    let suppress_k = clamp(u.params.z + edge_factor * u.params.w * 0.35, 0.0, 1.0);

    var or = r;
    var og = g;
    var ob = b;

    if (screen_kind == 0u) {
        let target_g = min(r * bal + b * (1.0 - bal), g);
        og = g + (target_g - g) * suppress_k;
        let decontam = spill_raw * edge_factor * u.params.w * 0.18;
        or = clamp(or + decontam * 0.5, 0.0, 1.5);
        ob = clamp(ob + decontam * 0.5, 0.0, 1.5);
    } else if (screen_kind == 1u) {
        let target_b = min(r * bal + g * (1.0 - bal), b);
        ob = b + (target_b - b) * suppress_k;
        let decontam = spill_raw * edge_factor * u.params.w * 0.18;
        or = clamp(or + decontam * 0.5, 0.0, 1.5);
        og = clamp(og + decontam * 0.5, 0.0, 1.5);
    } else {
        let luma = 0.2126 * r + 0.7152 * g + 0.0722 * b;
        let k = spill_raw * suppress_k;
        or = mix(r, luma, k);
        og = mix(g, luma, k);
        ob = mix(b, luma, k);
    }

    var out_rgb = vec3<f32>(max(or, 0.0), max(og, 0.0), max(ob, 0.0));
    var out_a = alpha * px.w;

    if (view_mode == 1u) {
        out_rgb = vec3<f32>(alpha, alpha, alpha);
        out_a = 1.0;
    } else if (view_mode == 2u) {
        let sp_vis = clamp(spill_raw * 2.2, 0.0, 1.0);
        out_rgb = vec3<f32>(sp_vis, sp_vis * 0.35, 0.15);
        out_a = 1.0;
    } else if (view_mode == 3u) {
        if (alpha > 0.92) {
            out_rgb = vec3<f32>(0.95, 0.95, 0.95);
        } else if (alpha < 0.08) {
            out_rgb = vec3<f32>(0.05, 0.08, 0.12);
        } else {
            out_rgb = vec3<f32>(0.98, 0.55, 0.12);
        }
        out_a = 1.0;
    } else {
        out_rgb = out_rgb * alpha;
    }

    dst_pixels[idx] = vec4<f32>(out_rgb, out_a);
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

/// #133: プロ・クロマキーヤー（スピル抑制＆エッジデコンタミネーション）決定論 CPU パス
pub fn apply_pro_chroma_keyer_v290_pass(canvas: &mut LinearImage, cfg: &ProChromaKeyerConfig) {
    if !cfg.enabled || canvas.width == 0 || canvas.height == 0 {
        return;
    }
    let c = cfg.sanitized();
    let w = canvas.width as usize;
    let h = canvas.height as usize;

    for y in 0..h {
        for x in 0..w {
            let idx = y * w + x;
            let px = canvas.pixels[idx];
            let (or, og, ob, alpha, spill) = evaluate_pro_keyer_pixel(px.r, px.g, px.b, &c);
            canvas.pixels[idx] = match c.view_mode {
                ProKeyerViewMode::FinalComposite => {
                    // 透過背景に暗いチェッカーボードをわずかに合成してエッジ確認性を高める
                    let checker = if ((x / 8) + (y / 8)).is_multiple_of(2) {
                        0.08
                    } else {
                        0.13
                    };
                    let inv_a = 1.0 - alpha;
                    LinearPremul {
                        r: or * alpha + checker * inv_a,
                        g: og * alpha + checker * inv_a,
                        b: ob * alpha + checker * inv_a,
                        a: px.a.max(alpha),
                    }
                }
                ProKeyerViewMode::AlphaMatte => LinearPremul {
                    r: alpha,
                    g: alpha,
                    b: alpha,
                    a: 1.0,
                },
                ProKeyerViewMode::SpillMap => {
                    let sv = (spill * 2.2).clamp(0.0, 1.0);
                    LinearPremul {
                        r: sv,
                        g: sv * 0.35,
                        b: 0.15,
                        a: 1.0,
                    }
                }
                ProKeyerViewMode::StatusOverlay => {
                    if alpha > 0.92 {
                        LinearPremul {
                            r: 0.95,
                            g: 0.95,
                            b: 0.95,
                            a: 1.0,
                        }
                    } else if alpha < 0.08 {
                        LinearPremul {
                            r: 0.05,
                            g: 0.08,
                            b: 0.12,
                            a: 1.0,
                        }
                    } else {
                        LinearPremul {
                            r: 0.98,
                            g: 0.55,
                            b: 0.12,
                            a: 1.0,
                        }
                    }
                }
            };
        }
    }

    if c.show_matte_hud && canvas.width >= 64 && canvas.height >= 48 {
        let rep = evaluate_pro_chroma_keyer_quality(&c);
        let bw = (canvas.width / 4).clamp(44, 160);
        let bh = (canvas.height / 9).clamp(16, 36);
        let x0 = 8;
        let y0 = canvas.height.saturating_sub(bh + 18);
        fill_rect_alpha(canvas, x0, y0, bw, bh, [0.04, 0.09, 0.06], 0.84);
        let ratio = (rep.matte_separation_score / 100.0).clamp(0.1, 1.0);
        let fw = (((bw.saturating_sub(10)) as f32) * ratio).round() as u32;
        fill_rect_alpha(
            canvas,
            x0 + 5,
            y0 + 4,
            fw.max(6),
            bh.saturating_sub(8).max(4),
            [0.24, 0.92, 0.44],
            0.92,
        );
    }
}

/// #134: AI ショット連続性チェッカー＆180 度ルール監査 HUD パス
pub fn apply_shot_continuity_hud_pass(canvas: &mut LinearImage, cfg: &ShotContinuityConfig) {
    if !cfg.enabled || !cfg.show_continuity_hud || canvas.width < 64 || canvas.height < 48 {
        return;
    }
    let rep = audit_shot_continuity(cfg);
    let bw = (canvas.width / 4).clamp(44, 168);
    let bh = (canvas.height / 9).clamp(16, 36);
    let x0 = canvas.width.saturating_sub(bw + 8);
    let y0 = 8;
    fill_rect_alpha(canvas, x0, y0, bw, bh, [0.08, 0.06, 0.12], 0.84);
    let col = if rep.passed {
        [0.24, 0.88, 0.62]
    } else {
        [0.98, 0.42, 0.24]
    };
    let ratio = (rep.continuity_score / 100.0).clamp(0.12, 1.0);
    let fw = (((bw.saturating_sub(10)) as f32) * ratio).round() as u32;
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

/// #135: タイムコード同期 DAW 連携（Reaper .rpp / AAF）ステータス HUD パス
pub fn apply_daw_interchange_hud_pass(
    canvas: &mut LinearImage,
    scene: &Scene,
    cfg: &DawInterchangeConfig,
) {
    if !cfg.enabled || !cfg.show_daw_hud || canvas.width < 64 || canvas.height < 48 {
        return;
    }
    let rep = export_daw_interchange_bundle(scene, cfg);
    let bw = (canvas.width / 5).clamp(40, 148);
    let bh = (canvas.height / 10).clamp(14, 32);
    let x0 = 8;
    let y0 = 8;
    fill_rect_alpha(canvas, x0, y0, bw, bh, [0.06, 0.08, 0.14], 0.82);
    let col = if rep.roundtrip_valid {
        [0.34, 0.78, 0.98]
    } else {
        [0.96, 0.30, 0.30]
    };
    let track_ratio = ((rep.track_count as f32) / 8.0).clamp(0.2, 1.0);
    let fw = (((bw.saturating_sub(10)) as f32) * track_ratio).round() as u32;
    fill_rect_alpha(
        canvas,
        x0 + 5,
        y0 + 4,
        fw.max(6),
        bh.saturating_sub(8).max(4),
        col,
        0.90,
    );
}

/// #136: 低遅延 WebRTC / WHIP リモート試写ルーム LIVE バッジ HUD パス
pub fn apply_webrtc_review_hud_pass(
    canvas: &mut LinearImage,
    scene: &Scene,
    cfg: &WebRtcReviewConfig,
) {
    if !cfg.enabled || !cfg.show_webrtc_hud || canvas.width < 64 || canvas.height < 48 {
        return;
    }
    let rep = build_whip_sdp_offer(scene, cfg);
    let bw = (canvas.width / 4).clamp(44, 156);
    let bh = (canvas.height / 10).clamp(14, 32);
    let x0 = canvas.width.saturating_sub(bw + 8);
    let y0 = canvas.height.saturating_sub(bh + 18);
    fill_rect_alpha(canvas, x0, y0, bw, bh, [0.12, 0.05, 0.08], 0.84);
    let col = if rep.sdp_valid && rep.meets_latency_target {
        [0.96, 0.28, 0.44]
    } else {
        [0.96, 0.74, 0.22]
    };
    let ratio = (1.0 - (rep.estimated_glass_to_glass_ms as f32 / 300.0)).clamp(0.2, 1.0);
    let fw = (((bw.saturating_sub(10)) as f32) * ratio).round() as u32;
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
    fn v290_27th_wgsl_shader_and_all_four_render_passes_are_deterministic() {
        assert!(
            validate_wgsl(PRO_CHROMA_KEYER_V290_WGSL).is_ok(),
            "27th WGSL pro_chroma_keyer_v290 must pass naga validation"
        );

        let scene = Scene::new("v290", 96, 64, FrameRate::FPS_60);
        // 緑スクリーン背景＋中央に肌色前景
        let mut base = LinearImage::new(
            96,
            64,
            LinearPremul {
                r: 0.05,
                g: 0.86,
                b: 0.12,
                a: 1.0,
            },
        );
        for y in 16..48 {
            for x in 28..68 {
                base.pixels[y * 96 + x] = LinearPremul {
                    r: 0.76,
                    g: 0.54,
                    b: 0.42,
                    a: 1.0,
                };
            }
        }

        let keyer = ProChromaKeyerConfig {
            enabled: true,
            ..Default::default()
        };
        let cont = ShotContinuityConfig {
            enabled: true,
            ..Default::default()
        };
        let daw = DawInterchangeConfig {
            enabled: true,
            ..Default::default()
        };
        let rtc = WebRtcReviewConfig {
            enabled: true,
            ..Default::default()
        };

        let mut a = base.clone();
        let mut b = base.clone();
        for img in [&mut a, &mut b] {
            apply_pro_chroma_keyer_v290_pass(img, &keyer);
            apply_shot_continuity_hud_pass(img, &cont);
            apply_daw_interchange_hud_pass(img, &scene, &daw);
            apply_webrtc_review_hud_pass(img, &scene, &rtc);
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

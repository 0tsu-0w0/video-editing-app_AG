//! v21.0 レンダリングパス群 ＆ 第 19 本目組み込み WGSL Compute シェーダー（#101〜#104）
//!
//! - **#101**: `apply_lan_fabric_hud_pass` — 分散型 LAN GPU レンダーファブリックのタイル分割グリッド＆耐障害ノード割当 HUD
//! - **#102**: `AR_LIVE_STUDIO_V210_WGSL`（第 19 本目の組み込み WGSL Compute シェーダー）＆ `apply_ar_live_studio_pass`（クロマキー不要前景分離＋スピル抑制＋3D 仮想セット＆仮想モニター合成）
//! - **#103**: `apply_stage_dmx_ltc_hud_pass` — DMX512 Art-Net チャンネルバー＆SMPTE LTC タイムコード波形 HUD
//! - **#104**: `apply_pro_qc_scopes_hud_pass` — CIE 1931 xy 色度図＋ガモット三角形＋3D LUT スライス＋L/R 位相リサージュ＋4x True Peak HUD
//!
//! Pure Rust・ゼロ `unsafe`・追加外部依存ゼロ・完全オフライン決定論実装。

use ve_core::{
    ArLiveStudioConfig, GamutStandard, LanRenderFabricConfig, ProQcScopeConfig,
    StageLightingSyncConfig, VirtualSetTheme, analyze_pro_qc_scopes,
    estimate_keyless_foreground_matte, generate_dmx_artnet_and_osc_frame,
    linear_srgb_to_cie1931_xy, schedule_lan_render_tiles, synthesize_smpte_ltc_pcm,
};

use crate::{LinearImage, LinearPremul};

/// v21.0 #102: 第 19 本目の組み込み WGSL Compute シェーダー —
/// リアルタイム AR ライブスタジオ（クロマキー不要前景マット＋スピル抑制＋3D 仮想セット合成）
pub const AR_LIVE_STUDIO_V210_WGSL: &str = r#"
struct ArStudioParams {
    width: u32,
    height: u32,
    matte_threshold: f32,
    edge_feather: f32,
    spill_suppression: f32,
    camera_yaw_norm: f32,
    camera_pitch_norm: f32,
    ambient_reflect: f32,
    monitor_r: f32,
    monitor_g: f32,
    monitor_b: f32,
    theme_id: u32,
};

@group(0) @binding(0) var<uniform> params: ArStudioParams;
@group(0) @binding(1) var<storage, read> src_rgba: array<vec4<f32>>;
@group(0) @binding(2) var<storage, read_write> dst_rgba: array<vec4<f32>>;

fn luma709(c: vec3<f32>) -> f32 {
    return dot(c, vec3<f32>(0.2126, 0.7152, 0.0722));
}

fn eval_virtual_set(uv: vec2<f32>) -> vec3<f32> {
    let horizon = clamp(0.58 + params.camera_pitch_norm * 0.14, 0.35, 0.80);
    let pan_u = uv.x + params.camera_yaw_norm * 0.18;
    var base_top = vec3<f32>(0.04, 0.08, 0.16);
    var base_bot = vec3<f32>(0.02, 0.04, 0.08);
    if (params.theme_id == 1u) {
        base_top = vec3<f32>(0.12, 0.03, 0.18);
        base_bot = vec3<f32>(0.03, 0.08, 0.14);
    } else if (params.theme_id == 2u) {
        base_top = vec3<f32>(0.18, 0.15, 0.12);
        base_bot = vec3<f32>(0.10, 0.09, 0.08);
    } else if (params.theme_id == 3u) {
        base_top = vec3<f32>(0.03, 0.10, 0.14);
        base_bot = vec3<f32>(0.01, 0.03, 0.06);
    }

    if (uv.y >= horizon) {
        let depth = max(uv.y - horizon, 0.01);
        let gx = fract((pan_u - 0.5) / depth * 0.65);
        let gy = fract(0.18 / depth);
        let grid = select(0.0, 1.0, gx < 0.05 || gy < 0.07);
        let accent = vec3<f32>(params.monitor_r, params.monitor_g, params.monitor_b);
        return mix(base_bot, accent * 0.45, grid * 0.65);
    }

    let sky = mix(base_top, base_bot * 1.4, uv.y / max(horizon, 0.01));
    let in_mon = uv.x >= 0.58 && uv.x <= 0.92 && uv.y >= 0.14 && uv.y <= 0.42;
    if (in_mon) {
        let mon_c = vec3<f32>(params.monitor_r, params.monitor_g, params.monitor_b);
        let scan = 0.85 + 0.15 * sin(uv.y * 120.0);
        return mon_c * 0.55 * scan;
    }
    return sky;
}

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= params.width || gid.y >= params.height) {
        return;
    }
    let idx = gid.y * params.width + gid.x;
    let src = src_rgba[idx];
    let uv = vec2<f32>(
        (f32(gid.x) + 0.5) / f32(max(params.width, 1u)),
        (f32(gid.y) + 0.5) / f32(max(params.height, 1u)),
    );

    let bg_ref = src_rgba[0u].rgb;
    let diff = length(src.rgb - bg_ref);
    let dx = (uv.x - 0.5) / 0.34;
    let dy = (uv.y - 0.56) / 0.44;
    let prior = exp(-0.5 * (dx * dx + dy * dy));
    let score = diff * 0.65 + prior * 0.35;
    let feather = max(params.edge_feather * 0.25, 0.02);
    let alpha = smoothstep(params.matte_threshold - feather, params.matte_threshold + feather, score);

    let lum = luma709(src.rgb);
    let despill = mix(src.rgb, vec3<f32>(lum), params.spill_suppression * (1.0 - alpha) * 0.65);
    let set_rgb = eval_virtual_set(uv);
    let edge_band = alpha * (1.0 - alpha) * 4.0;
    let fg_lit = despill + set_rgb * (edge_band * params.ambient_reflect * 0.35);
    let out_rgb = mix(set_rgb, fg_lit, alpha);
    dst_rgba[idx] = vec4<f32>(clamp(out_rgb, vec3<f32>(0.0), vec3<f32>(4.0)), max(src.a, 1.0));
}
"#;

#[inline]
fn blend_pixel(img: &mut LinearImage, x: u32, y: u32, color: [f32; 3], alpha: f32) {
    if x >= img.width || y >= img.height || alpha <= 0.0 {
        return;
    }
    let a = alpha.clamp(0.0, 1.0);
    let idx = (y * img.width + x) as usize;
    if let Some(px) = img.pixels.get_mut(idx) {
        px.r = px.r * (1.0 - a) + color[0] * a;
        px.g = px.g * (1.0 - a) + color[1] * a;
        px.b = px.b * (1.0 - a) + color[2] * a;
        px.a = px.a.max(a);
    }
}

fn fill_rect(img: &mut LinearImage, x0: u32, y0: u32, w: u32, h: u32, color: [f32; 3], alpha: f32) {
    let x1 = (x0 + w).min(img.width);
    let y1 = (y0 + h).min(img.height);
    for y in y0.min(img.height)..y1 {
        for x in x0.min(img.width)..x1 {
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
    for s in 0..=steps {
        let t = s as f32 / steps as f32;
        let x = (x0 as f32 + (x1 - x0) as f32 * t).round() as i32;
        let y = (y0 as f32 + (y1 - y0) as f32 * t).round() as i32;
        if x >= 0 && y >= 0 {
            blend_pixel(img, x as u32, y as u32, color, alpha);
        }
    }
}

/// #101: 分散型 LAN マルチマシン GPU レンダーファブリックのタイル分割＆ノード割当 HUD を重畳する。
pub fn apply_lan_fabric_hud_pass(
    img: &mut LinearImage,
    cfg: &LanRenderFabricConfig,
    frame_index: u64,
) {
    if !cfg.enabled || !cfg.hud_overlay || img.width < 16 || img.height < 16 {
        return;
    }
    let plan = schedule_lan_render_tiles(cfg, img.width, img.height, 1_500, frame_index);
    let palette: [[f32; 3]; 4] = [
        [0.18, 0.82, 0.96],
        [0.32, 0.92, 0.45],
        [0.98, 0.72, 0.20],
        [0.86, 0.42, 0.98],
    ];

    for a in &plan.assignments {
        let color = if a.reassigned_from.is_some() {
            [0.98, 0.30, 0.25]
        } else {
            palette[(a.tile_index as usize) % palette.len()]
        };
        let x0 = a.x;
        let y0 = a.y;
        let x1 = (a.x + a.width).saturating_sub(1).min(img.width - 1);
        let y1 = (a.y + a.height).saturating_sub(1).min(img.height - 1);
        for x in x0..=x1 {
            blend_pixel(img, x, y0, color, 0.65);
            blend_pixel(img, x, y1, color, 0.65);
        }
        for y in y0..=y1 {
            blend_pixel(img, x0, y, color, 0.65);
            blend_pixel(img, x1, y, color, 0.65);
        }
        fill_rect(img, x0 + 3, y0 + 3, 6, 4, color, 0.85);
    }

    let bar_w = (img.width / 3).max(48);
    fill_rect(img, 6, 6, bar_w, 12, [0.04, 0.06, 0.10], 0.75);
    let badge_col = if plan.sha256_verified {
        [0.20, 0.95, 0.48]
    } else {
        [0.95, 0.20, 0.20]
    };
    fill_rect(img, 9, 9, 10, 6, badge_col, 0.95);
    let ratio = (plan.active_nodes as f32 / cfg.nodes.len().max(1) as f32).clamp(0.0, 1.0);
    let fill_w = ((bar_w.saturating_sub(24)) as f32 * ratio).round() as u32;
    fill_rect(img, 22, 10, fill_w, 4, [0.22, 0.78, 0.98], 0.90);
}

fn eval_virtual_set_cpu(uv_x: f32, uv_y: f32, cfg: &ArLiveStudioConfig) -> [f32; 3] {
    let pitch_norm = cfg.camera_pitch_deg / 25.0;
    let yaw_norm = cfg.camera_yaw_deg / 45.0;
    let horizon = (0.58 + pitch_norm * 0.14).clamp(0.35, 0.80);
    let pan_u = uv_x + yaw_norm * 0.18;

    let (base_top, base_bot) = match cfg.theme {
        VirtualSetTheme::NewsBroadcastDesk => ([0.04, 0.08, 0.18], [0.02, 0.04, 0.09]),
        VirtualSetTheme::CyberEsportsArena => ([0.14, 0.03, 0.20], [0.03, 0.09, 0.16]),
        VirtualSetTheme::MinimalistLoft => ([0.20, 0.17, 0.14], [0.10, 0.09, 0.08]),
        VirtualSetTheme::SciFiCommandBridge => ([0.02, 0.11, 0.15], [0.01, 0.04, 0.07]),
    };
    let mon = cfg.virtual_monitor_tint;

    if uv_y >= horizon {
        let depth = (uv_y - horizon).max(0.01);
        let gx = ((pan_u - 0.5) / depth * 0.65).rem_euclid(1.0);
        let gy = (0.18 / depth).rem_euclid(1.0);
        let grid = if gx < 0.05 || gy < 0.07 { 0.65 } else { 0.0 };
        return [
            base_bot[0] * (1.0 - grid) + mon[0] * 0.45 * grid,
            base_bot[1] * (1.0 - grid) + mon[1] * 0.45 * grid,
            base_bot[2] * (1.0 - grid) + mon[2] * 0.45 * grid,
        ];
    }

    let sky_t = (uv_y / horizon.max(0.01)).clamp(0.0, 1.0);
    let mut rgb = [
        base_top[0] * (1.0 - sky_t) + base_bot[0] * 1.4 * sky_t,
        base_top[1] * (1.0 - sky_t) + base_bot[1] * 1.4 * sky_t,
        base_top[2] * (1.0 - sky_t) + base_bot[2] * 1.4 * sky_t,
    ];

    if cfg.virtual_monitor_enabled {
        let mx0 = (0.58 + yaw_norm * 0.12).clamp(0.05, 0.64);
        let mx1 = (mx0 + 0.34).min(0.98);
        let my0 = (0.14 + pitch_norm * 0.08).clamp(0.04, 0.50);
        let my1 = (my0 + 0.28).min(horizon - 0.02);
        if uv_x >= mx0 && uv_x <= mx1 && uv_y >= my0 && uv_y <= my1 {
            let border = (uv_x - mx0) < 0.012
                || (mx1 - uv_x) < 0.012
                || (uv_y - my0) < 0.012
                || (my1 - uv_y) < 0.012;
            if border {
                rgb = [0.75, 0.85, 0.95];
            } else {
                let scan = 0.85 + 0.15 * (uv_y * 120.0).sin();
                rgb = [
                    mon[0] * 0.55 * scan,
                    mon[1] * 0.55 * scan,
                    mon[2] * 0.55 * scan,
                ];
            }
        }
    }
    rgb
}

/// #102: クロマキー不要セグメンテーション＋スピル抑制＋3D 仮想セット合成を適用する。
pub fn apply_ar_live_studio_pass(img: &mut LinearImage, cfg: &ArLiveStudioConfig) {
    if !cfg.enabled || img.width < 8 || img.height < 8 {
        return;
    }
    let w = img.width as usize;
    let h = img.height as usize;
    let n = w * h;
    if img.pixels.len() < n {
        return;
    }
    let mut luma = Vec::with_capacity(n);
    let mut sat = Vec::with_capacity(n);

    for px in img.pixels.iter().take(n) {
        let y = 0.2126 * px.r + 0.7152 * px.g + 0.0722 * px.b;
        let max_c = px.r.max(px.g).max(px.b);
        let min_c = px.r.min(px.g).min(px.b);
        luma.push(y);
        sat.push((max_c - min_c).clamp(0.0, 2.0));
    }

    let (matte, _rep) = estimate_keyless_foreground_matte(&luma, &sat, w, h, cfg);
    if matte.len() != n {
        return;
    }

    for y in 0..h {
        let uv_y = (y as f32 + 0.5) / h as f32;
        for x in 0..w {
            let uv_x = (x as f32 + 0.5) / w as f32;
            let i = y * w + x;
            let alpha = matte[i];
            let px = img.pixels[i];
            let lum = luma[i];

            let despill_k = cfg.spill_suppression * (1.0 - alpha) * 0.65;
            let dr = px.r * (1.0 - despill_k) + lum * despill_k;
            let dg = px.g * (1.0 - despill_k) + lum * despill_k;
            let db = px.b * (1.0 - despill_k) + lum * despill_k;

            let set_rgb = eval_virtual_set_cpu(uv_x, uv_y, cfg);
            let edge_band = alpha * (1.0 - alpha) * 4.0 * cfg.ambient_reflect_strength * 0.35;
            let fr = dr + set_rgb[0] * edge_band;
            let fg = dg + set_rgb[1] * edge_band;
            let fb = db + set_rgb[2] * edge_band;

            img.pixels[i] = LinearPremul {
                r: (set_rgb[0] * (1.0 - alpha) + fr * alpha).clamp(0.0, 4.0),
                g: (set_rgb[1] * (1.0 - alpha) + fg * alpha).clamp(0.0, 4.0),
                b: (set_rgb[2] * (1.0 - alpha) + fb * alpha).clamp(0.0, 4.0),
                a: px.a.max(1.0),
            };
        }
    }

    if cfg.show_matte_pip && img.width >= 32 && img.height >= 24 {
        let pip_w = (img.width / 4).max(16);
        let pip_h = (img.height / 4).max(12);
        let ox = img.width - pip_w - 4;
        let oy = img.height - pip_h - 4;
        for py in 0..pip_h {
            let sy = ((py as usize) * h) / (pip_h as usize);
            for px in 0..pip_w {
                let sx = ((px as usize) * w) / (pip_w as usize);
                let m = matte[sy.min(h - 1) * w + sx.min(w - 1)];
                blend_pixel(img, ox + px, oy + py, [m, m, m], 0.95);
            }
        }
    }
}

/// #103: DMX512 Art-Net チャンネルメータ＆SMPTE LTC タイムコード波形ストリップ HUD を重畳する。
pub fn apply_stage_dmx_ltc_hud_pass(
    img: &mut LinearImage,
    cfg: &StageLightingSyncConfig,
    time_sec: f64,
) {
    if !cfg.enabled || !cfg.show_dmx_hud || img.width < 32 || img.height < 24 {
        return;
    }

    let cx0 = img.width / 4;
    let cx1 = (img.width * 3 / 4).max(cx0 + 1);
    let cy0 = img.height / 4;
    let cy1 = (img.height * 3 / 4).max(cy0 + 1);
    let mut sum_rgb = [0.0f32; 3];
    let mut cnt = 0usize;
    for y in (cy0..cy1).step_by(4) {
        for x in (cx0..cx1).step_by(4) {
            let idx = (y * img.width + x) as usize;
            if let Some(px) = img.pixels.get(idx) {
                sum_rgb[0] += px.r;
                sum_rgb[1] += px.g;
                sum_rgb[2] += px.b;
                cnt += 1;
            }
        }
    }
    let dominant = if cnt > 0 {
        [
            (sum_rgb[0] / cnt as f32).clamp(0.0, 1.0),
            (sum_rgb[1] / cnt as f32).clamp(0.0, 1.0),
            (sum_rgb[2] / cnt as f32).clamp(0.0, 1.0),
        ]
    } else {
        [0.8, 0.5, 0.3]
    };

    let seq = ((time_sec.max(0.0) * 30.0) as u64 % 256) as u8;
    let dmx = generate_dmx_artnet_and_osc_frame(cfg, time_sec, dominant, seq);
    let (ltc_pcm, _) = synthesize_smpte_ltc_pcm(cfg, time_sec, 8_000, 1);

    let hud_w = (img.width / 3).clamp(64, 220);
    let hud_h = 34u32.min(img.height.saturating_sub(8));
    let ox = 6u32;
    let oy = img.height.saturating_sub(hud_h + 6);
    fill_rect(img, ox, oy, hud_w, hud_h, [0.04, 0.04, 0.08], 0.80);

    let bar_area_h = (hud_h / 2).max(8);
    let bars = 16u32;
    let step_x = ((hud_w - 8) / bars).max(2);
    for b in 0..bars {
        let v = dmx.channels[b as usize] as f32 / 255.0;
        let bh = ((bar_area_h.saturating_sub(3)) as f32 * v).round() as u32;
        let bx = ox + 4 + b * step_x;
        let by = oy + bar_area_h - bh;
        let col = if b % 4 == 0 {
            [0.98, 0.85, 0.25]
        } else if b % 4 == 1 {
            [0.95, 0.25, 0.25]
        } else if b % 4 == 2 {
            [0.25, 0.92, 0.42]
        } else {
            [0.25, 0.65, 0.98]
        };
        fill_rect(img, bx, by, (step_x - 1).max(1), bh, col, 0.92);
    }

    let ltc_y_mid = oy + bar_area_h + ((hud_h - bar_area_h) / 2);
    let ltc_amp_px = ((hud_h - bar_area_h) / 2).saturating_sub(2).max(1) as f32;
    if !ltc_pcm.is_empty() {
        for dx in 0..hud_w.saturating_sub(8) {
            let s_idx = ((dx as usize) * ltc_pcm.len()) / (hud_w.saturating_sub(8).max(1) as usize);
            let s = ltc_pcm[s_idx.min(ltc_pcm.len() - 1)];
            let y_off = (s.signum() * ltc_amp_px).round() as i32;
            let py = (ltc_y_mid as i32 - y_off).clamp(0, img.height as i32 - 1) as u32;
            blend_pixel(img, ox + 4 + dx, py, [0.30, 0.95, 0.88], 0.92);
        }
    }
}

/// #104: CIE 1931 xy 色度図・3D LUT 格子スライス・オーディオ位相リサージュ・4x True Peak HUD を重畳する。
pub fn apply_pro_qc_scopes_hud_pass(img: &mut LinearImage, cfg: &ProQcScopeConfig, time_sec: f64) {
    if !cfg.enabled || img.width < 64 || img.height < 48 {
        return;
    }
    let op = cfg.hud_opacity.clamp(0.125, 1.0);
    let mut rgb_samples = Vec::with_capacity(256);
    let step_x = (img.width / 16).max(1);
    let step_y = (img.height / 16).max(1);
    for y in (0..img.height).step_by(step_y as usize) {
        for x in (0..img.width).step_by(step_x as usize) {
            let idx = (y * img.width + x) as usize;
            if let Some(px) = img.pixels.get(idx) {
                rgb_samples.push([px.r, px.g, px.b]);
            }
        }
    }

    let mut left = Vec::with_capacity(64);
    let mut right = Vec::with_capacity(64);
    for i in 0..64 {
        let ph = (time_sec as f32) * 6.0 + (i as f32) * 0.25;
        left.push(ph.sin() * 0.55);
        right.push((ph + 0.18).sin() * 0.52);
    }
    let report = analyze_pro_qc_scopes(&rgb_samples, &left, &right, cfg);

    let panel_w = (img.width / 2).clamp(96, 240);
    let panel_h = (img.height / 3).clamp(44, 96);
    let ox = img.width.saturating_sub(panel_w + 6);
    let oy = 6u32;
    fill_rect(img, ox, oy, panel_w, panel_h, [0.03, 0.04, 0.07], 0.82 * op);

    let cie_s = panel_h.saturating_sub(8);
    if cfg.show_cie1931_diagram && cie_s >= 16 {
        let cx0 = ox + 4;
        let cy0 = oy + 4;
        fill_rect(img, cx0, cy0, cie_s, cie_s, [0.06, 0.07, 0.11], 0.90 * op);
        let to_px = |x: f32, y: f32| -> (i32, i32) {
            let px = cx0 as i32 + (x.clamp(0.0, 0.85) / 0.85 * (cie_s - 1) as f32).round() as i32;
            let py = cy0 as i32
                + ((1.0 - y.clamp(0.0, 0.90) / 0.90) * (cie_s - 1) as f32).round() as i32;
            (px, py)
        };
        let tri = cfg.target_gamut.primaries_xy();
        let tri_col = match cfg.target_gamut {
            GamutStandard::Rec709 => [0.35, 0.95, 0.45],
            GamutStandard::DciP3 => [0.98, 0.78, 0.22],
            GamutStandard::Rec2020 => [0.32, 0.82, 0.98],
        };
        let p0 = to_px(tri[0].0, tri[0].1);
        let p1 = to_px(tri[1].0, tri[1].1);
        let p2 = to_px(tri[2].0, tri[2].1);
        draw_line(img, p0.0, p0.1, p1.0, p1.1, tri_col, op);
        draw_line(img, p1.0, p1.1, p2.0, p2.1, tri_col, op);
        draw_line(img, p2.0, p2.1, p0.0, p0.1, tri_col, op);

        for &rgb in rgb_samples.iter().take(128) {
            let (cx, cy) = linear_srgb_to_cie1931_xy(rgb);
            let (px, py) = to_px(cx, cy);
            if px >= 0 && py >= 0 {
                blend_pixel(
                    img,
                    px as u32,
                    py as u32,
                    [
                        rgb[0].clamp(0.2, 1.0),
                        rgb[1].clamp(0.2, 1.0),
                        rgb[2].clamp(0.2, 1.0),
                    ],
                    0.85 * op,
                );
            }
        }
    }

    let lut_x0 = ox + cie_s + 10;
    if cfg.show_lut_cube_slice && lut_x0 + cie_s <= ox + panel_w - 24 {
        let cy0 = oy + 4;
        for gy in 0..cie_s {
            let g_in = 1.0 - (gy as f32 / cie_s.max(1) as f32);
            for gx in 0..cie_s {
                let r_in = gx as f32 / cie_s.max(1) as f32;
                let r_out =
                    ((r_in - 0.5) * cfg.lut_contrast_gain + 0.5 + cfg.lut_warmth_shift * 0.25)
                        .clamp(0.0, 1.0);
                let g_out = ((g_in - 0.5) * cfg.lut_contrast_gain + 0.5).clamp(0.0, 1.0);
                let b_out = ((0.5 - cfg.lut_warmth_shift * 0.25) * 0.8).clamp(0.0, 1.0);
                blend_pixel(img, lut_x0 + gx, cy0 + gy, [r_out, g_out, b_out], 0.85 * op);
            }
        }
    }

    let right_x = ox + panel_w.saturating_sub(20);
    if cfg.show_audio_phase_lissajous && right_x > ox + 16 {
        let mid_y = oy + panel_h / 2;
        let corr_norm = (report.audio_phase_correlation + 1.0) * 0.5;
        let corr_col = if report.mono_compatible {
            [0.24, 0.94, 0.55]
        } else {
            [0.96, 0.25, 0.25]
        };
        let bar_h = ((panel_h.saturating_sub(10)) as f32 * corr_norm).round() as u32;
        fill_rect(
            img,
            right_x,
            oy + panel_h - 4 - bar_h,
            6,
            bar_h,
            corr_col,
            0.90 * op,
        );
        blend_pixel(img, right_x + 3, mid_y, [1.0, 1.0, 1.0], op);
    }

    if cfg.show_true_peak_meter {
        let tp_x = ox + panel_w.saturating_sub(10);
        let tp_norm = ((report.true_peak_4x_dbtp + 48.0) / 48.0).clamp(0.0, 1.0);
        let tp_h = ((panel_h.saturating_sub(10)) as f32 * tp_norm).round() as u32;
        let tp_col = if report.true_peak_pass {
            [0.25, 0.88, 0.96]
        } else {
            [0.98, 0.22, 0.22]
        };
        fill_rect(
            img,
            tp_x,
            oy + panel_h - 4 - tp_h,
            6,
            tp_h,
            tp_col,
            0.95 * op,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hot_shader::validate_wgsl;

    #[test]
    fn v210_wgsl_shader_and_all_four_render_passes_are_deterministic() {
        validate_wgsl(AR_LIVE_STUDIO_V210_WGSL).expect("AR_LIVE_STUDIO_V210_WGSL must validate");

        let mut img_a = LinearImage::new(160, 96, LinearPremul::TRANSPARENT);
        for y in 0..96u32 {
            for x in 0..160u32 {
                let idx = (y * 160 + x) as usize;
                let in_subj = (55..105).contains(&x) && (20..82).contains(&y);
                img_a.pixels[idx] = LinearPremul {
                    r: if in_subj { 0.82 } else { 0.08 },
                    g: if in_subj { 0.56 } else { 0.10 },
                    b: if in_subj { 0.44 } else { 0.14 },
                    a: 1.0,
                };
            }
        }
        let mut img_b = img_a.clone();
        let before = img_a.pixels.clone();

        let ar_cfg = ArLiveStudioConfig {
            enabled: true,
            show_matte_pip: true,
            ..Default::default()
        };
        let fabric_cfg = LanRenderFabricConfig {
            enabled: true,
            ..Default::default()
        };
        let dmx_cfg = StageLightingSyncConfig {
            enabled: true,
            ..Default::default()
        };
        let qc_cfg = ProQcScopeConfig {
            enabled: true,
            ..Default::default()
        };

        for img in [&mut img_a, &mut img_b] {
            apply_ar_live_studio_pass(img, &ar_cfg);
            apply_lan_fabric_hud_pass(img, &fabric_cfg, 12);
            apply_stage_dmx_ltc_hud_pass(img, &dmx_cfg, 2.5);
            apply_pro_qc_scopes_hud_pass(img, &qc_cfg, 2.5);
        }

        assert_eq!(
            img_a.pixels, img_b.pixels,
            "v21.0 passes must be deterministic"
        );
        assert_ne!(
            img_a.pixels, before,
            "v21.0 passes must visibly modify frame"
        );
        assert!(
            img_a
                .pixels
                .iter()
                .all(|p| p.r.is_finite() && p.g.is_finite() && p.b.is_finite() && p.a.is_finite())
        );
    }
}

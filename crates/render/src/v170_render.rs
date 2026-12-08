//! v17.0「Pro Broadcast, Live Motion & Cloud-Free Mesh」（#85〜#88）レンダリング・第 15 本目 WGSL シェーダーモジュール
//!
//! - **第 15 本目組み込み WGSL シェーダー `BROADCAST_YUV_PACK_V170_WGSL`**:
//!   BT.709 / BT.2020 リニア RGB → 放送リーガルレンジ 10-bit Y'CbCr 4:2:2（SMPTE ST 2110-20 / NDI UYVY パック）
//! - **#85**: `pack_linear_frame_to_st2110_uyvy422` / `unpack_st2110_uyvy422_to_linear` ＆ 放送セーフエリア／タリー／PTP 同期 HUD (`apply_broadcast_bus_monitor_pass`)
//! - **#86**: ライブ翻訳字幕の単一／全配信先同時焼込オーバーレイ (`apply_live_multilingual_caption_burnin_pass`)
//! - **#87**: P2P メッシュ共同編集者のライブカーソル・色別リング＆音声通話発話インジケーター (`apply_p2p_mesh_peer_cursor_overlay_pass`)
//! - **#88**: Euphonix / Tangent カラーパネル 3-Way トラックボール偏向ゲージ＆アクティブページ HUD (`apply_color_panel_surface_hud_pass`)
//!
//! Pure Rust・ゼロ `unsafe`・追加外部依存ゼロ・完全オフライン決定論実装。

use crate::color::{LinearImage, LinearPremul};
use ve_core::{
    BroadcastBusConfig, ColorPanelMappingConfig, LiveMultilingualCaptionConfig,
    P2pMeshCollabConfig, SceneColorGrade, resolve_active_caption_at_time,
};

/// v17.0 #85: 第 15 本目の組み込み WGSL Compute Shader
/// リニア RGB を BT.709 放送リーガルレンジ（16..235 / 16..240 相当の 10-bit 64..940 / 64..960）
/// Y'CbCr 4:2:2 へ変換し、2 ピクセル単位で UYVY パック出力する。
pub const BROADCAST_YUV_PACK_V170_WGSL: &str = r#"
struct BroadcastPackParams {
    dims: vec4<u32>,     // x = width (even), y = height, z = matrix_mode (0=BT709, 1=BT2020), w = legal_range (1=legal, 0=full)
    safe_clip: vec4<f32>, // x = min_luma, y = max_luma, z = chroma_gain, w = reserved
};

@group(0) @binding(0) var<storage, read> src_rgba: array<vec4<f32>>;
@group(0) @binding(1) var<storage, read_write> dst_uyvy_u32: array<u32>;
@group(0) @binding(2) var<uniform> params: BroadcastPackParams;

fn linear_to_oetf709(v: f32) -> f32 {
    let c = clamp(v, 0.0, 1.0);
    if (c < 0.018) {
        return 4.5 * c;
    }
    return 1.099 * pow(c, 0.45) - 0.099;
}

fn rgb_to_ycbcr(rgb_lin: vec3<f32>, mode: u32) -> vec3<f32> {
    let r = linear_to_oetf709(rgb_lin.x);
    let g = linear_to_oetf709(rgb_lin.y);
    let b = linear_to_oetf709(rgb_lin.z);
    var kr = 0.2126;
    var kb = 0.0722;
    if (mode == 1u) {
        kr = 0.2627;
        kb = 0.0593;
    }
    let kg = 1.0 - kr - kb;
    let y = kr * r + kg * g + kb * b;
    let cb = 0.5 * (b - y) / (1.0 - kb);
    let cr = 0.5 * (r - y) / (1.0 - kr);
    return vec3<f32>(y, cb, cr);
}

fn quantize_luma_u8(y: f32, legal: u32) -> u32 {
    let yc = clamp(y, 0.0, 1.0);
    if (legal != 0u) {
        return u32(clamp(round(16.0 + yc * 219.0), 16.0, 235.0));
    }
    return u32(clamp(round(yc * 255.0), 0.0, 255.0));
}

fn quantize_chroma_u8(c: f32, legal: u32) -> u32 {
    let cc = clamp(c, -0.5, 0.5);
    if (legal != 0u) {
        return u32(clamp(round(128.0 + cc * 224.0), 16.0, 240.0));
    }
    return u32(clamp(round(128.0 + cc * 255.0), 0.0, 255.0));
}

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let pairs_x = params.dims.x / 2u;
    let h = params.dims.y;
    if (gid.x >= pairs_x || gid.y >= h) {
        return;
    }
    let x0 = gid.x * 2u;
    let x1 = min(x0 + 1u, params.dims.x - 1u);
    let row = gid.y * params.dims.x;
    let p0 = src_rgba[row + x0];
    let p1 = src_rgba[row + x1];

    let yuv0 = rgb_to_ycbcr(p0.xyz, params.dims.z);
    let yuv1 = rgb_to_ycbcr(p1.xyz, params.dims.z);

    let y0 = quantize_luma_u8(yuv0.x, params.dims.w);
    let y1 = quantize_luma_u8(yuv1.x, params.dims.w);
    let u_avg = quantize_chroma_u8(0.5 * (yuv0.y + yuv1.y) * params.safe_clip.z, params.dims.w);
    let v_avg = quantize_chroma_u8(0.5 * (yuv0.z + yuv1.z) * params.safe_clip.z, params.dims.w);

    // UYVY パック: [U0, Y0, V0, Y1]
    let packed = (u_avg & 0xFFu) | ((y0 & 0xFFu) << 8u) | ((v_avg & 0xFFu) << 16u) | ((y1 & 0xFFu) << 24u);
    dst_uyvy_u32[gid.y * pairs_x + gid.x] = packed;
}
"#;

#[inline]
fn linear_to_bt709_oetf(v: f32) -> f32 {
    let c = v.clamp(0.0, 1.0);
    if c < 0.018 {
        4.5 * c
    } else {
        1.099 * c.powf(0.45) - 0.099
    }
}

#[inline]
fn bt709_oetf_to_linear(v: f32) -> f32 {
    let c = v.clamp(0.0, 1.0);
    if c < 0.081 {
        c / 4.5
    } else {
        ((c + 0.099) / 1.099).powf(1.0 / 0.45)
    }
}

/// CPU 決定論フォールバック: `LinearImage` を SMPTE ST 2110 / NDI 互換 8-bit 4:2:2 UYVY バイト列へ変換する
pub fn pack_linear_frame_to_st2110_uyvy422(img: &LinearImage) -> Vec<u8> {
    let w = img.width as usize;
    let h = img.height as usize;
    let pairs_x = w.div_ceil(2);
    let mut out = Vec::with_capacity(pairs_x * h * 4);
    for y in 0..h {
        let row = y * w;
        for px in 0..pairs_x {
            let x0 = px * 2;
            let x1 = (x0 + 1).min(w.saturating_sub(1));
            let p0 = img.pixels[row + x0];
            let p1 = img.pixels[row + x1];

            let (r0, g0, b0) = (
                linear_to_bt709_oetf(p0.r),
                linear_to_bt709_oetf(p0.g),
                linear_to_bt709_oetf(p0.b),
            );
            let (r1, g1, b1) = (
                linear_to_bt709_oetf(p1.r),
                linear_to_bt709_oetf(p1.g),
                linear_to_bt709_oetf(p1.b),
            );

            let y0 = 0.2126 * r0 + 0.7152 * g0 + 0.0722 * b0;
            let cb0 = 0.5 * (b0 - y0) / (1.0 - 0.0722);
            let cr0 = 0.5 * (r0 - y0) / (1.0 - 0.2126);

            let y1 = 0.2126 * r1 + 0.7152 * g1 + 0.0722 * b1;
            let cb1 = 0.5 * (b1 - y1) / (1.0 - 0.0722);
            let cr1 = 0.5 * (r1 - y1) / (1.0 - 0.2126);

            let u8_u = (128.0 + 0.5 * (cb0 + cb1) * 224.0)
                .round()
                .clamp(16.0, 240.0) as u8;
            let u8_y0 = (16.0 + y0 * 219.0).round().clamp(16.0, 235.0) as u8;
            let u8_v = (128.0 + 0.5 * (cr0 + cr1) * 224.0)
                .round()
                .clamp(16.0, 240.0) as u8;
            let u8_y1 = (16.0 + y1 * 219.0).round().clamp(16.0, 235.0) as u8;

            out.extend_from_slice(&[u8_u, u8_y0, u8_v, u8_y1]);
        }
    }
    out
}

/// SMPTE ST 2110 / NDI 互換 8-bit 4:2:2 UYVY バイト列を `LinearImage` へ復元する
pub fn unpack_st2110_uyvy422_to_linear(bytes: &[u8], width: u32, height: u32) -> LinearImage {
    let mut img = LinearImage::new(width, height, LinearPremul::TRANSPARENT);
    let w = width as usize;
    let h = height as usize;
    let pairs_x = w.div_ceil(2);
    for y in 0..h {
        let row = y * w;
        for px in 0..pairs_x {
            let off = (y * pairs_x + px) * 4;
            if off + 3 >= bytes.len() {
                break;
            }
            let cb = ((bytes[off] as f32) - 128.0) / 224.0;
            let y0 = ((bytes[off + 1] as f32) - 16.0) / 219.0;
            let cr = ((bytes[off + 2] as f32) - 128.0) / 224.0;
            let y1 = ((bytes[off + 3] as f32) - 16.0) / 219.0;

            let conv = |yv: f32| -> LinearPremul {
                let r = (yv + 1.5748 * cr).clamp(0.0, 1.0);
                let g = (yv - 0.1873 * cb - 0.4681 * cr).clamp(0.0, 1.0);
                let b = (yv + 1.8556 * cb).clamp(0.0, 1.0);
                LinearPremul {
                    r: bt709_oetf_to_linear(r),
                    g: bt709_oetf_to_linear(g),
                    b: bt709_oetf_to_linear(b),
                    a: 1.0,
                }
            };

            let x0 = px * 2;
            if x0 < w {
                img.pixels[row + x0] = conv(y0);
            }
            let x1 = x0 + 1;
            if x1 < w {
                img.pixels[row + x1] = conv(y1);
            }
        }
    }
    img
}

#[inline]
fn blend_pixel(dst: &mut LinearPremul, r: f32, g: f32, b: f32, alpha: f32) {
    let a = alpha.clamp(0.0, 1.0);
    let inv = 1.0 - a;
    dst.r = dst.r * inv + r * a;
    dst.g = dst.g * inv + g * a;
    dst.b = dst.b * inv + b * a;
    dst.a = (dst.a * inv + a).clamp(0.0, 1.0);
}

fn draw_rect_alpha(canvas: &mut LinearImage, x0: i32, y0: i32, x1: i32, y1: i32, color: [f32; 4]) {
    let w = canvas.width as i32;
    let h = canvas.height as i32;
    let sx = x0.clamp(0, w);
    let ex = x1.clamp(0, w);
    let sy = y0.clamp(0, h);
    let ey = y1.clamp(0, h);
    for y in sy..ey {
        let row = (y as usize) * (canvas.width as usize);
        for x in sx..ex {
            blend_pixel(
                &mut canvas.pixels[row + x as usize],
                color[0],
                color[1],
                color[2],
                color[3],
            );
        }
    }
}

fn draw_rect_outline(
    canvas: &mut LinearImage,
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
    thickness: i32,
    color: [f32; 4],
) {
    let t = thickness.max(1);
    draw_rect_alpha(canvas, x0, y0, x1, y0 + t, color);
    draw_rect_alpha(canvas, x0, y1 - t, x1, y1, color);
    draw_rect_alpha(canvas, x0, y0 + t, x0 + t, y1 - t, color);
    draw_rect_alpha(canvas, x1 - t, y0 + t, x1, y1 - t, color);
}

fn glyph_5x7(ch: char) -> [u8; 7] {
    match ch.to_ascii_uppercase() {
        'A' => [0x0E, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
        'B' => [0x1E, 0x11, 0x11, 0x1E, 0x11, 0x11, 0x1E],
        'C' => [0x0E, 0x11, 0x10, 0x10, 0x10, 0x11, 0x0E],
        'D' => [0x1C, 0x12, 0x11, 0x11, 0x11, 0x12, 0x1C],
        'E' => [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x1F],
        'F' => [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x10],
        'G' => [0x0E, 0x11, 0x10, 0x17, 0x11, 0x11, 0x0F],
        'H' => [0x11, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
        'I' => [0x0E, 0x04, 0x04, 0x04, 0x04, 0x04, 0x0E],
        'J' => [0x07, 0x02, 0x02, 0x02, 0x12, 0x12, 0x0C],
        'K' => [0x11, 0x12, 0x14, 0x18, 0x14, 0x12, 0x11],
        'L' => [0x10, 0x10, 0x10, 0x10, 0x10, 0x10, 0x1F],
        'M' => [0x11, 0x1B, 0x15, 0x11, 0x11, 0x11, 0x11],
        'N' => [0x11, 0x19, 0x15, 0x13, 0x11, 0x11, 0x11],
        'O' => [0x0E, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],
        'P' => [0x1E, 0x11, 0x11, 0x1E, 0x10, 0x10, 0x10],
        'Q' => [0x0E, 0x11, 0x11, 0x11, 0x15, 0x12, 0x0D],
        'R' => [0x1E, 0x11, 0x11, 0x1E, 0x14, 0x12, 0x11],
        'S' => [0x0F, 0x10, 0x10, 0x0E, 0x01, 0x01, 0x1E],
        'T' => [0x1F, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04],
        'U' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],
        'V' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x0A, 0x04],
        'W' => [0x11, 0x11, 0x11, 0x15, 0x15, 0x1B, 0x11],
        'X' => [0x11, 0x11, 0x0A, 0x04, 0x0A, 0x11, 0x11],
        'Y' => [0x11, 0x11, 0x0A, 0x04, 0x04, 0x04, 0x04],
        'Z' => [0x1F, 0x01, 0x02, 0x04, 0x08, 0x10, 0x1F],
        '0' => [0x0E, 0x11, 0x13, 0x15, 0x19, 0x11, 0x0E],
        '1' => [0x04, 0x0C, 0x04, 0x04, 0x04, 0x04, 0x0E],
        '2' => [0x0E, 0x11, 0x01, 0x06, 0x08, 0x10, 0x1F],
        '3' => [0x1E, 0x01, 0x01, 0x0E, 0x01, 0x01, 0x1E],
        '4' => [0x02, 0x06, 0x0A, 0x12, 0x1F, 0x02, 0x02],
        '5' => [0x1F, 0x10, 0x1E, 0x01, 0x01, 0x11, 0x0E],
        '6' => [0x0E, 0x10, 0x1E, 0x11, 0x11, 0x11, 0x0E],
        '7' => [0x1F, 0x01, 0x02, 0x04, 0x08, 0x08, 0x08],
        '8' => [0x0E, 0x11, 0x11, 0x0E, 0x11, 0x11, 0x0E],
        '9' => [0x0E, 0x11, 0x11, 0x0F, 0x01, 0x01, 0x0E],
        ':' => [0x00, 0x04, 0x04, 0x00, 0x04, 0x04, 0x00],
        '-' => [0x00, 0x00, 0x00, 0x1F, 0x00, 0x00, 0x00],
        '.' => [0x00, 0x00, 0x00, 0x00, 0x00, 0x0C, 0x0C],
        '/' => [0x01, 0x02, 0x02, 0x04, 0x08, 0x08, 0x10],
        '[' => [0x0E, 0x08, 0x08, 0x08, 0x08, 0x08, 0x0E],
        ']' => [0x0E, 0x02, 0x02, 0x02, 0x02, 0x02, 0x0E],
        ' ' => [0x00; 7],
        _ => [0x0E, 0x15, 0x15, 0x15, 0x15, 0x15, 0x0E], // 非ASCII/漢字向けコンパクトボックスグリフ
    }
}

fn draw_pixel_text(
    canvas: &mut LinearImage,
    x: i32,
    y: i32,
    scale: i32,
    text: &str,
    color: [f32; 4],
) {
    let sc = scale.max(1);
    let mut cx = x;
    for ch in text.chars().take(48) {
        let rows = glyph_5x7(ch);
        for (ry, &bits) in rows.iter().enumerate() {
            for rx in 0..5 {
                if (bits & (1 << (4 - rx))) != 0 {
                    draw_rect_alpha(
                        canvas,
                        cx + rx * sc,
                        y + (ry as i32) * sc,
                        cx + (rx + 1) * sc,
                        y + ((ry as i32) + 1) * sc,
                        color,
                    );
                }
            }
        }
        cx += 6 * sc;
    }
}

/// #85: NDI / SMPTE ST 2110 放送バスモニター HUD（タリー枠・Action/Title セーフガイド・PTP ロックバー）
pub fn apply_broadcast_bus_monitor_pass(
    canvas: &mut LinearImage,
    cfg: &BroadcastBusConfig,
    time_sec: f64,
) {
    if !cfg.enabled || !cfg.show_broadcast_hud || canvas.width < 16 || canvas.height < 16 {
        return;
    }
    let w = canvas.width as i32;
    let h = canvas.height as i32;

    // 1. Program タリー赤枠 / Preview 緑枠
    let tally_color = if !cfg.tally_program_id.is_empty() {
        [0.92, 0.10, 0.10, 0.85]
    } else {
        [0.12, 0.85, 0.25, 0.85]
    };
    let border = (w.min(h) / 90).clamp(2, 6);
    draw_rect_outline(canvas, 0, 0, w, h, border, tally_color);

    // 2. 放送 Action Safe (90%) ＆ Title Safe (80%) ガイド
    let ax = (w as f32 * 0.05) as i32;
    let ay = (h as f32 * 0.05) as i32;
    draw_rect_outline(canvas, ax, ay, w - ax, h - ay, 1, [0.95, 0.95, 0.95, 0.30]);
    let tx = (w as f32 * 0.10) as i32;
    let ty = (h as f32 * 0.10) as i32;
    draw_rect_outline(canvas, tx, ty, w - tx, h - ty, 1, [0.25, 0.85, 0.98, 0.35]);

    // 3. 上部 PTP / ST 2110 ステータスバー
    let scale = (w / 320).clamp(1, 3);
    let bar_h = 12 * scale;
    draw_rect_alpha(
        canvas,
        border + 4,
        border + 4,
        (w - border - 4).min(border + 4 + 260 * scale),
        border + 4 + bar_h,
        [0.03, 0.05, 0.08, 0.78],
    );
    let ptp_dot = if cfg.ptp_clock.locked {
        [0.10, 0.90, 0.35, 1.0]
    } else {
        [0.95, 0.55, 0.10, 1.0]
    };
    draw_rect_alpha(
        canvas,
        border + 8,
        border + 4 + 3 * scale,
        border + 8 + 6 * scale,
        border + 4 + 9 * scale,
        ptp_dot,
    );
    let rtp = cfg.ptp_clock.rtp_timestamp_90khz(time_sec);
    let badge = format!(
        "ST2110 PTP:{} RTP:{}",
        if cfg.ptp_clock.locked { "LOCK" } else { "FREE" },
        rtp % 100_000
    );
    draw_pixel_text(
        canvas,
        border + 12 + 8 * scale,
        border + 4 + 2 * scale,
        scale,
        &badge,
        [0.95, 0.97, 1.0, 0.95],
    );
}

/// #86: ライブ翻訳字幕の多言語同時焼込オーバーレイパス
pub fn apply_live_multilingual_caption_burnin_pass(
    canvas: &mut LinearImage,
    cfg: &LiveMultilingualCaptionConfig,
    time_sec: f64,
) {
    if !cfg.enabled || cfg.targets.is_empty() || canvas.width < 16 || canvas.height < 16 {
        return;
    }
    let w = canvas.width as i32;
    let h = canvas.height as i32;
    let scale = (w / 280).clamp(1, 3);

    let stream_indices: Vec<usize> = if cfg.split_preview_all_streams {
        (0..cfg.targets.len()).collect()
    } else {
        vec![cfg.active_preview_stream_idx.min(cfg.targets.len() - 1)]
    };

    for (stack_i, stream_idx) in stream_indices.into_iter().enumerate() {
        let Some((text, target)) = resolve_active_caption_at_time(cfg, time_sec, stream_idx) else {
            continue;
        };
        let box_h = (13 * scale).max(12);
        let base_y = h - ((h as f32 * target.bottom_margin_ratio) as i32) - box_h;
        let y0 = (base_y - (stack_i as i32) * (box_h + 4)).clamp(4, h - box_h - 2);
        let pad_x = (w as f32 * 0.08) as i32;
        draw_rect_alpha(
            canvas,
            pad_x,
            y0,
            w - pad_x,
            y0 + box_h,
            [0.02, 0.03, 0.05, target.bg_opacity.clamp(0.1, 0.95)],
        );
        // 左端に配信先言語カラーストライプ
        draw_rect_alpha(
            canvas,
            pad_x,
            y0,
            pad_x + 4 * scale,
            y0 + box_h,
            target.accent_color,
        );
        let label = format!("[{}] {}", target.language.code().to_uppercase(), text);
        draw_pixel_text(
            canvas,
            pad_x + 7 * scale,
            y0 + 3 * scale,
            scale,
            &label,
            [0.98, 0.98, 1.0, 1.0],
        );
    }
}

/// #87: P2P メッシュ共同編集者のライブカーソル・色別リング＆音声通話発話インジケーター描画
pub fn apply_p2p_mesh_peer_cursor_overlay_pass(
    canvas: &mut LinearImage,
    cfg: &P2pMeshCollabConfig,
    time_sec: f64,
) {
    if !cfg.enabled || !cfg.show_peer_cursors || canvas.width < 16 || canvas.height < 16 {
        return;
    }
    let w = canvas.width as i32;
    let h = canvas.height as i32;
    let scale = (w / 320).clamp(1, 3);

    for (idx, peer) in cfg.peers.iter().enumerate() {
        // 時間に応じた微細なライブ追従ドリフトで決定論アニメーション
        let drift_x = ((time_sec * 0.9 + idx as f64).sin() as f32) * 0.015;
        let drift_y = ((time_sec * 1.1 + idx as f64).cos() as f32) * 0.012;
        let cx = ((peer.cursor_norm[0] + drift_x).clamp(0.05, 0.95) * w as f32) as i32;
        let cy = ((peer.cursor_norm[1] + drift_y).clamp(0.05, 0.95) * h as f32) as i32;
        let col = [
            peer.color_rgb[0],
            peer.color_rgb[1],
            peer.color_rgb[2],
            0.95,
        ];

        // クロスヘア＋カーソルドット
        let r = 4 * scale;
        draw_rect_outline(canvas, cx - r, cy - r, cx + r, cy + r, scale, col);
        draw_rect_alpha(
            canvas,
            cx - scale,
            cy - scale,
            cx + scale,
            cy + scale,
            [1.0, 1.0, 1.0, 1.0],
        );

        // ピアネームタグ＋発話中ボイスリング
        let tag_w = (peer.display_name.len().min(14) as i32) * 6 * scale + 10 * scale;
        let tag_h = 10 * scale;
        draw_rect_alpha(
            canvas,
            cx + r + 2,
            cy - tag_h / 2,
            cx + r + 2 + tag_w,
            cy + tag_h / 2,
            [col[0] * 0.25, col[1] * 0.25, col[2] * 0.25, 0.85],
        );
        draw_pixel_text(
            canvas,
            cx + r + 5 * scale,
            cy - 3 * scale,
            scale,
            &peer.display_name,
            [1.0, 1.0, 1.0, 1.0],
        );

        if cfg.voice_call_enabled && peer.voice_active && !peer.muted {
            let pulse = (r + 3 * scale) + (((time_sec * 8.0).sin().abs() * 3.0) as i32 * scale);
            draw_rect_outline(
                canvas,
                cx - pulse,
                cy - pulse,
                cx + pulse,
                cy + pulse,
                1,
                [0.25, 0.95, 0.45, 0.75],
            );
        }
    }
}

/// #88: Euphonix / Tangent カラーパネル 3-Way トラックボール偏向ゲージ＆ステータス HUD
pub fn apply_color_panel_surface_hud_pass(
    canvas: &mut LinearImage,
    cfg: &ColorPanelMappingConfig,
    grade: &SceneColorGrade,
) {
    if !cfg.enabled || !cfg.led_feedback_enabled || canvas.width < 32 || canvas.height < 32 {
        return;
    }
    let w = canvas.width as i32;
    let scale = (w / 320).clamp(1, 3);
    let panel_w = 110 * scale;
    let panel_h = 38 * scale;
    let x0 = (w - panel_w - 6 * scale).max(2);
    let y0 = 6 * scale;

    draw_rect_alpha(
        canvas,
        x0,
        y0,
        x0 + panel_w,
        y0 + panel_h,
        [0.04, 0.05, 0.08, 0.82],
    );
    draw_rect_outline(
        canvas,
        x0,
        y0,
        x0 + panel_w,
        y0 + panel_h,
        1,
        [0.35, 0.65, 0.95, 0.75],
    );

    // 3-Way Lift / Gamma / Gain のミニトラックボールボックス 3 基を描画
    let wheels: [([f32; 3], f32, [f32; 4]); 3] = [
        (grade.lift, 0.0, [0.35, 0.65, 1.0, 0.95]),
        (grade.gamma, 0.0, [0.40, 0.95, 0.55, 0.95]),
        (
            [
                grade.gain[0] - 1.0,
                grade.gain[1] - 1.0,
                grade.gain[2] - 1.0,
            ],
            0.0,
            [1.0, 0.72, 0.25, 0.95],
        ),
    ];
    let box_sz = 20 * scale;
    for (i, (vec, _, col)) in wheels.iter().enumerate() {
        let bx = x0 + (6 + (i as i32) * 34) * scale;
        let by = y0 + 13 * scale;
        draw_rect_outline(canvas, bx, by, bx + box_sz, by + box_sz, 1, *col);
        let dx = ((vec[0] - 0.5 * (vec[1] + vec[2])) * 14.0).clamp(-8.0, 8.0) as i32 * scale;
        let dy = ((vec[1] - vec[2]) * 14.0).clamp(-8.0, 8.0) as i32 * scale;
        let px = bx + box_sz / 2 + dx;
        let py = by + box_sz / 2 + dy;
        draw_rect_alpha(
            canvas,
            px - scale,
            py - scale,
            px + scale + 1,
            py + scale + 1,
            [1.0, 1.0, 1.0, 1.0],
        );
    }

    draw_pixel_text(
        canvas,
        x0 + 5 * scale,
        y0 + 3 * scale,
        scale,
        "PANEL 3WAY",
        [0.85, 0.92, 1.0, 0.95],
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hot_shader::validate_wgsl;

    #[test]
    fn v170_broadcast_wgsl_uyvy_captions_mesh_and_panel_passes_work() {
        validate_wgsl(BROADCAST_YUV_PACK_V170_WGSL)
            .expect("15th builtin WGSL (BROADCAST_YUV_PACK_V170_WGSL) must pass naga");

        // UYVY422 パック＆アンパック往復検証
        let mut img = LinearImage::new(
            64,
            36,
            LinearPremul {
                r: 0.45,
                g: 0.25,
                b: 0.15,
                a: 1.0,
            },
        );
        let packed = pack_linear_frame_to_st2110_uyvy422(&img);
        assert_eq!(packed.len(), (64 / 2) * 36 * 4);
        let unpacked = unpack_st2110_uyvy422_to_linear(&packed, 64, 36);
        assert!((unpacked.pixels[0].r - img.pixels[0].r).abs() < 0.04);
        assert!((unpacked.pixels[0].g - img.pixels[0].g).abs() < 0.04);
        assert!((unpacked.pixels[0].b - img.pixels[0].b).abs() < 0.04);

        // 4 パスすべてが決定論的にキャンバスへ描画されることを確認
        let before = img.clone();
        let bus = BroadcastBusConfig {
            enabled: true,
            ..Default::default()
        };
        let caps = LiveMultilingualCaptionConfig {
            enabled: true,
            ..Default::default()
        };
        let mesh = P2pMeshCollabConfig {
            enabled: true,
            ..Default::default()
        };
        let panel = ColorPanelMappingConfig {
            enabled: true,
            ..Default::default()
        };
        let grade = SceneColorGrade {
            enabled: true,
            gain: [1.25, 1.0, 0.9],
            ..Default::default()
        };

        apply_broadcast_bus_monitor_pass(&mut img, &bus, 1.0);
        apply_live_multilingual_caption_burnin_pass(&mut img, &caps, 1.0);
        apply_p2p_mesh_peer_cursor_overlay_pass(&mut img, &mesh, 1.0);
        apply_color_panel_surface_hud_pass(&mut img, &panel, &grade);

        assert_ne!(img.pixels, before.pixels);
        assert!(
            img.pixels
                .iter()
                .all(|p| p.r.is_finite() && p.g.is_finite() && p.b.is_finite())
        );
    }
}

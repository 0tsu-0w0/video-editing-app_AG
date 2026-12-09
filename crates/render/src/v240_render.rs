//! v24.0 レンダリングパス群 ＆ 第 22 本目組み込み WGSL Compute シェーダー（#113〜#116）
//!
//! - **#113**: `apply_alembic_fbx_wireframe_pass` — Alembic / FBX ASCII カメラ軌道＆3D メッシュワイヤーフレーム HUD
//! - **#114**: `MULTIVIEW_WALL_V240_WGSL`（第 22 本目の組み込み WGSL Compute シェーダー）＆ `apply_multiview_wall_pass`（4/9/16 分割マルチビュー＋赤/緑タリー＋音声 VU＋UMD バー）
//! - **#115**: `apply_typography_physics_pass` — 文字単位重力・ばね・流体溶解・3D 螺旋モーフィング描画パス
//! - **#116**: `apply_broadcast_subtitle_hud_pass` — EBU-TT-D / IMSC 1.1 ルビ・縦書き放送字幕セーフエリア HUD
//!
//! Pure Rust・ゼロ `unsafe`・追加外部依存ゼロ・完全オフライン決定論実装。

use ve_core::{
    AlembicFbxConfig, BroadcastSubtitleConfig, MultiviewTileTally, MultiviewWallConfig,
    TypographyPhysicsConfig, simulate_typography_physics_glyphs,
};

use crate::{LinearImage, LinearPremul};

/// v24.0 #114: 第 22 本目の組み込み WGSL Compute シェーダー —
/// リアルタイムマルチビュー監視ウォール（2x2 / 3x3 / 4x4 グリッド＋赤 PGM / 緑 PVW タリー＋UMD 帯）
pub const MULTIVIEW_WALL_V240_WGSL: &str = r#"
struct MultiviewParams {
    width: u32,
    height: u32,
    grid_dim: u32,
    pgm_idx: u32,
    pvw_idx: u32,
    show_tally: u32,
    show_umd: u32,
    _pad0: u32,
};

@group(0) @binding(0) var<storage, read> src_pixels: array<vec4<f32>>;
@group(0) @binding(1) var<storage, read_write> dst_pixels: array<vec4<f32>>;
@group(0) @binding(2) var<uniform> params: MultiviewParams;

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= params.width || gid.y >= params.height) {
        return;
    }
    let idx = gid.y * params.width + gid.x;
    let dim = max(params.grid_dim, 1u);
    let tile_w = max(params.width / dim, 1u);
    let tile_h = max(params.height / dim, 1u);

    let tx = min(gid.x / tile_w, dim - 1u);
    let ty = min(gid.y / tile_h, dim - 1u);
    let tile_idx = ty * dim + tx;

    let lx = gid.x - tx * tile_w;
    let ly = gid.y - ty * tile_h;

    let sx = min(lx * dim, params.width - 1u);
    let sy = min(ly * dim, params.height - 1u);
    var col = src_pixels[sy * params.width + sx];

    // タイルごとのわずかな識別ティント（PGM 以外は監視モニター感）
    if (tile_idx != params.pgm_idx) {
        col = vec4<f32>(col.rgb * 0.92, col.a);
    }

    // UMD 下部バー
    if (params.show_umd != 0u && ly + 6u >= tile_h) {
        col = vec4<f32>(mix(col.rgb, vec3<f32>(0.05, 0.07, 0.11), 0.78), 1.0);
    }

    // タリー枠（赤=PGM / 緑=PVW / 灰=OFF）
    let border = 2u;
    let on_edge = (lx < border) || (ly < border) || (lx + border >= tile_w) || (ly + border >= tile_h);
    if (params.show_tally != 0u && on_edge) {
        if (tile_idx == params.pgm_idx) {
            col = vec4<f32>(0.96, 0.14, 0.14, 1.0);
        } else if (tile_idx == params.pvw_idx) {
            col = vec4<f32>(0.12, 0.90, 0.34, 1.0);
        } else {
            col = vec4<f32>(0.22, 0.26, 0.32, 1.0);
        }
    }

    dst_pixels[idx] = col;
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

/// #113: Alembic / FBX ASCII カメラ軌道＆3D メッシュワイヤーフレーム投影 HUD パス
pub fn apply_alembic_fbx_wireframe_pass(
    img: &mut LinearImage,
    cfg: &AlembicFbxConfig,
    time_sec: f64,
) {
    if !cfg.enabled || !cfg.show_interchange_hud || img.width < 16 || img.height < 16 {
        return;
    }
    let w = img.width as usize;
    let h = img.height as usize;

    // 3D メッシュノード簡易投影バウンディングボックス
    for (idx, mesh) in cfg.mesh_nodes.iter().enumerate() {
        let cx = ((0.5 + mesh.translation[0] * 0.08 + (idx as f32) * 0.06).clamp(0.12, 0.88)
            * (w as f32)) as usize;
        let cy = ((0.55 - mesh.translation[1] * 0.08).clamp(0.18, 0.84) * (h as f32)) as usize;
        let bw = ((mesh.scale[0] * 6.0).clamp(10.0, (w as f32) * 0.25)) as usize;
        let bh = ((mesh.scale[1] * 6.0).clamp(8.0, (h as f32) * 0.25)) as usize;
        let x0 = cx.saturating_sub(bw / 2);
        let y0 = cy.saturating_sub(bh / 2);
        let x1 = (cx + bw / 2).min(w);
        let y1 = (cy + bh / 2).min(h);
        let col = [0.24, 0.86, 0.96, 0.72];
        fill_rect(img, [x0, y0, x1, (y0 + 1).min(y1)], col);
        fill_rect(img, [x0, y1.saturating_sub(1), x1, y1], col);
        fill_rect(img, [x0, y0, (x0 + 1).min(x1), y1], col);
        fill_rect(img, [x1.saturating_sub(1), y0, x1, y1], col);
    }

    // カメラキー軌道ノードプロット
    let phase = ((time_sec * 0.5).sin() * 0.03) as f32;
    for k in &cfg.camera_keys {
        let kx = ((0.5 + k.position[0] * 0.1 + phase).clamp(0.06, 0.94) * (w as f32)) as usize;
        let ky = ((0.65 - k.position[1] * 0.1).clamp(0.08, 0.92) * (h as f32)) as usize;
        fill_rect(
            img,
            [kx.saturating_sub(2), ky.saturating_sub(2), kx + 3, ky + 3],
            [0.98, 0.76, 0.18, 0.90],
        );
    }
}

/// #114: リアルタイムマルチビュー監視ウォール（4/9/16 分割＋赤 PGM/緑 PVW タリー＋VU＋UMD）パス
pub fn apply_multiview_wall_pass(img: &mut LinearImage, cfg: &MultiviewWallConfig) {
    if !cfg.enabled || img.width < 16 || img.height < 16 {
        return;
    }
    let w = img.width as usize;
    let h = img.height as usize;
    let dim = cfg.layout.grid_dim() as usize;
    let count = dim * dim;
    let tile_w = (w / dim).max(1);
    let tile_h = (h / dim).max(1);
    let src = img.pixels.clone();

    let pgm = cfg.program_tile_idx % count;
    let pvw = cfg.preview_tile_idx % count;

    for y in 0..h {
        let ty = (y / tile_h).min(dim - 1);
        let ly = y - ty * tile_h;
        let sy = (ly * dim).min(h - 1);
        let row = y * w;
        for x in 0..w {
            let tx = (x / tile_w).min(dim - 1);
            let lx = x - tx * tile_w;
            let sx = (lx * dim).min(w - 1);
            let tile_idx = ty * dim + tx;

            let mut px = src[sy * w + sx];
            if tile_idx != pgm {
                px.r *= 0.92;
                px.g *= 0.92;
                px.b *= 0.92;
            }
            img.pixels[row + x] = px;
        }
    }

    // タイルごとのタリー枠・UMD 帯・VU メーター描画
    for tile_idx in 0..count {
        let tx = tile_idx % dim;
        let ty = tile_idx / dim;
        let x0 = tx * tile_w;
        let y0 = ty * tile_h;
        let x1 = ((tx + 1) * tile_w).min(w);
        let y1 = ((ty + 1) * tile_h).min(h);

        let tally = if tile_idx == pgm {
            MultiviewTileTally::ProgramRed
        } else if tile_idx == pvw {
            MultiviewTileTally::PreviewGreen
        } else {
            MultiviewTileTally::Off
        };

        if cfg.show_umd_labels && tile_h >= 12 {
            let umd_h = (tile_h / 7).clamp(4, 12);
            fill_rect(
                img,
                [
                    x0 + 2,
                    y1.saturating_sub(umd_h + 2),
                    x1.saturating_sub(2),
                    y1.saturating_sub(2),
                ],
                [0.05, 0.07, 0.11, 0.80],
            );
        }

        if cfg.show_vu_meters && tile_w >= 16 && tile_h >= 16 {
            let vu = cfg
                .tiles
                .get(tile_idx)
                .map(|t| t.vu_level_norm.clamp(0.05, 1.0))
                .unwrap_or(0.4);
            let bar_w = (tile_w / 24).clamp(2, 5);
            let max_h = tile_h.saturating_sub(10).max(4);
            let bh = ((max_h as f32) * vu).round() as usize;
            let bx0 = x1.saturating_sub(bar_w + 4);
            let by1 = y1.saturating_sub(5);
            let by0 = by1.saturating_sub(bh);
            let col = if vu > 0.82 {
                [0.95, 0.25, 0.18, 0.92]
            } else {
                [0.20, 0.90, 0.44, 0.92]
            };
            fill_rect(img, [bx0, by0, bx0 + bar_w, by1], col);
        }

        if cfg.show_tally_borders {
            let border = 2usize;
            let bcol = match tally {
                MultiviewTileTally::ProgramRed => [0.96, 0.14, 0.14, 0.95],
                MultiviewTileTally::PreviewGreen => [0.12, 0.90, 0.34, 0.95],
                MultiviewTileTally::Off => [0.22, 0.26, 0.32, 0.78],
            };
            fill_rect(img, [x0, y0, x1, (y0 + border).min(y1)], bcol);
            fill_rect(img, [x0, y1.saturating_sub(border), x1, y1], bcol);
            fill_rect(img, [x0, y0, (x0 + border).min(x1), y1], bcol);
            fill_rect(img, [x1.saturating_sub(border), y0, x1, y1], bcol);
        }
    }
}

/// #115: プロシージャル 2D/3D タイポグラフィ物理グリフ描画パス
pub fn apply_typography_physics_pass(
    img: &mut LinearImage,
    cfg: &TypographyPhysicsConfig,
    time_sec: f64,
) {
    if !cfg.enabled || img.width < 16 || img.height < 16 {
        return;
    }
    let w = img.width as usize;
    let h = img.height as usize;
    let rep = simulate_typography_physics_glyphs(cfg, time_sec);

    for g in &rep.glyphs {
        if g.glyph.trim().is_empty() {
            continue;
        }
        let cx = (g.x_norm.clamp(0.02, 0.98) * (w as f32)) as usize;
        let cy = (g.y_norm.clamp(0.02, 0.98) * (h as f32)) as usize;
        let half = ((6.0 * g.scale).clamp(2.0, 14.0)) as usize;
        let depth_tint = (0.55 + g.z_depth * 0.5).clamp(0.25, 1.0);
        let col = [
            (0.95 * depth_tint).clamp(0.1, 1.0),
            (0.84 * depth_tint).clamp(0.1, 1.0),
            (0.32 + 0.5 * (1.0 - depth_tint)).clamp(0.1, 1.0),
            g.opacity.clamp(0.1, 1.0) * 0.85,
        ];
        fill_rect(
            img,
            [
                cx.saturating_sub(half),
                cy.saturating_sub(half),
                cx + half,
                cy + half,
            ],
            col,
        );
    }
}

/// #116: 放送規格サブタイトル（EBU-TT-D / IMSC 1.1 ルビ・縦書きセーフエリア）HUD パス
pub fn apply_broadcast_subtitle_hud_pass(
    img: &mut LinearImage,
    cfg: &BroadcastSubtitleConfig,
    time_sec: f64,
) {
    if !cfg.enabled || !cfg.show_subtitle_hud || img.width < 32 || img.height < 24 {
        return;
    }
    let w = img.width as usize;
    let h = img.height as usize;
    let active_cue = cfg
        .cues
        .iter()
        .find(|c| time_sec >= c.begin_sec && time_sec <= c.end_sec)
        .or_else(|| cfg.cues.first());

    let Some(cue) = active_cue else {
        return;
    };

    if cue.vertical_rl || cfg.default_vertical_rl {
        // 右端セーフマージン内に縦書き字幕帯＋ルビ列を表示
        let strip_w = (w / 14).clamp(10, 26);
        let x0 = w.saturating_sub(strip_w + 10);
        let y0 = h / 8;
        let y1 = h.saturating_sub(h / 8);
        fill_rect(img, [x0, y0, x0 + strip_w, y1], [0.04, 0.04, 0.06, 0.82]);
        if cue.ruby_annotation.is_some() {
            fill_rect(
                img,
                [
                    x0 + strip_w + 1,
                    y0 + 4,
                    (x0 + strip_w + 4).min(w),
                    y1.saturating_sub(4),
                ],
                [0.98, 0.86, 0.30, 0.85],
            );
        }
    } else {
        // 下部タイトルセーフ（90%）に横書き字幕帯＋上部ルビ帯を表示
        let box_h = (h / 10).clamp(10, 24);
        let x0 = w / 6;
        let x1 = w.saturating_sub(w / 6);
        let y1 = h.saturating_sub((h / 14).max(6));
        let y0 = y1.saturating_sub(box_h);
        fill_rect(img, [x0, y0, x1, y1], [0.04, 0.04, 0.06, 0.82]);
        if cue.ruby_annotation.is_some() {
            fill_rect(
                img,
                [x0 + 6, y0.saturating_sub(4), x1.saturating_sub(6), y0],
                [0.98, 0.86, 0.30, 0.85],
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hot_shader::validate_wgsl;

    #[test]
    fn v240_22nd_wgsl_shader_and_all_four_render_passes_are_deterministic() {
        validate_wgsl(MULTIVIEW_WALL_V240_WGSL)
            .expect("22nd WGSL shader MULTIVIEW_WALL_V240_WGSL must validate");

        let mut img_a = LinearImage::new(
            160,
            96,
            LinearPremul {
                r: 0.22,
                g: 0.34,
                b: 0.48,
                a: 1.0,
            },
        );
        fill_rect(&mut img_a, [30, 20, 130, 76], [0.85, 0.55, 0.25, 1.0]);
        let mut img_b = img_a.clone();
        let before = img_a.pixels.clone();

        let abc_cfg = AlembicFbxConfig {
            enabled: true,
            ..Default::default()
        };
        let mv_cfg = MultiviewWallConfig {
            enabled: true,
            ..Default::default()
        };
        let typo_cfg = TypographyPhysicsConfig {
            enabled: true,
            ..Default::default()
        };
        let sub_cfg = BroadcastSubtitleConfig {
            enabled: true,
            ..Default::default()
        };

        for img in [&mut img_a, &mut img_b] {
            apply_alembic_fbx_wireframe_pass(img, &abc_cfg, 1.0);
            apply_typography_physics_pass(img, &typo_cfg, 1.0);
            apply_broadcast_subtitle_hud_pass(img, &sub_cfg, 1.0);
            apply_multiview_wall_pass(img, &mv_cfg);
        }

        assert_eq!(
            img_a.pixels, img_b.pixels,
            "v24.0 render passes must be bit-for-bit deterministic"
        );
        assert_ne!(
            img_a.pixels, before,
            "v24.0 render passes must visibly modify frame"
        );
        assert!(
            img_a
                .pixels
                .iter()
                .all(|p| p.r.is_finite() && p.g.is_finite() && p.b.is_finite() && p.a.is_finite())
        );
    }
}

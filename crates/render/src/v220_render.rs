//! v22.0 レンダリングパス群 ＆ 第 20 本目（最終統合）組み込み WGSL Compute シェーダー（#105〜#108）
//!
//! - **#105**: `apply_openusd_stage_wireframe_pass` — OpenUSD (`.usda`) カメラ・メッシュ・DomeLight＆TimeSamples 3D ワイヤーフレーム投影 HUD
//! - **#106**: `apply_series_bible_hud_pass` — マルチエピソード番組バイブル一貫性スコア＆キャラカラーパレット HUD
//! - **#107**: `apply_vepatch_merge_hud_pass` — `.vepatch` 差分パッチ＆3-Way ブランチマージ状態 HUD
//! - **#108**: `STUDIO_OS_DIAGNOSTIC_V220_WGSL`（第 20 本目の組み込み WGSL Compute シェーダー）＆ `apply_studio_os_health_console_hud_pass`（20 WGSL / 152 MCP / 108/108 統合ヘルス証明書 HUD）
//!
//! Pure Rust・ゼロ `unsafe`・追加外部依存ゼロ・完全オフライン決定論実装。

use ve_core::{
    OpenUsdStageConfig, RgbaColor, SeriesBibleConfig, StudioOsDiagnosticConfig, UsdPrimKind,
    VepatchCollabConfig, evaluate_studio_os_health,
};

use crate::LinearImage;

/// v22.0 #108: 第 20 本目の組み込み WGSL Compute シェーダー —
/// Studio OS 統合診断コンソール（20 本 WGSL・152 MCP・108/108 完全統合ヘルス検証＆カラーバー／品質ゲートオーバーレイ）
pub const STUDIO_OS_DIAGNOSTIC_V220_WGSL: &str = r#"
struct StudioOsDiagParams {
    width: u32,
    height: u32,
    wgsl_count: u32,
    mcp_tool_count: u32,
    roadmap_completed: u32,
    health_score_norm: f32,
    overlay_opacity: f32,
    all_green: u32,
};

@group(0) @binding(0) var<uniform> params: StudioOsDiagParams;
@group(0) @binding(1) var<storage, read> src_rgba: array<vec4<f32>>;
@group(0) @binding(2) var<storage, read_write> dst_rgba: array<vec4<f32>>;

fn smpte_ref_bar(u: f32) -> vec3<f32> {
    if (u < 0.142857) {
        return vec3<f32>(0.75, 0.75, 0.75);
    } else if (u < 0.285714) {
        return vec3<f32>(0.75, 0.75, 0.0);
    } else if (u < 0.428571) {
        return vec3<f32>(0.0, 0.75, 0.75);
    } else if (u < 0.571428) {
        return vec3<f32>(0.0, 0.75, 0.0);
    } else if (u < 0.714285) {
        return vec3<f32>(0.75, 0.0, 0.75);
    } else if (u < 0.857142) {
        return vec3<f32>(0.75, 0.0, 0.0);
    }
    return vec3<f32>(0.0, 0.0, 0.75);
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

    var out_rgb = src.rgb;
    let op = clamp(params.overlay_opacity, 0.0, 1.0);

    // 下端ステータス帯に 20 WGSL 検証インジケータ＆SMPTE 参照カラーバーを描画
    if (uv.y >= 0.90 && uv.x >= 0.04 && uv.x <= 0.96) {
        let local_u = (uv.x - 0.04) / 0.92;
        if (uv.y <= 0.94) {
            let status_col = select(vec3<f32>(0.95, 0.25, 0.20), vec3<f32>(0.18, 0.94, 0.52), params.all_green != 0u);
            let fill = select(vec3<f32>(0.08, 0.10, 0.14), status_col, local_u <= clamp(params.health_score_norm, 0.0, 1.0));
            out_rgb = mix(out_rgb, fill, op * 0.85);
        } else {
            let bar = smpte_ref_bar(local_u);
            out_rgb = mix(out_rgb, bar, op * 0.75);
        }
    }

    dst_rgba[idx] = vec4<f32>(clamp(out_rgb, vec3<f32>(0.0), vec3<f32>(4.0)), max(src.a, 1.0));
}
"#;

#[inline]
fn blend_px(img: &mut LinearImage, x: u32, y: u32, color: [f32; 3], alpha: f32) {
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
            blend_px(img, x, y, color, alpha);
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
            blend_px(img, x as u32, y as u32, color, alpha);
        }
    }
}

/// #105: OpenUSD (`.usda`) ステージのプリミティブと TimeSamples を 3D ワイヤーフレーム投影する。
pub fn apply_openusd_stage_wireframe_pass(
    img: &mut LinearImage,
    cfg: &OpenUsdStageConfig,
    time_sec: f64,
) {
    if !cfg.enabled || !cfg.show_usd_wireframe_hud || img.width < 32 || img.height < 24 {
        return;
    }
    let w = img.width as f32;
    let h = img.height as f32;
    let tc = time_sec.max(0.0) * (cfg.time_codes_per_second.max(1.0) as f64);

    // グラウンド座標軸（X 赤 / Z 青）
    let cx = (w * 0.5) as i32;
    let cy = (h * 0.55) as i32;
    draw_line(img, cx - 32, cy, cx + 32, cy, [0.95, 0.25, 0.25], 0.70);
    draw_line(img, cx, cy - 20, cx, cy + 20, [0.25, 0.92, 0.35], 0.70);

    for prim in &cfg.prims {
        // TimeSamples 線形補間
        let mut tr = prim.translate;
        if prim.time_samples.len() >= 2 {
            let first = &prim.time_samples[0];
            let last = &prim.time_samples[prim.time_samples.len() - 1];
            let span = (last.time_code - first.time_code).max(1e-4);
            let u = ((tc - first.time_code) / span).clamp(0.0, 1.0) as f32;
            for k in 0..3 {
                tr[k] = first.translate[k] * (1.0 - u) + last.translate[k] * u;
            }
        }

        let depth = (tr[2] + 8.0).max(1.5);
        let px = (w * 0.5 + (tr[0] / depth) * w * 0.45).round() as i32;
        let py = (h * 0.55 - (tr[1] / depth) * h * 0.45).round() as i32;
        let r = ((18.0 / depth) * prim.scale[0].clamp(0.3, 4.0)).clamp(4.0, 28.0) as i32;
        let col = prim.display_color;

        match prim.kind {
            UsdPrimKind::Camera => {
                // カメラ錐台ワイヤーフレーム
                draw_line(img, px - r, py - r / 2, px + r, py - r / 2, col, 0.90);
                draw_line(img, px + r, py - r / 2, px + r, py + r / 2, col, 0.90);
                draw_line(img, px + r, py + r / 2, px - r, py + r / 2, col, 0.90);
                draw_line(img, px - r, py + r / 2, px - r, py - r / 2, col, 0.90);
                draw_line(img, px, py - r, px - r, py - r / 2, col, 0.75);
                draw_line(img, px, py - r, px + r, py - r / 2, col, 0.75);
            }
            UsdPrimKind::Mesh => {
                // 3D キューブワイヤーフレーム
                let o = r / 2;
                draw_line(img, px - r, py - r, px + r, py - r, col, 0.90);
                draw_line(img, px + r, py - r, px + r, py + r, col, 0.90);
                draw_line(img, px + r, py + r, px - r, py + r, col, 0.90);
                draw_line(img, px - r, py + r, px - r, py - r, col, 0.90);
                draw_line(
                    img,
                    px - r + o,
                    py - r - o,
                    px + r + o,
                    py - r - o,
                    col,
                    0.70,
                );
                draw_line(
                    img,
                    px + r + o,
                    py - r - o,
                    px + r + o,
                    py + r - o,
                    col,
                    0.70,
                );
                draw_line(img, px - r, py - r, px - r + o, py - r - o, col, 0.70);
                draw_line(img, px + r, py - r, px + r + o, py - r - o, col, 0.70);
            }
            UsdPrimKind::DomeLight => {
                // ドームライトリング
                for seg in 0..12 {
                    let a0 = (seg as f32) * std::f32::consts::TAU / 12.0;
                    let a1 = ((seg + 1) as f32) * std::f32::consts::TAU / 12.0;
                    draw_line(
                        img,
                        px + (a0.cos() * r as f32).round() as i32,
                        py + (a0.sin() * (r as f32 * 0.5)).round() as i32,
                        px + (a1.cos() * r as f32).round() as i32,
                        py + (a1.sin() * (r as f32 * 0.5)).round() as i32,
                        col,
                        0.85,
                    );
                }
            }
            UsdPrimKind::Xform => {
                draw_line(img, px - r, py, px + r, py, col, 0.85);
                draw_line(img, px, py - r, px, py + r, col, 0.85);
            }
        }
    }
}

/// #106: マルチエピソード番組バイブルのキャラクターカラーパレット＆エピソードバッジ HUD を重畳する。
pub fn apply_series_bible_hud_pass(img: &mut LinearImage, cfg: &SeriesBibleConfig) {
    if !cfg.enabled || !cfg.show_bible_hud || img.width < 48 || img.height < 32 {
        return;
    }
    let sw_count = cfg.characters.len().clamp(1, 6) as u32;
    let panel_w = 24 + sw_count * 14;
    let ox = 6u32;
    let oy = 22u32;
    fill_rect(img, ox, oy, panel_w, 14, [0.05, 0.06, 0.10], 0.80);
    // エピソードマーカー（ゴールド）
    fill_rect(img, ox + 4, oy + 4, 12, 6, [0.96, 0.78, 0.20], 0.95);
    for (idx, ch) in cfg.characters.iter().take(6).enumerate() {
        let c = RgbaColor::from_hex(&ch.signature_hex).unwrap_or(RgbaColor {
            r: 0.3,
            g: 0.8,
            b: 0.95,
            a: 1.0,
        });
        fill_rect(
            img,
            ox + 20 + (idx as u32) * 14,
            oy + 3,
            10,
            8,
            [c.r, c.g, c.b],
            0.95,
        );
    }
}

/// #107: `.vepatch` 差分パッチ＆ブランチマージ競合インジケータ HUD を重畳する。
pub fn apply_vepatch_merge_hud_pass(img: &mut LinearImage, cfg: &VepatchCollabConfig) {
    if !cfg.enabled || !cfg.show_diff_hud || img.width < 48 || img.height < 32 {
        return;
    }
    let ox = 6u32;
    let oy = 40u32;
    fill_rect(img, ox, oy, 72, 12, [0.04, 0.07, 0.12], 0.78);
    // Base vs Branch 2 トラックインジケータ
    fill_rect(img, ox + 4, oy + 3, 28, 3, [0.24, 0.88, 0.56], 0.92);
    fill_rect(img, ox + 4, oy + 7, 42, 3, [0.68, 0.45, 0.98], 0.92);
    if cfg.verify_sha256_strict {
        fill_rect(img, ox + 56, oy + 3, 12, 6, [0.22, 0.94, 0.88], 0.95);
    }
}

/// #108: Studio OS 統合診断コンソール（全 20 WGSL・152 MCP・108/108 グリーン証明書＆SMPTE 参照バー）HUD を重畳する。
pub fn apply_studio_os_health_console_hud_pass(
    img: &mut LinearImage,
    cfg: &StudioOsDiagnosticConfig,
) {
    if !cfg.enabled || !cfg.show_health_console_hud || img.width < 64 || img.height < 48 {
        return;
    }
    let checks = crate::validate_all_builtin_wgsl_shaders();
    let wgsl_all_valid = checks.iter().all(|c| c.valid);
    let rep = evaluate_studio_os_health(
        cfg,
        checks.len(),
        wgsl_all_valid,
        cfg.expected_mcp_tools,
        cfg.expected_mcp_domains,
        14,
    );

    let bar_x = (img.width as f32 * 0.04).round() as u32;
    let bar_w = (img.width as f32 * 0.92).round() as u32;
    let bar_y = (img.height as f32 * 0.90).round() as u32;
    let bar_h = (img.height.saturating_sub(bar_y)).max(4);
    let top_h = (bar_h / 2).max(2);

    let status_col = if rep.all_checks_green {
        [0.18, 0.94, 0.52]
    } else {
        [0.96, 0.26, 0.20]
    };
    let fill_w =
        ((bar_w as f32) * (rep.overall_health_score / 100.0).clamp(0.0, 1.0)).round() as u32;
    fill_rect(img, bar_x, bar_y, bar_w, top_h, [0.06, 0.08, 0.12], 0.82);
    fill_rect(img, bar_x, bar_y, fill_w, top_h, status_col, 0.90);

    // 7 本の SMPTE 参照カラーバー
    let smpte_cols: [[f32; 3]; 7] = [
        [0.75, 0.75, 0.75],
        [0.75, 0.75, 0.0],
        [0.0, 0.75, 0.75],
        [0.0, 0.75, 0.0],
        [0.75, 0.0, 0.75],
        [0.75, 0.0, 0.0],
        [0.0, 0.0, 0.75],
    ];
    let bot_y = bar_y + top_h;
    let bot_h = bar_h.saturating_sub(top_h).max(2);
    for (i, &c) in smpte_cols.iter().enumerate() {
        let sx = bar_x + ((i as u32) * bar_w) / 7;
        let ex = bar_x + (((i as u32) + 1) * bar_w) / 7;
        fill_rect(img, sx, bot_y, ex.saturating_sub(sx).max(1), bot_h, c, 0.78);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::LinearPremul;
    use crate::hot_shader::validate_wgsl;

    #[test]
    fn v220_20th_wgsl_shader_and_all_four_render_passes_are_deterministic() {
        validate_wgsl(STUDIO_OS_DIAGNOSTIC_V220_WGSL)
            .expect("20th WGSL shader STUDIO_OS_DIAGNOSTIC_V220_WGSL must validate");

        let mut img_a = LinearImage::new(
            160,
            96,
            LinearPremul {
                r: 0.12,
                g: 0.14,
                b: 0.18,
                a: 1.0,
            },
        );
        let mut img_b = img_a.clone();
        let before = img_a.pixels.clone();

        let usd_cfg = OpenUsdStageConfig {
            enabled: true,
            ..Default::default()
        };
        let bible_cfg = SeriesBibleConfig {
            enabled: true,
            ..Default::default()
        };
        let patch_cfg = VepatchCollabConfig {
            enabled: true,
            ..Default::default()
        };
        let diag_cfg = StudioOsDiagnosticConfig {
            enabled: true,
            ..Default::default()
        };

        for img in [&mut img_a, &mut img_b] {
            apply_openusd_stage_wireframe_pass(img, &usd_cfg, 1.0);
            apply_series_bible_hud_pass(img, &bible_cfg);
            apply_vepatch_merge_hud_pass(img, &patch_cfg);
            apply_studio_os_health_console_hud_pass(img, &diag_cfg);
        }

        assert_eq!(
            img_a.pixels, img_b.pixels,
            "v22.0 passes must be deterministic"
        );
        assert_ne!(
            img_a.pixels, before,
            "v22.0 passes must visibly modify frame"
        );
        assert!(
            img_a
                .pixels
                .iter()
                .all(|p| p.r.is_finite() && p.g.is_finite() && p.b.is_finite() && p.a.is_finite())
        );
    }
}

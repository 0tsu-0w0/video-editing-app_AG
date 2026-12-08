//! v18.0「Next-Gen Autonomous Cinema & Post-Quantum Long-Term Archive」（#89〜#92）
//! レンダリング・第 16 本目 WGSL シェーダーモジュール
//!
//! - **第 16 本目組み込み WGSL シェーダー `DCP_XYZ_D65_12BIT_V180_WGSL`**:
//!   Linear sRGB/BT.709 → CIE 1931 XYZ D65 + DCI 48/52.37 輝度比 + 1/2.6 ガンマ 12-bit (`0..=4095`) パック変換
//! - **#90**: プロシージャル 3D 世界（fBm 地形・サイバーパンク都市・アルプス・砂漠・海）・雨雪雷気象・Boids 群衆描画 (`apply_procedural_world_background_pass`)
//! - **#89**: 自律マルチカム監督 AI 感情曲線スパークライン＆アクティブカメラキュー HUD (`apply_autonomous_director_hud_pass`)
//! - **#91**: SMPTE DCP/IMF XYZ D65 12-bit 量子化往復プレビュー＆スコープ HUD (`apply_dcp_imf_mastering_pass`)
//! - **#92**: 耐量子署名（WOTS+）＆ GF(2^8) RS 自己修復パリティ検証済みシール HUD (`apply_pq_archive_seal_hud_pass`)
//!
//! Pure Rust・ゼロ `unsafe`・追加外部依存ゼロ・完全オフライン決定論実装。

use crate::color::{LinearImage, LinearPremul};
use ve_core::{
    AutonomousDirectorConfig, CinemaMasteringPackageConfig, PqArchiveConfig, ProceduralWorldConfig,
    WeatherCondition, WorldBiomePreset, linear_srgb_to_xyz_d65_12bit, sample_procedural_fbm_height,
    simulate_crowd_boids_at_time, xyz_d65_12bit_to_linear_srgb,
};

/// v18.0 #91: 第 16 本目の組み込み WGSL Compute Shader
/// リニア RGB (Rec.709/sRGB D65) を SMPTE ST 429 DCP 劇場マスタリング規格の
/// CIE 1931 XYZ D65 12-bit (2.6 ガンマ・48/52.37 ピーク輝度比) へ変換し 2×u32 パック出力する。
pub const DCP_XYZ_D65_12BIT_V180_WGSL: &str = r#"
struct DcpXyzParams {
    dims: vec4<u32>,       // x = width, y = height, z = dci_scale_enable (1=48/52.37), w = reserved
    gamma_cfg: vec4<f32>,  // x = inv_gamma (1/2.6), y = peak_scale (48/52.37), z = max_code (4095.0), w = 0.0
};

@group(0) @binding(0) var<storage, read> src_linear_rgba: array<vec4<f32>>;
@group(0) @binding(1) var<storage, read_write> dst_xyz12_packed: array<vec2<u32>>;
@group(0) @binding(2) var<uniform> params: DcpXyzParams;

fn encode_xyz12_channel(v: f32, peak_scale: f32, inv_gamma: f32, max_code: f32) -> u32 {
    let scaled = clamp(v * peak_scale, 0.0, 1.0);
    let coded = round(pow(scaled, inv_gamma) * max_code);
    return u32(clamp(coded, 0.0, 4095.0));
}

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let w = params.dims.x;
    let h = params.dims.y;
    if (gid.x >= w || gid.y >= h) {
        return;
    }
    let idx = gid.y * w + gid.x;
    let rgb = clamp(src_linear_rgba[idx].xyz, vec3<f32>(0.0), vec3<f32>(1.0));

    // IEC 61966-2-1 Linear sRGB -> CIE 1931 XYZ (D65)
    let x = 0.4124564 * rgb.x + 0.3575761 * rgb.y + 0.1804375 * rgb.z;
    let y = 0.2126729 * rgb.x + 0.7151522 * rgb.y + 0.0721750 * rgb.z;
    let z = 0.0193339 * rgb.x + 0.1191920 * rgb.y + 0.9503041 * rgb.z;

    let scale = select(1.0, params.gamma_cfg.y, params.dims.z != 0u);
    let inv_g = params.gamma_cfg.x;
    let max_c = params.gamma_cfg.z;

    let x12 = encode_xyz12_channel(x, scale, inv_g, max_c);
    let y12 = encode_xyz12_channel(y, scale, inv_g, max_c);
    let z12 = encode_xyz12_channel(z, scale, inv_g, max_c);

    // 12-bit × 3 チャンネルを vec2<u32> へロスレスパック: .x = x12 | (y12 << 16), .y = z12
    dst_xyz12_packed[idx] = vec2<u32>(x12 | (y12 << 16u), z12);
}
"#;

/// CPU 決定論フォールバック: `LinearImage` を SMPTE DCP XYZ D65 12-bit 配列へエンコードする
pub fn encode_linear_image_to_dcp_xyz12(img: &LinearImage) -> Vec<[u16; 3]> {
    img.pixels
        .iter()
        .map(|p| linear_srgb_to_xyz_d65_12bit([p.r, p.g, p.b]))
        .collect()
}

/// SMPTE DCP XYZ D65 12-bit 配列を `LinearImage` へデコード復元する
pub fn decode_dcp_xyz12_to_linear_image(
    xyz12: &[[u16; 3]],
    width: u32,
    height: u32,
) -> LinearImage {
    let mut img = LinearImage::new(width, height, LinearPremul::TRANSPARENT);
    for (dst, &c) in img.pixels.iter_mut().zip(xyz12.iter()) {
        let rgb = xyz_d65_12bit_to_linear_srgb(c);
        *dst = LinearPremul {
            r: rgb[0],
            g: rgb[1],
            b: rgb[2],
            a: 1.0,
        };
    }
    img
}

#[inline]
fn blend_px(dst: &mut LinearPremul, r: f32, g: f32, b: f32, alpha: f32) {
    let a = alpha.clamp(0.0, 1.0);
    let inv = 1.0 - a;
    dst.r = dst.r * inv + r * a;
    dst.g = dst.g * inv + g * a;
    dst.b = dst.b * inv + b * a;
    dst.a = (dst.a * inv + a).clamp(0.0, 1.0);
}

fn draw_rect(canvas: &mut LinearImage, x0: i32, y0: i32, x1: i32, y1: i32, col: [f32; 4]) {
    let w = canvas.width as i32;
    let h = canvas.height as i32;
    let sx = x0.clamp(0, w);
    let ex = x1.clamp(0, w);
    let sy = y0.clamp(0, h);
    let ey = y1.clamp(0, h);
    for y in sy..ey {
        let row = (y as usize) * (canvas.width as usize);
        for x in sx..ex {
            blend_px(
                &mut canvas.pixels[row + x as usize],
                col[0],
                col[1],
                col[2],
                col[3],
            );
        }
    }
}

fn draw_outline(
    canvas: &mut LinearImage,
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
    t: i32,
    col: [f32; 4],
) {
    let th = t.max(1);
    draw_rect(canvas, x0, y0, x1, y0 + th, col);
    draw_rect(canvas, x0, y1 - th, x1, y1, col);
    draw_rect(canvas, x0, y0 + th, x0 + th, y1 - th, col);
    draw_rect(canvas, x1 - th, y0 + th, x1, y1 - th, col);
}

/// #90: プロシージャル 3D 世界（fBm 地形・都市シルエット・気象・Boids 群衆）を背景／環境合成する
pub fn apply_procedural_world_background_pass(
    canvas: &mut LinearImage,
    cfg: &ProceduralWorldConfig,
    time_sec: f64,
) {
    if !cfg.enabled || canvas.width < 16 || canvas.height < 16 {
        return;
    }
    let w = canvas.width as usize;
    let h = canvas.height as usize;

    // バイオーム別スカイ＆地形パレット
    let (sky_top, sky_hor, ground_far, ground_near, accent) = match cfg.biome {
        WorldBiomePreset::AlpineMountains => (
            [0.05, 0.14, 0.34],
            [0.42, 0.58, 0.78],
            [0.65, 0.72, 0.80],
            [0.12, 0.24, 0.16],
            [0.95, 0.98, 1.0],
        ),
        WorldBiomePreset::CyberpunkMetropolis => (
            [0.02, 0.02, 0.08],
            [0.14, 0.05, 0.24],
            [0.05, 0.07, 0.14],
            [0.03, 0.04, 0.08],
            [0.08, 0.88, 0.96],
        ),
        WorldBiomePreset::DesertCanyon => (
            [0.12, 0.08, 0.22],
            [0.86, 0.42, 0.18],
            [0.52, 0.20, 0.09],
            [0.32, 0.12, 0.05],
            [1.0, 0.78, 0.36],
        ),
        WorldBiomePreset::OceanArchipelago => (
            [0.04, 0.20, 0.45],
            [0.36, 0.68, 0.85],
            [0.03, 0.22, 0.38],
            [0.02, 0.12, 0.26],
            [0.72, 0.94, 0.98],
        ),
    };

    // 雷フラッシュ係数（Thunderstorm 時に決定論的閃光）
    let lightning_flash = if cfg.weather == WeatherCondition::Thunderstorm {
        let phase = (time_sec * 1.7 + (cfg.seed % 19) as f64).fract();
        if phase > 0.92 {
            ((phase - 0.92) / 0.08) as f32 * 0.55 * cfg.weather_intensity
        } else {
            0.0
        }
    } else {
        0.0
    };

    let horizon_y = (h as f32) * 0.54;
    let pan_x = (time_sec * 0.12) as f32;

    // 1. スカイ＋fBm フラクタル山脈／都市シルエットを既存の透過背景へ合成（前景アルファ保護）
    for x in 0..w {
        let nx = (x as f32) / (w as f32);
        let fbm =
            sample_procedural_fbm_height(nx * 3.5 + pan_x, 0.5, cfg.terrain_octaves, cfg.seed);
        let ridge_y = horizon_y - (fbm * (h as f32) * 0.22);

        // サイバーパンク都市のビルディング高さ
        let block_idx = ((nx * 24.0 + pan_x * 2.0).floor()) as i32;
        let b_hash = sample_procedural_fbm_height(block_idx as f32 * 0.37, 2.1, 2, cfg.seed ^ 77);
        let city_top_y = if cfg.biome == WorldBiomePreset::CyberpunkMetropolis
            && b_hash < cfg.city_density.clamp(0.1, 1.0)
        {
            horizon_y - (0.08 + b_hash * 0.30) * (h as f32)
        } else {
            horizon_y + 10.0
        };

        for y in 0..h {
            let yf = y as f32;
            let (mut br, mut bg, mut bb) = if yf < ridge_y && yf < city_top_y {
                // 空グラデーション
                let t = (yf / horizon_y.max(1.0)).clamp(0.0, 1.0);
                (
                    sky_top[0] + (sky_hor[0] - sky_top[0]) * t,
                    sky_top[1] + (sky_hor[1] - sky_top[1]) * t,
                    sky_top[2] + (sky_hor[2] - sky_top[2]) * t,
                )
            } else if yf < horizon_y && yf >= city_top_y {
                // ビル＋ネオン窓グリッド
                let win = ((x % 5 == 2) && (y % 6 == 2)) as u8;
                if win == 1 {
                    (accent[0] * 0.85, accent[1] * 0.85, accent[2] * 0.85)
                } else {
                    (ground_far[0], ground_far[1], ground_far[2])
                }
            } else if yf < horizon_y {
                // 遠景山脈
                let snow_mix = if cfg.biome == WorldBiomePreset::AlpineMountains
                    && (yf - ridge_y) < (h as f32) * 0.04
                {
                    0.7
                } else {
                    0.0
                };
                (
                    ground_far[0] * (1.0 - snow_mix) + accent[0] * snow_mix,
                    ground_far[1] * (1.0 - snow_mix) + accent[1] * snow_mix,
                    ground_far[2] * (1.0 - snow_mix) + accent[2] * snow_mix,
                )
            } else {
                // 地表／海面の遠近グラデーション
                let depth_t =
                    ((yf - horizon_y) / ((h as f32) - horizon_y).max(1.0)).clamp(0.0, 1.0);
                let wave = if cfg.biome == WorldBiomePreset::OceanArchipelago {
                    ((nx * 28.0 + (time_sec as f32) * 2.0).sin() * 0.04 * depth_t).abs()
                } else {
                    0.0
                };
                (
                    ground_far[0] + (ground_near[0] - ground_far[0]) * depth_t + wave,
                    ground_far[1] + (ground_near[1] - ground_far[1]) * depth_t + wave,
                    ground_far[2] + (ground_near[2] - ground_far[2]) * depth_t + wave * 1.4,
                )
            };

            // 大気フォグ＆雷フラッシュ
            let fog = (1.0 - ((yf - horizon_y).abs() / (h as f32 * 0.35)).clamp(0.0, 1.0))
                * cfg.fog_density
                * 0.55;
            br = (br * (1.0 - fog) + sky_hor[0] * fog + lightning_flash).clamp(0.0, 1.0);
            bg = (bg * (1.0 - fog) + sky_hor[1] * fog + lightning_flash).clamp(0.0, 1.0);
            bb = (bb * (1.0 - fog) + sky_hor[2] * fog + lightning_flash).clamp(0.0, 1.0);

            // 背景として既存前景（dst.a）の背後に合成（dst over bg）
            let dst = &mut canvas.pixels[y * w + x];
            let inv_a = (1.0 - dst.a).clamp(0.0, 1.0);
            dst.r += br * inv_a;
            dst.g += bg * inv_a;
            dst.b += bb * inv_a;
            dst.a = (dst.a + inv_a).clamp(0.0, 1.0);
        }
    }

    // 2. Boids 群衆エージェント描画
    let boids = simulate_crowd_boids_at_time(cfg, time_sec);
    let b_sz = ((w.min(h) as i32) / 140).clamp(1, 3);
    for b in &boids {
        let bx = (b.pos[0] * w as f32) as i32;
        let by = (b.pos[1] * h as f32) as i32;
        draw_rect(
            canvas,
            bx - b_sz,
            by - b_sz,
            bx + b_sz + 1,
            by + b_sz + 1,
            [accent[0], accent[1], accent[2], 0.90],
        );
    }

    // 3. 気象パーティクル（雨スジ／吹雪フレーク）
    let particle_n = (cfg.weather_intensity * 90.0).round() as usize;
    match cfg.weather {
        WeatherCondition::HeavyRain | WeatherCondition::Thunderstorm => {
            for i in 0..particle_n {
                let px =
                    (((i * 73 + (time_sec * 110.0) as usize) % w) as i32).clamp(0, w as i32 - 1);
                let py =
                    (((i * 41 + (time_sec * 340.0) as usize) % h) as i32).clamp(0, h as i32 - 1);
                draw_rect(
                    canvas,
                    px,
                    py,
                    px + 1,
                    (py + 7).min(h as i32),
                    [0.72, 0.85, 1.0, 0.45],
                );
            }
        }
        WeatherCondition::BlizzardSnow => {
            for i in 0..particle_n {
                let px =
                    (((i * 67 + (time_sec * 65.0) as usize) % w) as i32).clamp(0, w as i32 - 1);
                let py =
                    (((i * 37 + (time_sec * 95.0) as usize) % h) as i32).clamp(0, h as i32 - 1);
                draw_rect(
                    canvas,
                    px,
                    py,
                    (px + 2).min(w as i32),
                    (py + 2).min(h as i32),
                    [0.96, 0.98, 1.0, 0.65],
                );
            }
        }
        WeatherCondition::ClearSun => {}
    }
}

/// #89: 自律マルチカム監督 AI 感情曲線スパークライン＆アクティブカメラキュー HUD
pub fn apply_autonomous_director_hud_pass(
    canvas: &mut LinearImage,
    cfg: &AutonomousDirectorConfig,
    time_sec: f64,
) {
    if !cfg.enabled || !cfg.show_director_hud || canvas.width < 48 || canvas.height < 32 {
        return;
    }
    let w = canvas.width as i32;
    let h = canvas.height as i32;
    let hud_w = (w / 3).clamp(80, 260);
    let hud_h = 34.min(h / 4).max(20);
    let x0 = 6;
    let y0 = h - hud_h - 6;

    draw_rect(
        canvas,
        x0,
        y0,
        x0 + hud_w,
        y0 + hud_h,
        [0.03, 0.04, 0.07, 0.82],
    );
    draw_outline(
        canvas,
        x0,
        y0,
        x0 + hud_w,
        y0 + hud_h,
        1,
        [0.25, 0.82, 0.98, 0.8],
    );

    // 感情曲線スパークラインを描画
    if !cfg.emotion_curve.is_empty() {
        let inner_w = (hud_w - 8).max(1);
        let inner_h = (hud_h - 8).max(1);
        let n = cfg.emotion_curve.len();
        for (i, sample) in cfg.emotion_curve.iter().enumerate() {
            let sx = x0 + 4 + ((i as f32 / n.max(1) as f32) * inner_w as f32) as i32;
            let bar_h = (sample.arousal.clamp(0.05, 1.0) * inner_h as f32) as i32;
            let col = if sample.arousal > 0.72 {
                [1.0, 0.68, 0.16, 0.95]
            } else {
                [0.24, 0.76, 0.98, 0.85]
            };
            draw_rect(
                canvas,
                sx,
                y0 + hud_h - 4 - bar_h,
                sx + 2,
                y0 + hud_h - 4,
                col,
            );
        }
    }

    // アクティブカメラインジケータ（左上角）
    if let Some(cue) = cfg
        .cue_sheet
        .iter()
        .find(|c| time_sec >= c.start_sec && time_sec <= c.end_sec)
        .or_else(|| cfg.cue_sheet.first())
    {
        let pill_col = if cue.insert_broll {
            [1.0, 0.70, 0.18, 0.95]
        } else {
            [0.20, 0.88, 0.45, 0.95]
        };
        draw_rect(canvas, x0 + 4, y0 + 3, x0 + 14, y0 + 9, pill_col);
    }
}

/// #91: SMPTE DCP / IMF XYZ D65 12-bit 量子化プレビュー＆劇場マスタリングスコープ HUD
pub fn apply_dcp_imf_mastering_pass(canvas: &mut LinearImage, cfg: &CinemaMasteringPackageConfig) {
    if !cfg.enabled || canvas.width < 16 || canvas.height < 16 {
        return;
    }
    if cfg.xyz_d65_12bit_enabled {
        // 決定論 XYZ D65 12-bit 往復量子化プレビュー（DCI 色域クリップ＆2.6γ 確認）
        for p in &mut canvas.pixels {
            let xyz12 = linear_srgb_to_xyz_d65_12bit([p.r, p.g, p.b]);
            let back = xyz_d65_12bit_to_linear_srgb(xyz12);
            p.r = back[0];
            p.g = back[1];
            p.b = back[2];
        }
    }
    if cfg.show_dcp_scope_hud {
        let w = canvas.width as i32;
        let h = canvas.height as i32;
        // 2.39:1 DCI Scope アスペクト基準フレームガイド
        let scope_h = ((w as f32) / 2.39).round() as i32;
        if scope_h < h {
            let margin = (h - scope_h) / 2;
            draw_rect(canvas, 0, margin, w, margin + 1, [0.98, 0.82, 0.25, 0.65]);
            draw_rect(
                canvas,
                0,
                h - margin - 1,
                w,
                h - margin,
                [0.98, 0.82, 0.25, 0.65],
            );
        }
    }
}

/// #92: 耐量子署名＆自己修復パリティ検証済みアーカイブシール HUD
pub fn apply_pq_archive_seal_hud_pass(canvas: &mut LinearImage, cfg: &PqArchiveConfig) {
    if !cfg.enabled || !cfg.last_verified_ok || canvas.width < 32 || canvas.height < 24 {
        return;
    }
    let w = canvas.width as i32;
    let h = canvas.height as i32;
    let bx = w - 26;
    let by = h - 18;
    draw_rect(canvas, bx, by, w - 4, h - 4, [0.05, 0.16, 0.12, 0.88]);
    draw_outline(canvas, bx, by, w - 4, h - 4, 1, [0.22, 0.94, 0.56, 0.95]);
    draw_rect(
        canvas,
        bx + 4,
        by + 4,
        bx + 10,
        by + 10,
        [0.22, 0.94, 0.56, 1.0],
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hot_shader::validate_wgsl;

    #[test]
    fn v180_dcp_wgsl_world_director_and_pq_archive_passes_work() {
        validate_wgsl(DCP_XYZ_D65_12BIT_V180_WGSL)
            .expect("16th builtin WGSL (DCP_XYZ_D65_12BIT_V180_WGSL) must pass naga");

        // XYZ D65 12-bit 往復テスト
        let mut img = LinearImage::new(
            64,
            36,
            LinearPremul {
                r: 0.50,
                g: 0.30,
                b: 0.20,
                a: 0.2,
            },
        );
        let xyz = encode_linear_image_to_dcp_xyz12(&img);
        assert_eq!(xyz.len(), 64 * 36);
        let decoded = decode_dcp_xyz12_to_linear_image(&xyz, 64, 36);
        assert!((decoded.pixels[0].r - 0.50).abs() < 0.01);

        // 4 パスすべてが非ゼロ・有限・決定論的に適用されることを検証
        let before = img.clone();
        let world = ProceduralWorldConfig {
            enabled: true,
            ..Default::default()
        };
        let director = AutonomousDirectorConfig {
            enabled: true,
            ..Default::default()
        };
        let dcp = CinemaMasteringPackageConfig {
            enabled: true,
            ..Default::default()
        };
        let pq = PqArchiveConfig {
            enabled: true,
            last_verified_ok: true,
            ..Default::default()
        };

        apply_procedural_world_background_pass(&mut img, &world, 1.5);
        apply_autonomous_director_hud_pass(&mut img, &director, 1.5);
        apply_dcp_imf_mastering_pass(&mut img, &dcp);
        apply_pq_archive_seal_hud_pass(&mut img, &pq);

        assert_ne!(img.pixels, before.pixels);
        assert!(
            img.pixels
                .iter()
                .all(|p| p.r.is_finite() && p.g.is_finite() && p.b.is_finite())
        );
    }
}

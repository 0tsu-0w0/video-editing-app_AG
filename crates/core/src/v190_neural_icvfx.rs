//! v19.0 #93〜#96 Neural Optical Flow, Virtual Production ICVFX, Procedural Foley & ZK Provenance
//!
//! - **#93**: マルチスケール Optical Flow 2.0 ＆ 120fps/240fps フレーム補間・モーションブラー再合成
//! - **#94**: バーチャルプロダクション ICVFX（LED ウォール視差錐台・カメラトラッキング・モアレ低減）
//! - **#95**: 決定論プロシージャル Foley ＆ 映像イベント同期効果音・BGM ジェネレータ
//! - **#96**: ゼロ知識 C2PA 風来歴証明（SHA-256 マークル木コミットメント＆選択的開示検証）
//!
//! Pure Rust・ゼロ `unsafe`・追加外部依存ゼロ・完全オフライン決定論実装。

use serde::{Deserialize, Serialize};

use crate::command::EditCommand;
use crate::project::{RgbaColor, TimelineMarker};
use crate::registry::sha256_hex;
use crate::time::{FrameRate, RationalTime};

/// 2 進浮動小数点（IEEE-754）と JSON の完全一致を保証する 1/256 量子化（f64）
#[inline]
fn q64(v: f64) -> f64 {
    (v * 256.0).round() / 256.0
}

/// 2 進浮動小数点（IEEE-754）と JSON の完全一致を保証する 1/256 量子化（f32）
#[inline]
fn q32(v: f32) -> f32 {
    (v * 256.0).round() / 256.0
}

// ============================================================================
// #93 マルチスケール Optical Flow 2.0 ＆ 120fps/240fps フレーム補間
// ============================================================================

/// シーン単位の Optical Flow 2.0 リタイム＆モーションブラー設定 (#93)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OpticalFlowV2Config {
    pub enabled: bool,
    /// 目標補間フレームレート（例: 60.0 / 120.0 / 240.0）
    pub target_fps: f32,
    /// マルチスケールピラミッド階層数（1〜4）
    pub pyramid_levels: u32,
    /// Horn-Schunck 平滑化正則化係数 α
    pub smoothness_alpha: f32,
    /// Forward/Backward 双方向オクルージョン判定しきい値（px）
    pub occlusion_threshold: f32,
    /// フロー駆動方向性モーションブラーのシャッター角度（0〜360°）
    pub shutter_angle_deg: f32,
    /// リタイム倍率（0.25 = 4x スロー, 1.0 = 等倍, 2.0 = 2x 倍速）
    pub retime_factor: f32,
    /// プレビューに動きベクトルグリッド＆FPS バッジを描画する
    pub show_flow_vectors_hud: bool,
}

impl Default for OpticalFlowV2Config {
    fn default() -> Self {
        Self {
            enabled: false,
            target_fps: 120.0,
            pyramid_levels: 3,
            smoothness_alpha: 0.75,
            occlusion_threshold: 1.5,
            shutter_angle_deg: 180.0,
            retime_factor: 0.5,
            show_flow_vectors_hud: true,
        }
    }
}

/// 密オプティカルフロー解析結果（Forward ベクトル場＋双方向オクルージョンマスク）
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OpticalFlowField2D {
    pub width: usize,
    pub height: usize,
    pub vx: Vec<f32>,
    pub vy: Vec<f32>,
    /// true = Forward/Backward 不一致によるオクルージョン領域
    pub occlusion_mask: Vec<bool>,
    pub mean_magnitude_px: f32,
    pub max_magnitude_px: f32,
    pub occlusion_ratio: f32,
}

/// Optical Flow 2.0 リタイム診断サマリ
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OpticalFlowRetimeReport {
    pub source_fps: f32,
    pub target_fps: f32,
    pub frame_multiplier: f32,
    pub mean_motion_px: f32,
    pub max_motion_px: f32,
    pub occlusion_percent: f32,
    pub recommended_shutter_deg: f32,
}

fn downsample_luma_2x(src: &[f32], w: usize, h: usize) -> (Vec<f32>, usize, usize) {
    let nw = (w / 2).max(1);
    let nh = (h / 2).max(1);
    let mut dst = vec![0.0f32; nw * nh];
    for y in 0..nh {
        let sy0 = (y * 2).min(h - 1);
        let sy1 = (sy0 + 1).min(h - 1);
        for x in 0..nw {
            let sx0 = (x * 2).min(w - 1);
            let sx1 = (sx0 + 1).min(w - 1);
            dst[y * nw + x] = 0.25
                * (src[sy0 * w + sx0]
                    + src[sy0 * w + sx1]
                    + src[sy1 * w + sx0]
                    + src[sy1 * w + sx1]);
        }
    }
    (dst, nw, nh)
}

fn sample_luma_bilinear(src: &[f32], w: usize, h: usize, x: f32, y: f32) -> f32 {
    if w == 0 || h == 0 || src.is_empty() {
        return 0.0;
    }
    let cx = x.clamp(0.0, (w - 1) as f32);
    let cy = y.clamp(0.0, (h - 1) as f32);
    let x0 = cx.floor() as usize;
    let y0 = cy.floor() as usize;
    let x1 = (x0 + 1).min(w - 1);
    let y1 = (y0 + 1).min(h - 1);
    let fx = cx - x0 as f32;
    let fy = cy - y0 as f32;
    let v00 = src[y0 * w + x0];
    let v10 = src[y0 * w + x1];
    let v01 = src[y1 * w + x0];
    let v11 = src[y1 * w + x1];
    let top = v00 + (v10 - v00) * fx;
    let bot = v01 + (v11 - v01) * fx;
    top + (bot - top) * fy
}

fn solve_horn_schunck_pyramid(
    i0: &[f32],
    i1: &[f32],
    width: usize,
    height: usize,
    levels: u32,
    alpha: f32,
) -> (Vec<f32>, Vec<f32>) {
    let lvls = levels.clamp(1, 4) as usize;
    let mut pyr0 = vec![(i0.to_vec(), width, height)];
    let mut pyr1 = vec![(i1.to_vec(), width, height)];
    for _ in 1..lvls {
        let (next0, next1) = {
            let (p0, w, h) = pyr0.last().unwrap();
            let (p1, _, _) = pyr1.last().unwrap();
            if *w <= 4 || *h <= 4 {
                break;
            }
            (
                downsample_luma_2x(p0, *w, *h),
                downsample_luma_2x(p1, *w, *h),
            )
        };
        pyr0.push(next0);
        pyr1.push(next1);
    }

    let alpha_sq = alpha.clamp(0.05, 10.0).powi(2);
    let mut u = Vec::new();
    let mut v = Vec::new();
    let mut prev_w = 0usize;
    let mut prev_h = 0usize;

    for lvl in (0..pyr0.len()).rev() {
        let (ref a, w, h) = pyr0[lvl];
        let (ref b, _, _) = pyr1[lvl];
        let mut cur_u = vec![0.0f32; w * h];
        let mut cur_v = vec![0.0f32; w * h];

        if prev_w > 0 && prev_h > 0 {
            let sx = prev_w as f32 / w as f32;
            let sy = prev_h as f32 / h as f32;
            for y in 0..h {
                for x in 0..w {
                    cur_u[y * w + x] =
                        sample_luma_bilinear(&u, prev_w, prev_h, x as f32 * sx, y as f32 * sy)
                            * 2.0;
                    cur_v[y * w + x] =
                        sample_luma_bilinear(&v, prev_w, prev_h, x as f32 * sx, y as f32 * sy)
                            * 2.0;
                }
            }
        }

        // 反復ワープ＋Horn-Schunck 更新（決定論 6 反復）
        let mut ix = vec![0.0f32; w * h];
        let mut iy = vec![0.0f32; w * h];
        let mut it = vec![0.0f32; w * h];
        for y in 0..h {
            let ym = y.saturating_sub(1);
            let yp = (y + 1).min(h - 1);
            for x in 0..w {
                let xm = x.saturating_sub(1);
                let xp = (x + 1).min(w - 1);
                let idx = y * w + x;
                let wx = x as f32 + cur_u[idx];
                let wy = y as f32 + cur_v[idx];
                let b_warped = sample_luma_bilinear(b, w, h, wx, wy);
                let bx_p = sample_luma_bilinear(b, w, h, wx + 1.0, wy);
                let bx_m = sample_luma_bilinear(b, w, h, wx - 1.0, wy);
                let by_p = sample_luma_bilinear(b, w, h, wx, wy + 1.0);
                let by_m = sample_luma_bilinear(b, w, h, wx, wy - 1.0);

                ix[idx] = 0.25 * ((a[y * w + xp] - a[y * w + xm]) + (bx_p - bx_m));
                iy[idx] = 0.25 * ((a[yp * w + x] - a[ym * w + x]) + (by_p - by_m));
                it[idx] = b_warped - a[idx];
            }
        }

        let mut du = vec![0.0f32; w * h];
        let mut dv = vec![0.0f32; w * h];
        let mut next_du = vec![0.0f32; w * h];
        let mut next_dv = vec![0.0f32; w * h];

        for _ in 0..8 {
            for y in 0..h {
                let ym = y.saturating_sub(1);
                let yp = (y + 1).min(h - 1);
                for x in 0..w {
                    let xm = x.saturating_sub(1);
                    let xp = (x + 1).min(w - 1);
                    let idx = y * w + x;
                    let u_bar =
                        0.25 * (du[y * w + xm] + du[y * w + xp] + du[ym * w + x] + du[yp * w + x]);
                    let v_bar =
                        0.25 * (dv[y * w + xm] + dv[y * w + xp] + dv[ym * w + x] + dv[yp * w + x]);
                    let gx = ix[idx];
                    let gy = iy[idx];
                    let denom = alpha_sq + gx * gx + gy * gy;
                    let num = gx * u_bar + gy * v_bar + it[idx];
                    next_du[idx] = (u_bar - gx * num / denom).clamp(-16.0, 16.0);
                    next_dv[idx] = (v_bar - gy * num / denom).clamp(-16.0, 16.0);
                }
            }
            std::mem::swap(&mut du, &mut next_du);
            std::mem::swap(&mut dv, &mut next_dv);
        }

        for idx in 0..(w * h) {
            cur_u[idx] = (cur_u[idx] + du[idx]).clamp(-32.0, 32.0);
            cur_v[idx] = (cur_v[idx] + dv[idx]).clamp(-32.0, 32.0);
        }

        u = cur_u;
        v = cur_v;
        prev_w = w;
        prev_h = h;
    }

    (u, v)
}

/// マルチスケール双方向オプティカルフローを推定し、オクルージョン領域を検出する (#93)
pub fn estimate_bidirectional_optical_flow(
    prev_luma: &[f32],
    next_luma: &[f32],
    width: usize,
    height: usize,
    pyramid_levels: u32,
    smoothness_alpha: f32,
    occlusion_threshold: f32,
) -> OpticalFlowField2D {
    let n = width.saturating_mul(height);
    if n == 0 || prev_luma.len() < n || next_luma.len() < n {
        return OpticalFlowField2D {
            width,
            height,
            vx: Vec::new(),
            vy: Vec::new(),
            occlusion_mask: Vec::new(),
            mean_magnitude_px: 0.0,
            max_magnitude_px: 0.0,
            occlusion_ratio: 0.0,
        };
    }

    let (fwd_u, fwd_v) = solve_horn_schunck_pyramid(
        &prev_luma[..n],
        &next_luma[..n],
        width,
        height,
        pyramid_levels,
        smoothness_alpha,
    );
    let (bwd_u, bwd_v) = solve_horn_schunck_pyramid(
        &next_luma[..n],
        &prev_luma[..n],
        width,
        height,
        pyramid_levels,
        smoothness_alpha,
    );

    let thresh = occlusion_threshold.clamp(0.1, 16.0);
    let mut occlusion_mask = vec![false; n];
    let mut sum_mag = 0.0f64;
    let mut max_mag = 0.0f32;
    let mut occ_count = 0usize;

    for y in 0..height {
        for x in 0..width {
            let idx = y * width + x;
            let fx = fwd_u[idx];
            let fy = fwd_v[idx];
            let mag = (fx * fx + fy * fy).sqrt();
            sum_mag += mag as f64;
            if mag > max_mag {
                max_mag = mag;
            }
            let bx = sample_luma_bilinear(&bwd_u, width, height, x as f32 + fx, y as f32 + fy);
            let by = sample_luma_bilinear(&bwd_v, width, height, x as f32 + fx, y as f32 + fy);
            let fb_err = ((fx + bx).powi(2) + (fy + by).powi(2)).sqrt();
            if fb_err > thresh {
                occlusion_mask[idx] = true;
                occ_count += 1;
            }
        }
    }

    OpticalFlowField2D {
        width,
        height,
        vx: fwd_u,
        vy: fwd_v,
        occlusion_mask,
        mean_magnitude_px: (sum_mag / n as f64) as f32,
        max_magnitude_px: max_mag,
        occlusion_ratio: occ_count as f32 / n as f32,
    }
}

/// オクルージョン対応の双方向バイリニアワープにより任意時刻 `alpha_t ∈ [0, 1]` の中間フレームを合成する (#93)
pub fn synthesize_interpolated_frame_rgba(
    prev_rgba: &[u8],
    next_rgba: &[u8],
    width: usize,
    height: usize,
    flow: &OpticalFlowField2D,
    alpha_t: f32,
) -> Vec<u8> {
    let n = width.saturating_mul(height);
    if n == 0 || prev_rgba.len() < n * 4 || next_rgba.len() < n * 4 {
        return Vec::new();
    }
    let t = alpha_t.clamp(0.0, 1.0);
    let mut out = vec![0u8; n * 4];

    let sample_rgba = |buf: &[u8], fx: f32, fy: f32| -> [f32; 4] {
        let cx = fx.clamp(0.0, (width - 1) as f32);
        let cy = fy.clamp(0.0, (height - 1) as f32);
        let x0 = cx.floor() as usize;
        let y0 = cy.floor() as usize;
        let x1 = (x0 + 1).min(width - 1);
        let y1 = (y0 + 1).min(height - 1);
        let tx = cx - x0 as f32;
        let ty = cy - y0 as f32;
        let mut c = [0.0f32; 4];
        for ch in 0..4 {
            let p00 = buf[(y0 * width + x0) * 4 + ch] as f32;
            let p10 = buf[(y0 * width + x1) * 4 + ch] as f32;
            let p01 = buf[(y1 * width + x0) * 4 + ch] as f32;
            let p11 = buf[(y1 * width + x1) * 4 + ch] as f32;
            let top = p00 + (p10 - p00) * tx;
            let bot = p01 + (p11 - p01) * tx;
            c[ch] = top + (bot - top) * ty;
        }
        c
    };

    for y in 0..height {
        for x in 0..width {
            let idx = y * width + x;
            let vx = flow.vx.get(idx).copied().unwrap_or(0.0);
            let vy = flow.vy.get(idx).copied().unwrap_or(0.0);
            let occluded = flow.occlusion_mask.get(idx).copied().unwrap_or(false);

            let c0 = sample_rgba(prev_rgba, x as f32 - t * vx, y as f32 - t * vy);
            let c1 = sample_rgba(
                next_rgba,
                x as f32 + (1.0 - t) * vx,
                y as f32 + (1.0 - t) * vy,
            );
            // オクルージョン時は近いフレーム側へ重みを寄せてゴーストを抑制
            let w1 = if occluded {
                if t < 0.5 { t * 0.35 } else { 0.65 + t * 0.35 }
            } else {
                t
            };
            let w0 = 1.0 - w1;
            for ch in 0..4 {
                out[idx * 4 + ch] = (c0[ch] * w0 + c1[ch] * w1).round().clamp(0.0, 255.0) as u8;
            }
        }
    }
    out
}

/// Optical Flow 2.0 の解析結果から 120/240fps リタイム推奨レポートを生成する (#93)
pub fn analyze_optical_flow_retime(
    cfg: &OpticalFlowV2Config,
    source_fps: f32,
    flow: &OpticalFlowField2D,
) -> OpticalFlowRetimeReport {
    let src = source_fps.clamp(12.0, 240.0);
    let tgt = cfg.target_fps.clamp(24.0, 240.0);
    let mult = (tgt / src) / cfg.retime_factor.clamp(0.1, 4.0);
    let recommended_shutter = if flow.mean_magnitude_px > 4.0 {
        144.0
    } else if flow.mean_magnitude_px > 1.5 {
        180.0
    } else {
        216.0
    };
    OpticalFlowRetimeReport {
        source_fps: src,
        target_fps: tgt,
        frame_multiplier: q32(mult),
        mean_motion_px: q32(flow.mean_magnitude_px),
        max_motion_px: q32(flow.max_magnitude_px),
        occlusion_percent: q32(flow.occlusion_ratio * 100.0),
        recommended_shutter_deg: recommended_shutter,
    }
}

// ============================================================================
// #94 バーチャルプロダクション ICVFX（LED ウォール視差錐台・モアレ低減）
// ============================================================================

/// 仮想 LED ボリュームのウォール形状プリセット (#94)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LedWallGeometry {
    CurvedArc,
    FlatStudio,
    Wrap270Dome,
    CeilingAndWall,
}

impl LedWallGeometry {
    pub fn label(&self) -> &'static str {
        match self {
            Self::CurvedArc => "Curved 180° LED Volume",
            Self::FlatStudio => "Flat Studio LED Wall",
            Self::Wrap270Dome => "270° Horseshoe Volume",
            Self::CeilingAndWall => "Wall + Ceiling IBL Volume",
        }
    }
}

/// シーン単位のバーチャルプロダクション ICVFX 設定 (#94)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VirtualProdIcvfxConfig {
    pub enabled: bool,
    pub geometry: LedWallGeometry,
    /// LED ボリューム半径（m）
    pub wall_radius_m: f32,
    /// ウォール幅（m）
    pub wall_width_m: f32,
    /// ウォール高さ（m）
    pub wall_height_m: f32,
    /// LED ドットピッチ（mm、例: 1.9 / 2.6）
    pub pixel_pitch_mm: f32,
    /// 6DoF トラッキングカメラ位置 [x, y, z]（m）
    pub camera_pos_m: [f32; 3],
    /// カメラ水平パン（deg）
    pub camera_yaw_deg: f32,
    /// カメラチルト（deg）
    pub camera_pitch_deg: f32,
    /// カメラ水平 FOV（deg）
    pub camera_fov_deg: f32,
    /// インナー錐台オーバースキャン倍率（例: 1.15）
    pub inner_frustum_overscan: f32,
    /// モアレ低減光学ローパスフィルタ強度（0.0〜1.0）
    pub moire_lowpass_strength: f32,
    /// アウターウォール環境光露出（EV）
    pub outer_ambient_exposure: f32,
    /// Genlock 同期周波数（Hz: 24.0 / 25.0 / 30.0 / 60.0）
    pub genlock_fps: f32,
    /// カメラシャッター位相角（deg）
    pub shutter_phase_deg: f32,
    /// プレビューにインナー錐台枠と Genlock ステータス HUD を重ねる
    pub show_frustum_hud: bool,
}

impl Default for VirtualProdIcvfxConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            geometry: LedWallGeometry::CurvedArc,
            wall_radius_m: 6.0,
            wall_width_m: 14.0,
            wall_height_m: 5.0,
            pixel_pitch_mm: 2.5,
            camera_pos_m: [0.0, 1.5, 2.0],
            camera_yaw_deg: 0.0,
            camera_pitch_deg: 0.0,
            camera_fov_deg: 48.0,
            inner_frustum_overscan: 1.125,
            moire_lowpass_strength: 0.375,
            outer_ambient_exposure: -0.5,
            genlock_fps: 24.0,
            shutter_phase_deg: 0.0,
            show_frustum_hud: true,
        }
    }
}

/// ICVFX インナー錐台投影・モアレ・Genlock 診断レポート (#94)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IcvfxFrustumReport {
    /// LED ウォール UV 空間上のインナー錐台矩形 `[u_min, v_min, u_max, v_max]`
    pub inner_frustum_uv_rect: [f32; 4],
    /// カメラから LED ウォール面までの最短実効距離（m）
    pub camera_to_wall_m: f32,
    /// ナイキスト基準によるモアレ発生リスク（0.0 = 安全 〜 1.0 = 高リスク）
    pub nyquist_moire_risk: f32,
    /// 推奨ローパス強度（0.0〜1.0）
    pub recommended_lowpass: f32,
    /// Genlock / シャッター位相がスキャンライン安全域内か
    pub genlock_sync_ok: bool,
    /// 物理 LED パネル解像度 [width_px, height_px]
    pub led_resolution_px: [u32; 2],
}

/// 6DoF カメラ位置・角度と LED ボリューム形状からインナー錐台 UV 矩形・モアレ危険度を決定論的に算出する (#94)
pub fn compute_icvfx_frustum_projection(cfg: &VirtualProdIcvfxConfig) -> IcvfxFrustumReport {
    let radius = cfg.wall_radius_m.clamp(2.0, 30.0);
    let wall_w = cfg.wall_width_m.clamp(2.0, 60.0);
    let wall_h = cfg.wall_height_m.clamp(2.0, 20.0);
    let pitch = cfg.pixel_pitch_mm.clamp(0.9, 10.0);

    let led_w_px = ((wall_w * 1000.0) / pitch).round().clamp(512.0, 32768.0) as u32;
    let led_h_px = ((wall_h * 1000.0) / pitch).round().clamp(256.0, 16384.0) as u32;

    // カメラから LED ウォールまでの距離（曲率考慮）
    let cam_dist = match cfg.geometry {
        LedWallGeometry::FlatStudio => (radius + cfg.camera_pos_m[2]).clamp(0.5, 40.0),
        LedWallGeometry::CurvedArc
        | LedWallGeometry::Wrap270Dome
        | LedWallGeometry::CeilingAndWall => {
            let radial = (cfg.camera_pos_m[0].powi(2) + cfg.camera_pos_m[2].powi(2)).sqrt();
            (radius - radial * 0.5).clamp(0.75, 40.0)
        }
    };

    let fov_rad = cfg.camera_fov_deg.clamp(15.0, 110.0).to_radians();
    let overscan = cfg.inner_frustum_overscan.clamp(1.0, 1.5);
    let proj_w_m = 2.0 * cam_dist * (fov_rad * 0.5).tan() * overscan;
    let proj_h_m = proj_w_m * (9.0 / 16.0);

    // 視差オフセット（カメラ X/Y + Yaw/Pitch）
    let yaw_rad = cfg.camera_yaw_deg.clamp(-60.0, 60.0).to_radians();
    let pitch_rad = cfg.camera_pitch_deg.clamp(-35.0, 35.0).to_radians();
    let center_u =
        (0.5 + (cfg.camera_pos_m[0] + cam_dist * yaw_rad.tan()) / wall_w).clamp(0.1, 0.9);
    let center_v = (0.5
        - ((cfg.camera_pos_m[1] - wall_h * 0.35) + cam_dist * pitch_rad.tan()) / wall_h)
        .clamp(0.1, 0.9);

    let half_u = (proj_w_m / wall_w * 0.5).clamp(0.08, 0.48);
    let half_v = (proj_h_m / wall_h * 0.5).clamp(0.08, 0.48);
    let u0 = q32((center_u - half_u).clamp(0.02, 0.88));
    let v0 = q32((center_v - half_v).clamp(0.02, 0.88));
    let u1 = q32((center_u + half_u).clamp(u0 + 0.1, 0.98));
    let v1 = q32((center_v + half_v).clamp(v0 + 0.1, 0.98));

    // ナイキスト基準距離（pixel_pitch_mm * 1.25m 付近より近いとモアレ増加）
    let safe_dist_m = pitch * 1.35;
    let moire_risk = ((safe_dist_m - cam_dist) / safe_dist_m + 0.18).clamp(0.0, 1.0);
    let recommended_lowpass = q32((moire_risk * 0.85).clamp(0.05, 0.95));

    // Genlock 同期判定（標準フレームレート＆シャッター位相ずれ許容内）
    let std_fps = [23.976f32, 24.0, 25.0, 29.97, 30.0, 48.0, 50.0, 59.94, 60.0];
    let fps_locked = std_fps.iter().any(|&f| (cfg.genlock_fps - f).abs() < 0.08);
    let phase_ok = cfg.shutter_phase_deg.abs() <= 15.0;

    IcvfxFrustumReport {
        inner_frustum_uv_rect: [u0, v0, u1, v1],
        camera_to_wall_m: q32(cam_dist),
        nyquist_moire_risk: q32(moire_risk),
        recommended_lowpass,
        genlock_sync_ok: fps_locked && phase_ok,
        led_resolution_px: [led_w_px, led_h_px],
    }
}

// ============================================================================
// #95 決定論プロシージャル Foley ＆ 映像イベント同期効果音ジェネレータ
// ============================================================================

/// 物理モデリング Foley 効果音イベント種別 (#95)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FoleyEventKind {
    FootstepGravel,
    WhooshTransition,
    CinematicImpact,
    RainAmbience,
    MechanicalClick,
    SynthRiser,
}

impl FoleyEventKind {
    pub fn label(&self) -> &'static str {
        match self {
            Self::FootstepGravel => "Footstep (Gravel)",
            Self::WhooshTransition => "Whoosh Transition",
            Self::CinematicImpact => "Cinematic Sub Impact",
            Self::RainAmbience => "Rain Ambience Bed",
            Self::MechanicalClick => "Mechanical Shutter/Click",
            Self::SynthRiser => "Tension Synth Riser",
        }
    }
}

/// タイムライン上のプロシージャル Foley イベントキュー (#95)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FoleyEventCue {
    pub id: u32,
    pub time_sec: f64,
    pub duration_sec: f64,
    pub kind: FoleyEventKind,
    pub intensity: f32,
    /// ステレオ定位（-1.0 左 〜 +1.0 右）
    pub pan: f32,
    pub pitch_scale: f32,
    pub label: String,
}

/// シーン単位の決定論プロシージャル Foley 設定 (#95)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProceduralFoleyConfig {
    pub enabled: bool,
    pub sample_rate: u32,
    pub master_gain_db: f32,
    pub auto_detect_cuts: bool,
    pub room_reverb_mix: f32,
    pub show_foley_hud: bool,
    pub seed: u64,
    pub cues: Vec<FoleyEventCue>,
}

impl Default for ProceduralFoleyConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            sample_rate: 48_000,
            master_gain_db: -3.0,
            auto_detect_cuts: true,
            room_reverb_mix: 0.25,
            show_foley_hud: true,
            seed: 19001,
            cues: vec![
                FoleyEventCue {
                    id: 1,
                    time_sec: 0.0,
                    duration_sec: 2.0,
                    kind: FoleyEventKind::RainAmbience,
                    intensity: 0.375,
                    pan: 0.0,
                    pitch_scale: 1.0,
                    label: "Opening Rain Bed".into(),
                },
                FoleyEventCue {
                    id: 2,
                    time_sec: 0.5,
                    duration_sec: 0.5,
                    kind: FoleyEventKind::WhooshTransition,
                    intensity: 0.75,
                    pan: -0.25,
                    pitch_scale: 1.0,
                    label: "Cut #1 Whoosh".into(),
                },
                FoleyEventCue {
                    id: 3,
                    time_sec: 1.25,
                    duration_sec: 0.75,
                    kind: FoleyEventKind::CinematicImpact,
                    intensity: 0.875,
                    pan: 0.0,
                    pitch_scale: 1.0,
                    label: "Title Drop Impact".into(),
                },
            ],
        }
    }
}

/// プロシージャル Foley 合成結果サマリ (#95)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FoleySynthSummary {
    pub cue_count: usize,
    pub total_duration_sec: f64,
    pub sample_rate: u32,
    pub peak_dbfs: f32,
    pub rms_dbfs: f32,
    pub pcm_samples_per_ch: usize,
}

/// 決定論的にシーン尺に応じた Foley キュー群を自動配置する (#95)
pub fn plan_foley_cues_for_duration(
    cfg: &mut ProceduralFoleyConfig,
    total_duration_sec: f64,
) -> usize {
    let dur = q64(total_duration_sec.clamp(1.0, 600.0));
    cfg.cues.clear();
    let mut id = 1u32;

    // 1. ベース環境音
    cfg.cues.push(FoleyEventCue {
        id,
        time_sec: 0.0,
        duration_sec: dur.min(8.0),
        kind: FoleyEventKind::RainAmbience,
        intensity: 0.25,
        pan: 0.0,
        pitch_scale: 1.0,
        label: "Ambient Room/Rain Bed".into(),
    });
    id += 1;

    // 2. 等間隔リズム＋アクセントで足音・ウッシュ・インパクト・ライザーを配置
    let step = q64((dur / 6.0).clamp(0.5, 4.0));
    let mut t = 0.25f64;
    let mut idx = 0usize;
    while t < dur - 0.25 && cfg.cues.len() < 48 {
        let (kind, len, pan, intensity, label): (FoleyEventKind, f64, f32, f32, String) =
            match idx % 5 {
                0 => (
                    FoleyEventKind::FootstepGravel,
                    0.25,
                    -0.25,
                    0.625,
                    format!("Footstep L #{}", idx + 1),
                ),
                1 => (
                    FoleyEventKind::MechanicalClick,
                    0.125,
                    0.25,
                    0.5,
                    format!("Shutter Click #{}", idx + 1),
                ),
                2 => (
                    FoleyEventKind::WhooshTransition,
                    0.5,
                    0.0,
                    0.75,
                    format!("Cut Whoosh #{}", idx + 1),
                ),
                3 => (
                    FoleyEventKind::SynthRiser,
                    0.75,
                    0.125,
                    0.625,
                    format!("Tension Riser #{}", idx + 1),
                ),
                _ => (
                    FoleyEventKind::CinematicImpact,
                    0.875,
                    0.0,
                    0.875,
                    format!("Beat Impact #{}", idx + 1),
                ),
            };
        cfg.cues.push(FoleyEventCue {
            id,
            time_sec: q64(t),
            duration_sec: q64(len.min(dur - t)),
            kind,
            intensity,
            pan,
            pitch_scale: 1.0,
            label,
        });
        id += 1;
        idx += 1;
        t = q64(t + step);
    }
    cfg.cues.len()
}

#[inline]
fn xorshift64(state: &mut u64) -> f32 {
    let mut x = *state;
    if x == 0 {
        x = 0x9E37_79B9_7F4A_7C15;
    }
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    *state = x;
    ((x >> 40) as f32 / ((1u64 << 24) as f32)) * 2.0 - 1.0
}

/// 物理モデリングにより 48kHz ステレオ PCM（L, R）を決定論的に合成する (#95)
pub fn synthesize_procedural_foley_stereo_pcm(
    cfg: &ProceduralFoleyConfig,
    total_duration_sec: f64,
) -> (Vec<f32>, Vec<f32>, FoleySynthSummary) {
    let sr = cfg.sample_rate.clamp(8_000, 96_000);
    let dur = total_duration_sec.clamp(0.25, 30.0);
    let total_samples = ((dur * sr as f64).round() as usize).clamp(256, sr as usize * 30);
    let mut left = vec![0.0f32; total_samples];
    let mut right = vec![0.0f32; total_samples];

    let master_gain = 10.0f32.powf(cfg.master_gain_db.clamp(-36.0, 6.0) / 20.0);
    let mut rng = cfg.seed ^ 0x517C_C1B7_2722_0A95;

    for cue in &cfg.cues {
        let start = ((cue.time_sec.max(0.0) * sr as f64).round() as usize).min(total_samples);
        let len = ((cue.duration_sec.clamp(0.02, 10.0) * sr as f64).round() as usize)
            .min(total_samples.saturating_sub(start));
        if len == 0 {
            continue;
        }
        let pan = cue.pan.clamp(-1.0, 1.0);
        let gain_l = ((1.0 - pan) * 0.5).sqrt() * cue.intensity.clamp(0.0, 1.5);
        let gain_r = ((1.0 + pan) * 0.5).sqrt() * cue.intensity.clamp(0.0, 1.5);
        let pitch = cue.pitch_scale.clamp(0.25, 4.0);

        let mut lp = 0.0f32;
        for i in 0..len {
            let t_norm = i as f32 / len as f32;
            let t_sec = i as f32 / sr as f32;
            let white = xorshift64(&mut rng);
            let sample = match cue.kind {
                FoleyEventKind::FootstepGravel => {
                    let env = (-t_norm * 14.0).exp();
                    lp += 0.35 * (white - lp);
                    let crunch = (t_sec * 190.0 * pitch * std::f32::consts::TAU).sin() * 0.35;
                    (lp * 0.85 + crunch) * env
                }
                FoleyEventKind::WhooshTransition => {
                    let env = (t_norm * std::f32::consts::PI).sin().powf(1.4);
                    let cutoff = (0.04 + 0.38 * env).clamp(0.02, 0.8);
                    lp += cutoff * (white - lp);
                    let tone = (t_sec * (140.0 + 380.0 * env) * pitch * std::f32::consts::TAU)
                        .sin()
                        * 0.18;
                    (lp + tone) * env
                }
                FoleyEventKind::CinematicImpact => {
                    let env = (-t_norm * 5.2).exp();
                    let freq = (110.0 * (-t_norm * 2.8).exp() + 34.0) * pitch;
                    let sub = (t_sec * freq * std::f32::consts::TAU).sin();
                    let transient = white * (-t_norm * 42.0).exp() * 0.45;
                    (sub * 0.85 + transient) * env
                }
                FoleyEventKind::RainAmbience => {
                    let fade_in = (t_norm * 12.0).min(1.0);
                    let fade_out = ((1.0 - t_norm) * 12.0).min(1.0);
                    lp += 0.22 * (white - lp);
                    let drop = if white.abs() > 0.96 { white * 0.5 } else { 0.0 };
                    (lp * 0.35 + drop) * fade_in * fade_out
                }
                FoleyEventKind::MechanicalClick => {
                    let env = (-t_norm * 55.0).exp();
                    let modal = (t_sec * 1650.0 * pitch * std::f32::consts::TAU).sin() * 0.6
                        + (t_sec * 3420.0 * pitch * std::f32::consts::TAU).sin() * 0.4;
                    (modal + white * 0.3) * env
                }
                FoleyEventKind::SynthRiser => {
                    let env = t_norm.powf(1.6) * (1.0 - (t_norm - 0.96).max(0.0) * 25.0).max(0.0);
                    let f1 = (110.0 + 660.0 * t_norm * t_norm) * pitch;
                    let f2 = f1 * 1.498;
                    let sig = 0.55 * (t_sec * f1 * std::f32::consts::TAU).sin()
                        + 0.35 * (t_sec * f2 * std::f32::consts::TAU).sin();
                    (sig + white * 0.08) * env
                }
            };
            left[start + i] += sample * gain_l;
            right[start + i] += sample * gain_r;
        }
    }

    // 簡易 Schroeder コムリバーブ（ステレオ広がり付き）
    let rev_mix = cfg.room_reverb_mix.clamp(0.0, 0.75);
    if rev_mix > 0.001 {
        let d_l = ((sr as f32 * 0.029) as usize).max(16);
        let d_r = ((sr as f32 * 0.037) as usize).max(16);
        let mut buf_l = vec![0.0f32; d_l];
        let mut buf_r = vec![0.0f32; d_r];
        let mut p_l = 0usize;
        let mut p_r = 0usize;
        for i in 0..total_samples {
            let dry_l = left[i];
            let dry_r = right[i];
            let wet_l = buf_l[p_l];
            let wet_r = buf_r[p_r];
            buf_l[p_l] = dry_l + wet_l * 0.42;
            buf_r[p_r] = dry_r + wet_r * 0.42;
            p_l = (p_l + 1) % d_l;
            p_r = (p_r + 1) % d_r;
            left[i] = dry_l * (1.0 - rev_mix) + wet_l * rev_mix;
            right[i] = dry_r * (1.0 - rev_mix) + wet_r * rev_mix;
        }
    }

    let mut peak = 0.0f32;
    let mut sum_sq = 0.0f64;
    for i in 0..total_samples {
        left[i] = (left[i] * master_gain).tanh();
        right[i] = (right[i] * master_gain).tanh();
        peak = peak.max(left[i].abs()).max(right[i].abs());
        sum_sq += (left[i] as f64).powi(2) + (right[i] as f64).powi(2);
    }
    let rms = (sum_sq / (2.0 * total_samples as f64)).sqrt() as f32;
    let peak_dbfs = if peak > 1e-6 {
        20.0 * peak.log10()
    } else {
        -96.0
    };
    let rms_dbfs = if rms > 1e-6 {
        20.0 * rms.log10()
    } else {
        -96.0
    };

    let summary = FoleySynthSummary {
        cue_count: cfg.cues.len(),
        total_duration_sec: q64(dur),
        sample_rate: sr,
        peak_dbfs: q32(peak_dbfs),
        rms_dbfs: q32(rms_dbfs),
        pcm_samples_per_ch: total_samples,
    };
    (left, right, summary)
}

/// Foley イベントキュー群を 1-Undo のタイムラインマーカー一括配置コマンドに変換する (#95)
pub fn build_foley_markers_command(cfg: &ProceduralFoleyConfig, fps: FrameRate) -> EditCommand {
    let mut commands = Vec::with_capacity(cfg.cues.len());
    for cue in &cfg.cues {
        let frame = (cue.time_sec * fps.as_f64()).round().max(0.0) as i64;
        let time = RationalTime::from_frame(frame, fps);
        let mut marker = TimelineMarker::new(
            time,
            format!("[Foley] {} ({})", cue.label, cue.kind.label()),
        );
        marker.color = match cue.kind {
            FoleyEventKind::CinematicImpact => RgbaColor {
                r: 0.98,
                g: 0.35,
                b: 0.28,
                a: 1.0,
            },
            FoleyEventKind::WhooshTransition => RgbaColor {
                r: 0.25,
                g: 0.82,
                b: 0.98,
                a: 1.0,
            },
            FoleyEventKind::SynthRiser => RgbaColor {
                r: 0.82,
                g: 0.45,
                b: 0.98,
                a: 1.0,
            },
            _ => RgbaColor {
                r: 0.35,
                g: 0.92,
                b: 0.56,
                a: 1.0,
            },
        };
        commands.push(EditCommand::AddMarker { marker });
    }
    EditCommand::Batch {
        label: "Apply Procedural Foley Markers".into(),
        commands,
    }
}

// ============================================================================
// #96 ゼロ知識 C2PA 風来歴証明（マークル木コミットメント＆選択的開示検証）
// ============================================================================

/// 証明可能な来歴クレーム種別 (#96)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProvenanceClaimKind {
    NoGenerativeAiUsed,
    CameraOriginalSource,
    NonDestructiveColorOnly,
    TimelineIntegrityVerified,
}

impl ProvenanceClaimKind {
    pub fn assertion_id(&self) -> &'static str {
        match self {
            Self::NoGenerativeAiUsed => "ve.c2pa.no_generative_ai",
            Self::CameraOriginalSource => "ve.c2pa.camera_original_verified",
            Self::NonDestructiveColorOnly => "ve.c2pa.non_destructive_color_only",
            Self::TimelineIntegrityVerified => "ve.c2pa.timeline_merkle_verified",
        }
    }
}

/// コミットメント化された編集ステップ（秘匿パラメータ本体は開示しない）(#96)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProvenanceEditStep {
    pub step_index: u32,
    pub operation: String,
    pub actor_role: String,
    pub timestamp_utc: String,
    /// `SHA-256("zk-step|" || operation || "|" || actor_role || "|" || timestamp || "|" || private_params || "|" || salt)`
    pub param_commitment_hex: String,
}

/// シーン単位のゼロ知識 C2PA 風来歴証明設定 (#96)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ZkProvenanceConfig {
    pub enabled: bool,
    pub creator_name: String,
    pub organization: String,
    pub asset_fingerprint_sha256: String,
    pub salt_hex: String,
    pub claims: Vec<ProvenanceClaimKind>,
    pub steps: Vec<ProvenanceEditStep>,
    pub last_merkle_root_hex: String,
    pub last_verified_ok: bool,
    pub show_provenance_badge: bool,
}

impl Default for ZkProvenanceConfig {
    fn default() -> Self {
        let salt = "190c2pa5a17000000000000000000001";
        let steps = vec![
            ProvenanceEditStep {
                step_index: 0,
                operation: "ingest.camera_raw".into(),
                actor_role: "DIT".into(),
                timestamp_utc: "2026-12-07T00:00:00Z".into(),
                param_commitment_hex: commit_provenance_step(
                    "ingest.camera_raw",
                    "DIT",
                    "2026-12-07T00:00:00Z",
                    "lens=35mm;iso=800;camera_serial=REDACTED",
                    salt,
                ),
            },
            ProvenanceEditStep {
                step_index: 1,
                operation: "color.acescg_grade".into(),
                actor_role: "Colorist".into(),
                timestamp_utc: "2026-12-07T00:15:00Z".into(),
                param_commitment_hex: commit_provenance_step(
                    "color.acescg_grade",
                    "Colorist",
                    "2026-12-07T00:15:00Z",
                    "exposure=+0.25;lut=studio_2383",
                    salt,
                ),
            },
            ProvenanceEditStep {
                step_index: 2,
                operation: "edit.trim_and_mix".into(),
                actor_role: "Editor".into(),
                timestamp_utc: "2026-12-07T00:30:00Z".into(),
                param_commitment_hex: commit_provenance_step(
                    "edit.trim_and_mix",
                    "Editor",
                    "2026-12-07T00:30:00Z",
                    "cut_frames=0..720;lufs=-14.0",
                    salt,
                ),
            },
        ];
        Self {
            enabled: false,
            creator_name: "VE Studio Lead".into(),
            organization: "VE Open Cinema Lab".into(),
            asset_fingerprint_sha256: sha256_hex(b"ve-studio-camera-master-v19"),
            salt_hex: salt.into(),
            claims: vec![
                ProvenanceClaimKind::NoGenerativeAiUsed,
                ProvenanceClaimKind::CameraOriginalSource,
                ProvenanceClaimKind::TimelineIntegrityVerified,
            ],
            steps,
            last_merkle_root_hex: String::new(),
            last_verified_ok: false,
            show_provenance_badge: true,
        }
    }
}

/// 選択的開示ゼロ知識マークル証明オブジェクト (#96)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ZkMerkleDisclosureProof {
    pub merkle_root_hex: String,
    pub disclosed_step_index: usize,
    pub leaf_hash_hex: String,
    /// `(sibling_is_left, sibling_hash_hex)`
    pub sibling_hashes: Vec<(bool, String)>,
    pub claim_commitment_hex: String,
    pub c2pa_manifest_sha256: String,
}

/// 編集ステップの秘匿パラメータをソルト付き SHA-256 コミットメントに変換する (#96)
pub fn commit_provenance_step(
    operation: &str,
    actor_role: &str,
    timestamp_utc: &str,
    private_params: &str,
    salt_hex: &str,
) -> String {
    let payload = format!(
        "zk-step|{}|{}|{}|{}|{}",
        operation, actor_role, timestamp_utc, private_params, salt_hex
    );
    sha256_hex(payload.as_bytes())
}

fn merkle_leaf_hash(step: &ProvenanceEditStep, asset_fp: &str) -> String {
    let payload = format!(
        "leaf|{}|{}|{}|{}|{}|{}",
        step.step_index,
        step.operation,
        step.actor_role,
        step.timestamp_utc,
        step.param_commitment_hex,
        asset_fp
    );
    sha256_hex(payload.as_bytes())
}

fn merkle_parent_hash(left: &str, right: &str) -> String {
    let payload = format!("node|{}|{}", left, right);
    sha256_hex(payload.as_bytes())
}

/// 選択的開示マークル包含証明を構築する（非開示ステップのパラメータ本体は露出しない）(#96)
pub fn build_zk_provenance_merkle_proof(
    cfg: &ZkProvenanceConfig,
    disclose_step_index: usize,
) -> ZkMerkleDisclosureProof {
    let claims_joined = cfg
        .claims
        .iter()
        .map(|c| c.assertion_id())
        .collect::<Vec<_>>()
        .join(",");
    let claim_commitment_hex = sha256_hex(
        format!(
            "claims|{}|{}|{}",
            claims_joined, cfg.asset_fingerprint_sha256, cfg.salt_hex
        )
        .as_bytes(),
    );

    if cfg.steps.is_empty() {
        let root = sha256_hex(format!("empty|{}", claim_commitment_hex).as_bytes());
        return ZkMerkleDisclosureProof {
            merkle_root_hex: root.clone(),
            disclosed_step_index: 0,
            leaf_hash_hex: root.clone(),
            sibling_hashes: Vec::new(),
            claim_commitment_hex,
            c2pa_manifest_sha256: sha256_hex(root.as_bytes()),
        };
    }

    let target_idx = disclose_step_index.min(cfg.steps.len() - 1);
    let mut level: Vec<String> = cfg
        .steps
        .iter()
        .map(|s| merkle_leaf_hash(s, &cfg.asset_fingerprint_sha256))
        .collect();
    let leaf_hash_hex = level[target_idx].clone();
    let mut idx = target_idx;
    let mut siblings = Vec::new();

    while level.len() > 1 {
        if level.len() % 2 == 1 {
            let last = level.last().cloned().unwrap_or_default();
            level.push(last);
        }
        let is_right = idx % 2 == 1;
        let sib_idx = if is_right { idx - 1 } else { idx + 1 };
        siblings.push((is_right, level[sib_idx].clone()));

        let mut next = Vec::with_capacity(level.len() / 2);
        for i in (0..level.len()).step_by(2) {
            next.push(merkle_parent_hash(&level[i], &level[i + 1]));
        }
        level = next;
        idx /= 2;
    }

    let merkle_root_hex = level[0].clone();
    let manifest_payload = format!(
        "c2pa-zk-v1|{}|{}|{}|{}",
        merkle_root_hex, claim_commitment_hex, cfg.creator_name, cfg.organization
    );
    let c2pa_manifest_sha256 = sha256_hex(manifest_payload.as_bytes());

    ZkMerkleDisclosureProof {
        merkle_root_hex,
        disclosed_step_index: target_idx,
        leaf_hash_hex,
        sibling_hashes: siblings,
        claim_commitment_hex,
        c2pa_manifest_sha256,
    }
}

/// ゼロ知識マークル包含証明をオフライン検証する（改ざん時は false）(#96)
pub fn verify_zk_provenance_proof(
    proof: &ZkMerkleDisclosureProof,
    expected_root_hex: &str,
) -> bool {
    if expected_root_hex.is_empty() || proof.merkle_root_hex != expected_root_hex {
        return false;
    }
    let mut cur = proof.leaf_hash_hex.clone();
    for (sibling_is_left, sib) in &proof.sibling_hashes {
        cur = if *sibling_is_left {
            merkle_parent_hash(sib, &cur)
        } else {
            merkle_parent_hash(&cur, sib)
        };
    }
    cur == expected_root_hex
}

/// C2PA 互換 JSON 来歴マニフェスト（選択的開示証明付き）を出力する (#96)
pub fn export_c2pa_compatible_manifest_json(
    cfg: &ZkProvenanceConfig,
    proof: &ZkMerkleDisclosureProof,
) -> String {
    let assertions: Vec<String> = cfg
        .claims
        .iter()
        .map(|c| format!("\"{}\"", c.assertion_id()))
        .collect();
    format!(
        "{{\n  \"schema\": \"ve.c2pa.zk_provenance.v1\",\n  \"claim_generator\": \"VideoEdit Studio v19.0 (Pure Rust, zero unsafe)\",\n  \"creator\": \"{}\",\n  \"organization\": \"{}\",\n  \"asset_sha256\": \"{}\",\n  \"assertions\": [{}],\n  \"total_committed_steps\": {},\n  \"disclosed_step_index\": {},\n  \"merkle_root_sha256\": \"{}\",\n  \"claim_commitment_sha256\": \"{}\",\n  \"manifest_sha256\": \"{}\",\n  \"selective_disclosure_only\": true\n}}",
        cfg.creator_name.replace('"', "\\\""),
        cfg.organization.replace('"', "\\\""),
        cfg.asset_fingerprint_sha256,
        assertions.join(", "),
        cfg.steps.len(),
        proof.disclosed_step_index,
        proof.merkle_root_hex,
        proof.claim_commitment_hex,
        proof.c2pa_manifest_sha256
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn v190_optical_flow_v2_estimates_translation_and_interpolates_frame() {
        let w = 24usize;
        let h = 16usize;
        let mut prev_luma = vec![0.0f32; w * h];
        let mut next_luma = vec![0.0f32; w * h];
        let mut prev_rgba = vec![0u8; w * h * 4];
        let mut next_rgba = vec![0u8; w * h * 4];

        // 滑らかなガウス塊を右に 2px 移動
        for y in 0..h {
            for x in 0..w {
                let g0 = (-(((x as f32 - 10.0).powi(2) + (y as f32 - 8.0).powi(2)) / 10.0)).exp();
                let g1 = (-(((x as f32 - 12.0).powi(2) + (y as f32 - 8.0).powi(2)) / 10.0)).exp();
                prev_luma[y * w + x] = g0;
                next_luma[y * w + x] = g1;
                let idx = (y * w + x) * 4;
                let v0 = (g0 * 255.0) as u8;
                let v1 = (g1 * 255.0) as u8;
                prev_rgba[idx..idx + 4].copy_from_slice(&[v0, v0, v0, 255]);
                next_rgba[idx..idx + 4].copy_from_slice(&[v1, v1, v1, 255]);
            }
        }

        let cfg = OpticalFlowV2Config {
            enabled: true,
            target_fps: 120.0,
            ..OpticalFlowV2Config::default()
        };
        let flow = estimate_bidirectional_optical_flow(
            &prev_luma,
            &next_luma,
            w,
            h,
            cfg.pyramid_levels,
            cfg.smoothness_alpha,
            cfg.occlusion_threshold,
        );
        assert_eq!(flow.vx.len(), w * h);
        assert!(flow.mean_magnitude_px > 0.05);
        assert!(flow.max_magnitude_px.is_finite());

        let mid = synthesize_interpolated_frame_rgba(&prev_rgba, &next_rgba, w, h, &flow, 0.5);
        assert_eq!(mid.len(), w * h * 4);
        // 中間フレームのピーク輝度が中央付近 (x=11, y=8) で高いこと
        assert!(mid[(8 * w + 11) * 4] > 140);

        let report = analyze_optical_flow_retime(&cfg, 30.0, &flow);
        assert!(report.frame_multiplier >= 4.0);
    }

    #[test]
    fn v190_icvfx_frustum_projection_and_moire_diagnosis_work() {
        let mut cfg = VirtualProdIcvfxConfig {
            enabled: true,
            ..VirtualProdIcvfxConfig::default()
        };
        let rep = compute_icvfx_frustum_projection(&cfg);
        assert!(rep.genlock_sync_ok);
        assert!(rep.inner_frustum_uv_rect[0] < rep.inner_frustum_uv_rect[2]);
        assert!(rep.inner_frustum_uv_rect[1] < rep.inner_frustum_uv_rect[3]);
        assert!(rep.led_resolution_px[0] >= 4000);

        // カメラを LED ウォールに極端に近づけるとモアレ危険度が上昇
        cfg.wall_radius_m = 2.0;
        cfg.camera_pos_m = [0.0, 1.5, 1.8];
        cfg.shutter_phase_deg = 25.0;
        let rep_close = compute_icvfx_frustum_projection(&cfg);
        assert!(rep_close.nyquist_moire_risk > rep.nyquist_moire_risk);
        assert!(!rep_close.genlock_sync_ok);
    }

    #[test]
    fn v190_procedural_foley_synthesizes_deterministic_stereo_pcm_and_markers() {
        let mut cfg = ProceduralFoleyConfig {
            enabled: true,
            ..ProceduralFoleyConfig::default()
        };
        let planned = plan_foley_cues_for_duration(&mut cfg, 4.0);
        assert!(planned >= 4);

        let (l1, r1, sum1) = synthesize_procedural_foley_stereo_pcm(&cfg, 2.0);
        let (l2, r2, sum2) = synthesize_procedural_foley_stereo_pcm(&cfg, 2.0);
        assert_eq!(l1, l2);
        assert_eq!(r1, r2);
        assert_eq!(sum1, sum2);
        assert!(sum1.peak_dbfs > -40.0);
        assert!(l1.iter().all(|s| s.is_finite()));

        let cmd = build_foley_markers_command(&cfg, FrameRate::FPS_30);
        match cmd {
            EditCommand::Batch { commands, .. } => assert_eq!(commands.len(), cfg.cues.len()),
            _ => panic!("expected Batch command"),
        }
    }

    #[test]
    fn v190_zk_provenance_merkle_proof_verifies_and_rejects_tampering() {
        let cfg = ZkProvenanceConfig {
            enabled: true,
            ..ZkProvenanceConfig::default()
        };
        let proof = build_zk_provenance_merkle_proof(&cfg, 1);
        assert!(verify_zk_provenance_proof(&proof, &proof.merkle_root_hex));

        // 改ざんされたリーフハッシュは検証失敗すること
        let mut tampered = proof.clone();
        tampered.leaf_hash_hex = sha256_hex(b"tampered-leaf");
        assert!(!verify_zk_provenance_proof(
            &tampered,
            &proof.merkle_root_hex
        ));

        let manifest = export_c2pa_compatible_manifest_json(&cfg, &proof);
        assert!(manifest.contains("ve.c2pa.no_generative_ai"));
        assert!(manifest.contains(&proof.merkle_root_hex));
        // 秘匿パラメータ本体（camera_serial=REDACTED）がマニフェストに含まれないこと
        assert!(!manifest.contains("camera_serial=REDACTED"));
    }
}

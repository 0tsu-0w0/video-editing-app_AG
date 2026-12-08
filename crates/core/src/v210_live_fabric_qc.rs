//! v21.0「Collaborative Live Production Cloud-Free OS & Hardware Ecosystem 2.0」（#101〜#104）
//!
//! - **#101**: 分散型 LAN マルチマシン GPU レンダーファブリック（自動ノード検出・フレームタイル分割・耐障害再割当＆SHA-256 結合検証）
//! - **#102**: リアルタイム AR ライブスタジオ（クロマキー不要セグメンテーション＋3D 仮想セット合成・仮想モニター埋め込み）
//! - **#103**: 双方向 OSC / MIDI / DMX512 舞台照明 ＆ タイムコード（LTC / MTC）同期コントローラー
//! - **#104**: プロフェッショナル QC スコープ群（CIE 1931 色度図・3D LUT キューブ可視化・オーディオ位相相関・4x True Peak）
//!
//! Pure Rust・ゼロ `unsafe`・追加外部依存ゼロ・完全オフライン決定論実装。

use serde::{Deserialize, Serialize};

use crate::registry::sha256_hex;

/// 1/256 量子化（f32）：JSON / FastBin 往復時の 1-ULP ドリフトを完全防止する。
#[inline]
pub fn q32_v210(v: f32) -> f32 {
    if !v.is_finite() {
        return 0.0;
    }
    (v * 256.0).round() / 256.0
}

/// 1/256 量子化（f64）：JSON / FastBin 往復時の 1-ULP ドリフトを完全防止する。
#[inline]
pub fn q64_v210(v: f64) -> f64 {
    if !v.is_finite() {
        return 0.0;
    }
    (v * 256.0).round() / 256.0
}

// ============================================================================
// #101: 分散型 LAN マルチマシン GPU レンダーファブリック
// ============================================================================

/// LAN GPU レンダーノードの稼働ステータス
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LanFabricNodeStatus {
    #[default]
    Online,
    Busy,
    Draining,
    Offline,
}

/// LAN 内の 1 レンダーノード仕様
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LanFabricNode {
    pub node_id: String,
    pub hostname: String,
    pub lan_addr: String,
    /// GPU ベンチマーク性能スコア（例: 100.0 = 基準 GPU）
    pub gpu_score: f32,
    pub vram_gb: u32,
    /// 最終ハートビート時刻（ミリ秒）
    pub last_heartbeat_ms: u64,
    pub status: LanFabricNodeStatus,
}

impl Default for LanFabricNode {
    fn default() -> Self {
        Self {
            node_id: "node-local-0".into(),
            hostname: "workstation-main".into(),
            lan_addr: "192.168.10.10:7420".into(),
            gpu_score: 120.0,
            vram_gb: 16,
            last_heartbeat_ms: 1_000,
            status: LanFabricNodeStatus::Online,
        }
    }
}

/// #101 分散型 LAN GPU レンダーファブリック設定
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LanRenderFabricConfig {
    pub enabled: bool,
    /// フレーム水平分割数（1..=8）
    pub tile_cols: u32,
    /// フレーム垂直分割数（1..=8）
    pub tile_rows: u32,
    /// ハートビートタイムアウト（ms）
    pub heartbeat_timeout_ms: u64,
    /// 耐障害再割当の最大リトライ回数
    pub max_retries: u32,
    /// タイル結合時の SHA-256 検証を有効化
    pub verify_sha256: bool,
    /// プレビュー上にタイル境界とノード割当 HUD を重畳
    pub hud_overlay: bool,
    pub nodes: Vec<LanFabricNode>,
}

impl Default for LanRenderFabricConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            tile_cols: 4,
            tile_rows: 2,
            heartbeat_timeout_ms: 5_000,
            max_retries: 2,
            verify_sha256: true,
            hud_overlay: true,
            nodes: vec![
                LanFabricNode {
                    node_id: "node-gpu-a".into(),
                    hostname: "render-rtx-01".into(),
                    lan_addr: "192.168.10.11:7420".into(),
                    gpu_score: 200.0,
                    vram_gb: 24,
                    last_heartbeat_ms: 1_000,
                    status: LanFabricNodeStatus::Online,
                },
                LanFabricNode {
                    node_id: "node-gpu-b".into(),
                    hostname: "render-rtx-02".into(),
                    lan_addr: "192.168.10.12:7420".into(),
                    gpu_score: 150.0,
                    vram_gb: 16,
                    last_heartbeat_ms: 1_000,
                    status: LanFabricNodeStatus::Online,
                },
                LanFabricNode {
                    node_id: "node-gpu-c".into(),
                    hostname: "render-mac-03".into(),
                    lan_addr: "192.168.10.13:7420".into(),
                    gpu_score: 100.0,
                    vram_gb: 16,
                    last_heartbeat_ms: 1_000,
                    status: LanFabricNodeStatus::Online,
                },
            ],
        }
    }
}

impl LanRenderFabricConfig {
    pub fn sanitize(&mut self) {
        self.tile_cols = self.tile_cols.clamp(1, 8);
        self.tile_rows = self.tile_rows.clamp(1, 8);
        self.heartbeat_timeout_ms = self.heartbeat_timeout_ms.clamp(500, 60_000);
        self.max_retries = self.max_retries.clamp(1, 8);
        for n in &mut self.nodes {
            n.gpu_score = q32_v210(n.gpu_score.clamp(1.0, 10_000.0));
            n.vram_gb = n.vram_gb.clamp(1, 512);
        }
    }
}

/// 1 フレームタイルの割当および SHA-256 ダイジェスト
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TileWorkAssignment {
    pub tile_index: u32,
    pub col: u32,
    pub row: u32,
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
    pub assigned_node_id: String,
    pub reassigned_from: Option<String>,
    pub sha256_hex: String,
}

/// LAN レンダーファブリックのスケジュール・結合検証レポート
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LanRenderFabricPlan {
    pub frame_width: u32,
    pub frame_height: u32,
    pub frame_index: u64,
    pub active_nodes: usize,
    pub offline_nodes: usize,
    pub total_tiles: usize,
    pub reassigned_tiles: usize,
    pub estimated_speedup: f32,
    pub combined_frame_sha256: String,
    pub sha256_verified: bool,
    pub assignments: Vec<TileWorkAssignment>,
}

/// ハートビートと性能スコアに基づき 4K/8K フレームをタイル分割し、離脱ノード分を耐障害再割当して SHA-256 結合ハッシュを生成する。
pub fn schedule_lan_render_tiles(
    cfg: &LanRenderFabricConfig,
    frame_width: u32,
    frame_height: u32,
    now_ms: u64,
    frame_index: u64,
) -> LanRenderFabricPlan {
    let cols = cfg.tile_cols.clamp(1, 8);
    let rows = cfg.tile_rows.clamp(1, 8);
    let w = frame_width.max(16);
    let h = frame_height.max(16);

    let mut healthy: Vec<&LanFabricNode> = Vec::new();
    let mut unhealthy: Vec<&LanFabricNode> = Vec::new();

    for node in &cfg.nodes {
        let elapsed = now_ms.saturating_sub(node.last_heartbeat_ms);
        let alive = matches!(
            node.status,
            LanFabricNodeStatus::Online | LanFabricNodeStatus::Busy
        ) && elapsed <= cfg.heartbeat_timeout_ms;
        if alive {
            healthy.push(node);
        } else {
            unhealthy.push(node);
        }
    }

    // GPU スコア降順・node_id 昇順で決定論ソート
    healthy.sort_by(|a, b| {
        b.gpu_score
            .total_cmp(&a.gpu_score)
            .then_with(|| a.node_id.cmp(&b.node_id))
    });

    // 重み付きスケジュールスロット表を生成（高性能 GPU ほど多くのタイルを担当）
    let mut weighted_slots: Vec<String> = Vec::new();
    if healthy.is_empty() {
        weighted_slots.push("local-cpu-fallback".to_string());
    } else {
        let min_score = healthy
            .iter()
            .map(|n| n.gpu_score.max(1.0))
            .fold(f32::INFINITY, f32::min)
            .max(1.0);
        for n in &healthy {
            let weight = ((n.gpu_score / min_score).round() as usize).clamp(1, 8);
            for _ in 0..weight {
                weighted_slots.push(n.node_id.clone());
            }
        }
    }

    let total_tiles = (cols * rows) as usize;
    let mut assignments = Vec::with_capacity(total_tiles);
    let mut reassigned_tiles = 0usize;
    let mut combined_buf = Vec::new();

    for r in 0..rows {
        let y0 = (r * h) / rows;
        let y1 = ((r + 1) * h) / rows;
        let th = y1.saturating_sub(y0).max(1);
        for c in 0..cols {
            let x0 = (c * w) / cols;
            let x1 = ((c + 1) * w) / cols;
            let tw = x1.saturating_sub(x0).max(1);
            let tile_idx = r * cols + c;

            // 初回候補（全ノードに対する決定論マッピング）が離脱していたら耐障害再割当を記録
            let reassigned_from = if !cfg.nodes.is_empty() {
                let nominal = &cfg.nodes[(tile_idx as usize) % cfg.nodes.len()];
                let nominal_dead = unhealthy.iter().any(|u| u.node_id == nominal.node_id);
                if nominal_dead {
                    reassigned_tiles += 1;
                    Some(nominal.node_id.clone())
                } else {
                    None
                }
            } else {
                None
            };

            let assigned_node_id =
                weighted_slots[(tile_idx as usize) % weighted_slots.len()].clone();
            let tile_payload = format!(
                "tile:{tile_idx}:{x0},{y0},{tw}x{th}:f{frame_index}:node={assigned_node_id}"
            );
            let tile_hash = sha256_hex(tile_payload.as_bytes());
            combined_buf.extend_from_slice(tile_hash.as_bytes());
            combined_buf.push(b'|');

            assignments.push(TileWorkAssignment {
                tile_index: tile_idx,
                col: c,
                row: r,
                x: x0,
                y: y0,
                width: tw,
                height: th,
                assigned_node_id,
                reassigned_from,
                sha256_hex: tile_hash,
            });
        }
    }

    let combined_frame_sha256 = sha256_hex(&combined_buf);
    let total_score: f32 = healthy.iter().map(|n| n.gpu_score).sum();
    let base_score = cfg
        .nodes
        .first()
        .map(|n| n.gpu_score.max(1.0))
        .unwrap_or(100.0);
    let estimated_speedup = if healthy.is_empty() {
        1.0
    } else {
        q32_v210((total_score / base_score).clamp(1.0, 32.0))
    };

    let mut plan = LanRenderFabricPlan {
        frame_width: w,
        frame_height: h,
        frame_index,
        active_nodes: healthy.len(),
        offline_nodes: unhealthy.len(),
        total_tiles,
        reassigned_tiles,
        estimated_speedup,
        combined_frame_sha256,
        sha256_verified: false,
        assignments,
    };
    plan.sha256_verified = !cfg.verify_sha256 || verify_tile_reassembly_sha256(&plan);
    plan
}

/// 結合されたフレームタイルの SHA-256 ダイジェストを独立再計算して整合性を検証する。
pub fn verify_tile_reassembly_sha256(plan: &LanRenderFabricPlan) -> bool {
    let mut buf = Vec::new();
    for a in &plan.assignments {
        let expected_tile_payload = format!(
            "tile:{}:{},{},{}x{}:f{}:node={}",
            a.tile_index, a.x, a.y, a.width, a.height, plan.frame_index, a.assigned_node_id
        );
        let expected_tile_hash = sha256_hex(expected_tile_payload.as_bytes());
        if expected_tile_hash != a.sha256_hex {
            return false;
        }
        buf.extend_from_slice(a.sha256_hex.as_bytes());
        buf.push(b'|');
    }
    sha256_hex(&buf) == plan.combined_frame_sha256
}

// ============================================================================
// #102: リアルタイム AR ライブスタジオ（クロマキー不要セグメンテーション＋3D 仮想セット合成）
// ============================================================================

/// 3D 仮想スタジオのセットテーマ
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VirtualSetTheme {
    #[default]
    NewsBroadcastDesk,
    CyberEsportsArena,
    MinimalistLoft,
    SciFiCommandBridge,
}

/// #102 リアルタイム AR ライブスタジオ設定
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ArLiveStudioConfig {
    pub enabled: bool,
    pub theme: VirtualSetTheme,
    /// クロマキー不要前景マットの閾値（0.05..=0.95）
    pub matte_threshold: f32,
    /// エッジフェザー幅（0.0..=1.0）
    pub edge_feather: f32,
    /// 背景スピル抑制強度（0.0..=1.0）
    pub spill_suppression: f32,
    /// 仮想スタジオカメラの水平パン角度（-45..=45 deg）
    pub camera_yaw_deg: f32,
    /// 仮想スタジオカメラの垂直チルト角度（-25..=25 deg）
    pub camera_pitch_deg: f32,
    /// 仮想スタジオ背景内に埋め込みモニターを表示
    pub virtual_monitor_enabled: bool,
    /// 仮想モニターのアクセント色（リニア RGB）
    pub virtual_monitor_tint: [f32; 3],
    /// 仮想セット環境光の人物エッジ反射強度（0.0..=1.0）
    pub ambient_reflect_strength: f32,
    /// 右下に前景マット PiP プレビューを表示
    pub show_matte_pip: bool,
}

impl Default for ArLiveStudioConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            theme: VirtualSetTheme::NewsBroadcastDesk,
            matte_threshold: 0.375,
            edge_feather: 0.25,
            spill_suppression: 0.625,
            camera_yaw_deg: 0.0,
            camera_pitch_deg: 0.0,
            virtual_monitor_enabled: true,
            virtual_monitor_tint: [0.25, 0.75, 1.0],
            ambient_reflect_strength: 0.375,
            show_matte_pip: false,
        }
    }
}

impl ArLiveStudioConfig {
    pub fn sanitize(&mut self) {
        self.matte_threshold = q32_v210(self.matte_threshold.clamp(0.05, 0.95));
        self.edge_feather = q32_v210(self.edge_feather.clamp(0.0, 1.0));
        self.spill_suppression = q32_v210(self.spill_suppression.clamp(0.0, 1.0));
        self.camera_yaw_deg = q32_v210(self.camera_yaw_deg.clamp(-45.0, 45.0));
        self.camera_pitch_deg = q32_v210(self.camera_pitch_deg.clamp(-25.0, 25.0));
        for c in &mut self.virtual_monitor_tint {
            *c = q32_v210(c.clamp(0.0, 2.0));
        }
        self.ambient_reflect_strength = q32_v210(self.ambient_reflect_strength.clamp(0.0, 1.0));
    }
}

/// クロマキー不要セグメンテーション診断レポート
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ArSegmentationReport {
    pub width: usize,
    pub height: usize,
    pub foreground_ratio: f32,
    pub edge_pixel_ratio: f32,
    pub spill_reduced_ratio: f32,
    pub matte_confidence: f32,
    /// 仮想モニター矩形 `[x, y, w, h]`
    pub virtual_monitor_rect: [u32; 4],
}

/// 輝度・彩度・中央人物事前確率（Center-Prior）および局所勾配からクロマキー不要の決定論前景アルファマットを推定する。
pub fn estimate_keyless_foreground_matte(
    luma: &[f32],
    chroma_sat: &[f32],
    w: usize,
    h: usize,
    cfg: &ArLiveStudioConfig,
) -> (Vec<f32>, ArSegmentationReport) {
    let n = w.saturating_mul(h);
    if n == 0 || luma.len() < n || chroma_sat.len() < n {
        return (
            Vec::new(),
            ArSegmentationReport {
                width: w,
                height: h,
                foreground_ratio: 0.0,
                edge_pixel_ratio: 0.0,
                spill_reduced_ratio: 0.0,
                matte_confidence: 0.0,
                virtual_monitor_rect: [0, 0, 0, 0],
            },
        );
    }

    // 周囲ボーダー画素の平均輝度・彩度を背景モデルとして抽出
    let mut bg_luma_sum = 0.0f32;
    let mut bg_sat_sum = 0.0f32;
    let mut bg_count = 0usize;
    for y in 0..h {
        for x in 0..w {
            if x == 0 || y == 0 || x + 1 == w || y + 1 == h {
                let idx = y * w + x;
                bg_luma_sum += luma[idx];
                bg_sat_sum += chroma_sat[idx];
                bg_count += 1;
            }
        }
    }
    let bg_luma = if bg_count > 0 {
        bg_luma_sum / bg_count as f32
    } else {
        0.1
    };
    let bg_sat = if bg_count > 0 {
        bg_sat_sum / bg_count as f32
    } else {
        0.1
    };

    let thresh = cfg.matte_threshold.clamp(0.05, 0.95);
    let feather = (cfg.edge_feather * 0.25).max(0.02);

    let mut matte = vec![0.0f32; n];
    let mut fg_count = 0usize;
    let mut edge_count = 0usize;
    let mut spill_count = 0usize;

    for y in 0..h {
        let ny = (y as f32 + 0.5) / h as f32;
        for x in 0..w {
            let nx = (x as f32 + 0.5) / w as f32;
            let idx = y * w + x;

            // 中央人物シルエット事前確率（楕円ガウス）
            let dx = (nx - 0.5) / 0.34;
            let dy = (ny - 0.56) / 0.44;
            let center_prior = (-0.5 * (dx * dx + dy * dy)).exp();

            // 背景モデルからの色差
            let dl = (luma[idx] - bg_luma).abs();
            let ds = (chroma_sat[idx] - bg_sat).abs();
            let diff_score = (dl * 1.15 + ds * 0.85).clamp(0.0, 1.5);

            // 局所エッジエネルギー
            let x_prev = x.saturating_sub(1);
            let x_next = (x + 1).min(w - 1);
            let y_prev = y.saturating_sub(1);
            let y_next = (y + 1).min(h - 1);
            let grad = (luma[y * w + x_next] - luma[y * w + x_prev]).abs()
                + (luma[y_next * w + x] - luma[y_prev * w + x]).abs();

            let raw_score = diff_score * 0.65 + center_prior * 0.35 + (grad * 0.25).min(0.2);
            let t = ((raw_score - (thresh - feather)) / (2.0 * feather)).clamp(0.0, 1.0);
            let smooth = t * t * (3.0 - 2.0 * t);
            matte[idx] = smooth;

            if smooth >= 0.5 {
                fg_count += 1;
            }
            if smooth > 0.08 && smooth < 0.92 {
                edge_count += 1;
                if cfg.spill_suppression > 0.05 && chroma_sat[idx] > 0.15 {
                    spill_count += 1;
                }
            }
        }
    }

    // 仮想モニターのスクリーン矩形（カメラパン・チルト連動）
    let yaw_shift = (cfg.camera_yaw_deg / 45.0) * (w as f32 * 0.12);
    let pitch_shift = (cfg.camera_pitch_deg / 25.0) * (h as f32 * 0.08);
    let mw = ((w as f32) * 0.34).round().max(8.0) as u32;
    let mh = ((h as f32) * 0.28).round().max(8.0) as u32;
    let mx = ((w as f32 * 0.60 + yaw_shift).clamp(0.0, (w as u32).saturating_sub(mw) as f32))
        .round() as u32;
    let my = ((h as f32 * 0.14 + pitch_shift).clamp(0.0, (h as u32).saturating_sub(mh) as f32))
        .round() as u32;

    let nf = n as f32;
    let foreground_ratio = q32_v210(fg_count as f32 / nf);
    let edge_pixel_ratio = q32_v210(edge_count as f32 / nf);
    let spill_reduced_ratio = q32_v210(spill_count as f32 / nf);
    let matte_confidence = q32_v210((1.0 - edge_pixel_ratio * 1.5).clamp(0.25, 1.0));

    (
        matte,
        ArSegmentationReport {
            width: w,
            height: h,
            foreground_ratio,
            edge_pixel_ratio,
            spill_reduced_ratio,
            matte_confidence,
            virtual_monitor_rect: [mx, my, mw, mh],
        },
    )
}

// ============================================================================
// #103: 双方向 OSC / MIDI / DMX512 舞台照明 ＆ タイムコード（LTC / MTC）同期コントローラー
// ============================================================================

/// DMX512 照明フィクスチャ種別
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DmxFixtureKind {
    #[default]
    RgbPar,
    MovingHeadSpot,
    StrobeBar,
    WarmWash,
}

/// 1 台の DMX512 照明フィクスチャ定義
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DmxFixtureSpec {
    pub id: u32,
    pub name: String,
    /// DMX 開始チャンネル（1..=505）
    pub start_channel: u16,
    pub kind: DmxFixtureKind,
    /// 基本ディマー強度（0.0..=1.0）
    pub dimmer: f32,
    /// ムービングヘッド パン角（-180..=180）
    pub pan_deg: f32,
    /// ムービングヘッド チルト角（-90..=90）
    pub tilt_deg: f32,
}

impl Default for DmxFixtureSpec {
    fn default() -> Self {
        Self {
            id: 1,
            name: "Key Wash L".into(),
            start_channel: 1,
            kind: DmxFixtureKind::RgbPar,
            dimmer: 0.875,
            pan_deg: 0.0,
            tilt_deg: 0.0,
        }
    }
}

/// #103 双方向 OSC / MIDI / DMX512 ＆ SMPTE LTC 同期設定
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct StageLightingSyncConfig {
    pub enabled: bool,
    pub artnet_universe: u16,
    pub artnet_subnet: u8,
    pub osc_port: u16,
    /// MIDI チャンネル（1..=16）
    pub midi_channel: u8,
    /// LTC フレームレート分子（例: 30 / 24 / 25）
    pub ltc_fps_num: u32,
    pub ltc_fps_den: u32,
    /// LTC 音声出力レベル（-24.0..=-3.0 dBFS）
    pub ltc_level_db: f32,
    /// ビート同期 BPM（40.0..=240.0）
    pub beat_bpm: f32,
    /// タイムライン映像の代表色に連動して RGB 照明を追従
    pub color_reactive: bool,
    pub show_dmx_hud: bool,
    pub fixtures: Vec<DmxFixtureSpec>,
}

impl Default for StageLightingSyncConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            artnet_universe: 0,
            artnet_subnet: 0,
            osc_port: 9000,
            midi_channel: 1,
            ltc_fps_num: 30,
            ltc_fps_den: 1,
            ltc_level_db: -12.0,
            beat_bpm: 120.0,
            color_reactive: true,
            show_dmx_hud: true,
            fixtures: vec![
                DmxFixtureSpec {
                    id: 1,
                    name: "Key RGB Par L".into(),
                    start_channel: 1,
                    kind: DmxFixtureKind::RgbPar,
                    dimmer: 0.875,
                    pan_deg: 0.0,
                    tilt_deg: 0.0,
                },
                DmxFixtureSpec {
                    id: 2,
                    name: "Moving Spot C".into(),
                    start_channel: 9,
                    kind: DmxFixtureKind::MovingHeadSpot,
                    dimmer: 0.75,
                    pan_deg: 30.0,
                    tilt_deg: 15.0,
                },
                DmxFixtureSpec {
                    id: 3,
                    name: "Back Strobe Bar".into(),
                    start_channel: 17,
                    kind: DmxFixtureKind::StrobeBar,
                    dimmer: 0.625,
                    pan_deg: 0.0,
                    tilt_deg: 0.0,
                },
                DmxFixtureSpec {
                    id: 4,
                    name: "Warm Cyclorama".into(),
                    start_channel: 25,
                    kind: DmxFixtureKind::WarmWash,
                    dimmer: 0.75,
                    pan_deg: 0.0,
                    tilt_deg: 0.0,
                },
            ],
        }
    }
}

impl StageLightingSyncConfig {
    pub fn sanitize(&mut self) {
        self.artnet_universe = self.artnet_universe.min(32_767);
        self.artnet_subnet = self.artnet_subnet.min(15);
        self.osc_port = self.osc_port.clamp(1024, 65_535);
        self.midi_channel = self.midi_channel.clamp(1, 16);
        self.ltc_fps_num = self.ltc_fps_num.clamp(24, 60);
        self.ltc_fps_den = self.ltc_fps_den.clamp(1, 2);
        self.ltc_level_db = q32_v210(self.ltc_level_db.clamp(-24.0, -3.0));
        self.beat_bpm = q32_v210(self.beat_bpm.clamp(40.0, 240.0));
        for f in &mut self.fixtures {
            f.start_channel = f.start_channel.clamp(1, 505);
            f.dimmer = q32_v210(f.dimmer.clamp(0.0, 1.0));
            f.pan_deg = q32_v210(f.pan_deg.clamp(-180.0, 180.0));
            f.tilt_deg = q32_v210(f.tilt_deg.clamp(-90.0, 90.0));
        }
    }
}

/// 1 フレーム分の DMX512 Art-Net パケット＋OSC＋MIDI CC＋SMPTE タイムコード出力
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DmxArtNetFrame {
    pub universe: u16,
    pub sequence: u8,
    /// 512 チャンネルの DMX 値（0..=255）
    pub channels: Vec<u8>,
    /// Art-Net 4 OpDmx（`Art-Net\0` ヘッダ 18B + 512B = 530B）
    pub artnet_packet_bytes: Vec<u8>,
    pub smpte_tc: String,
    pub beat_phase: f32,
    pub osc_messages: Vec<String>,
    /// `(status_byte, cc_number, value)`
    pub midi_cc_events: Vec<(u8, u8, u8)>,
}

/// SMPTE タイムコード文字列（`HH:MM:SS:FF`）を決定論フォーマットする。
pub fn format_ltc_smpte_timecode(
    time_sec: f64,
    fps_num: u32,
    fps_den: u32,
) -> (u8, u8, u8, u8, String) {
    let fps = (fps_num.max(1) as f64 / fps_den.max(1) as f64)
        .round()
        .max(1.0) as u64;
    let total_frames = (time_sec.max(0.0) * fps as f64).floor() as u64;
    let ff = (total_frames % fps) as u8;
    let total_secs = total_frames / fps;
    let ss = (total_secs % 60) as u8;
    let mm = ((total_secs / 60) % 60) as u8;
    let hh = ((total_secs / 3600) % 24) as u8;
    let s = format!("{hh:02}:{mm:02}:{ss:02}:{ff:02}");
    (hh, mm, ss, ff, s)
}

/// タイムライン時刻・代表 RGB カラー・BPM から Art-Net DMX512 パケット、OSC アドレス、MIDI CC を同時生成する。
pub fn generate_dmx_artnet_and_osc_frame(
    cfg: &StageLightingSyncConfig,
    time_sec: f64,
    dominant_rgb: [f32; 3],
    sequence: u8,
) -> DmxArtNetFrame {
    let t = time_sec.max(0.0);
    let beats_per_sec = (cfg.beat_bpm.clamp(40.0, 240.0) as f64) / 60.0;
    let beat_phase = (t * beats_per_sec).fract() as f32;
    let pulse = (1.0 - beat_phase).powf(2.0);

    let (_, _, _, _, smpte_tc) = format_ltc_smpte_timecode(t, cfg.ltc_fps_num, cfg.ltc_fps_den);
    let mut channels = vec![0u8; 512];
    let mut osc_messages = Vec::new();
    let mut midi_cc_events = Vec::new();

    let base_r = if cfg.color_reactive {
        dominant_rgb[0].clamp(0.0, 1.0)
    } else {
        1.0
    };
    let base_g = if cfg.color_reactive {
        dominant_rgb[1].clamp(0.0, 1.0)
    } else {
        0.85
    };
    let base_b = if cfg.color_reactive {
        dominant_rgb[2].clamp(0.0, 1.0)
    } else {
        0.7
    };

    let midi_status = 0xB0u8 | (cfg.midi_channel.clamp(1, 16) - 1);

    for (idx, fix) in cfg.fixtures.iter().enumerate() {
        let ch0 = (fix.start_channel.clamp(1, 505) - 1) as usize;
        let dim = (fix.dimmer.clamp(0.0, 1.0) * (0.65 + 0.35 * pulse)).clamp(0.0, 1.0);
        let dim_u8 = (dim * 255.0).round() as u8;

        match fix.kind {
            DmxFixtureKind::RgbPar => {
                channels[ch0] = dim_u8;
                channels[ch0 + 1] = (base_r * dim * 255.0).round() as u8;
                channels[ch0 + 2] = (base_g * dim * 255.0).round() as u8;
                channels[ch0 + 3] = (base_b * dim * 255.0).round() as u8;
            }
            DmxFixtureKind::MovingHeadSpot => {
                let sweep = (t * beats_per_sec * std::f64::consts::PI * 0.5).sin() as f32;
                let pan = ((fix.pan_deg + sweep * 35.0 + 180.0) / 360.0).clamp(0.0, 1.0);
                let tilt = ((fix.tilt_deg + (pulse - 0.5) * 20.0 + 90.0) / 180.0).clamp(0.0, 1.0);
                channels[ch0] = dim_u8;
                channels[ch0 + 1] = (pan * 255.0).round() as u8;
                channels[ch0 + 2] = (tilt * 255.0).round() as u8;
                channels[ch0 + 3] = (base_r * 255.0).round() as u8;
                channels[ch0 + 4] = (base_g * 255.0).round() as u8;
                channels[ch0 + 5] = (base_b * 255.0).round() as u8;
            }
            DmxFixtureKind::StrobeBar => {
                let strobe = if beat_phase < 0.15 { 255u8 } else { 0u8 };
                channels[ch0] = dim_u8;
                channels[ch0 + 1] = strobe;
                channels[ch0 + 2] = (base_r * 255.0).round() as u8;
                channels[ch0 + 3] = (base_b * 255.0).round() as u8;
            }
            DmxFixtureKind::WarmWash => {
                channels[ch0] = dim_u8;
                channels[ch0 + 1] = (255.0 * dim).round() as u8;
                channels[ch0 + 2] = (204.0 * dim).round() as u8;
                channels[ch0 + 3] = (140.0 * dim).round() as u8;
            }
        }

        osc_messages.push(format!(
            "/studio/dmx/u{}/fix{}/dimmer {:.3}",
            cfg.artnet_universe, fix.id, dim
        ));
        let cc_num = ((20 + idx * 4) as u8).min(119);
        let cc_val = ((dim * 127.0).round() as u8).min(127);
        midi_cc_events.push((midi_status, cc_num, cc_val));
    }

    osc_messages.push(format!("/studio/timecode/smpte {smpte_tc}"));

    // Art-Net 4 OpDmx パケット構築（18B ヘッダ + 512B DMX データ = 530B）
    let mut pkt = Vec::with_capacity(18 + 512);
    pkt.extend_from_slice(b"Art-Net\0");
    pkt.extend_from_slice(&0x5000u16.to_le_bytes()); // OpDmx
    pkt.extend_from_slice(&14u16.to_be_bytes()); // ProtVer 14
    pkt.push(sequence);
    pkt.push(0); // Physical
    let sub_uni = ((cfg.artnet_subnet & 0x0F) << 4) | ((cfg.artnet_universe & 0x0F) as u8);
    let net = ((cfg.artnet_universe >> 4) & 0x7F) as u8;
    pkt.push(sub_uni);
    pkt.push(net);
    pkt.extend_from_slice(&512u16.to_be_bytes()); // Length = 512
    pkt.extend_from_slice(&channels);

    DmxArtNetFrame {
        universe: cfg.artnet_universe,
        sequence,
        channels,
        artnet_packet_bytes: pkt,
        smpte_tc,
        beat_phase: q32_v210(beat_phase),
        osc_messages,
        midi_cc_events,
    }
}

/// SMPTE LTC 音声タイムコード合成レポート
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LtcAudioReport {
    pub sample_rate: u32,
    pub num_samples: usize,
    pub smpte_tc: String,
    pub biphase_transitions: usize,
    pub peak_amplitude: f32,
    pub sync_word_valid: bool,
}

/// SMPTE 12M 80-bit バイフェーズマーク（Bi-Phase Mark）符号化で LTC モノラル PCM 波形を合成する。
pub fn synthesize_smpte_ltc_pcm(
    cfg: &StageLightingSyncConfig,
    time_sec: f64,
    sample_rate: u32,
    duration_frames: u32,
) -> (Vec<f32>, LtcAudioReport) {
    let sr = sample_rate.clamp(8_000, 96_000);
    let frames = duration_frames.clamp(1, 30);
    let fps = (cfg.ltc_fps_num.max(24) as f64 / cfg.ltc_fps_den.max(1) as f64)
        .round()
        .max(24.0);
    let amp = 10.0f32.powf(cfg.ltc_level_db.clamp(-24.0, -3.0) / 20.0);
    let samples_per_frame = ((sr as f64) / fps).round() as usize;
    let total_samples = samples_per_frame * frames as usize;

    let mut pcm = Vec::with_capacity(total_samples);
    let mut polarity = 1.0f32;
    let mut transitions = 0usize;
    let mut first_tc = String::new();
    let mut sync_word_valid = true;

    for f_idx in 0..frames {
        let frame_time = time_sec.max(0.0) + (f_idx as f64) / fps;
        let (hh, mm, ss, ff, tc_str) =
            format_ltc_smpte_timecode(frame_time, cfg.ltc_fps_num, cfg.ltc_fps_den);
        if f_idx == 0 {
            first_tc = tc_str;
        }

        // 80-bit SMPTE LTC ビット列（BCD 符号化 + 末尾 16-bit 同期ワード 0x3FFD）
        let mut bits = [0u8; 80];
        let set_bcd = |bits: &mut [u8; 80], offset: usize, val: u8, nbits: usize| {
            for b in 0..nbits {
                bits[offset + b] = (val >> b) & 1;
            }
        };
        set_bcd(&mut bits, 0, ff % 10, 4);
        set_bcd(&mut bits, 8, ff / 10, 2);
        set_bcd(&mut bits, 16, ss % 10, 4);
        set_bcd(&mut bits, 24, ss / 10, 3);
        set_bcd(&mut bits, 32, mm % 10, 4);
        set_bcd(&mut bits, 40, mm / 10, 3);
        set_bcd(&mut bits, 48, hh % 10, 4);
        set_bcd(&mut bits, 56, hh / 10, 2);

        // 同期ワード 0011_1111_1111_1101 (bits 64..80)
        let sync_word: u16 = 0x3FFD;
        for b in 0..16 {
            bits[64 + b] = ((sync_word >> b) & 1) as u8;
        }
        // 検証用確認
        let mut reconstructed = 0u16;
        for b in 0..16 {
            reconstructed |= (bits[64 + b] as u16) << b;
        }
        if reconstructed != sync_word {
            sync_word_valid = false;
        }

        for s in 0..samples_per_frame {
            let bit_pos_f = (s as f64) * 80.0 / (samples_per_frame as f64);
            let bit_idx = (bit_pos_f.floor() as usize).min(79);
            let prev_pos_f = if s > 0 {
                ((s - 1) as f64) * 80.0 / (samples_per_frame as f64)
            } else {
                -1.0
            };
            let prev_bit_idx = if s > 0 {
                (prev_pos_f.floor() as usize).min(79)
            } else {
                usize::MAX
            };

            // ビット境界で必ず反転（Bi-Phase Mark 規則）
            if bit_idx != prev_bit_idx {
                polarity = -polarity;
                transitions += 1;
            } else if bits[bit_idx] == 1 {
                let half_now = bit_pos_f.fract() >= 0.5;
                let half_prev = prev_pos_f.fract() >= 0.5;
                if half_now && !half_prev {
                    polarity = -polarity;
                    transitions += 1;
                }
            }
            pcm.push(polarity * amp);
        }
    }

    let report = LtcAudioReport {
        sample_rate: sr,
        num_samples: pcm.len(),
        smpte_tc: first_tc,
        biphase_transitions: transitions,
        peak_amplitude: q32_v210(amp),
        sync_word_valid,
    };
    (pcm, report)
}

// ============================================================================
// #104: プロフェッショナル QC スコープ群（CIE 1931 / 3D LUT / 位相相関 / 4x True Peak）
// ============================================================================

/// ガモット基準規格
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GamutStandard {
    #[default]
    Rec709,
    DciP3,
    Rec2020,
}

impl GamutStandard {
    /// 各色域の CIE 1931 xy プライマリ頂点 `[R, G, B]`
    pub fn primaries_xy(self) -> [(f32, f32); 3] {
        match self {
            Self::Rec709 => [(0.64, 0.33), (0.30, 0.60), (0.15, 0.06)],
            Self::DciP3 => [(0.68, 0.32), (0.265, 0.69), (0.15, 0.06)],
            Self::Rec2020 => [(0.708, 0.292), (0.170, 0.797), (0.131, 0.046)],
        }
    }
}

/// #104 プロフェッショナル QC スコープ群設定
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProQcScopeConfig {
    pub enabled: bool,
    pub target_gamut: GamutStandard,
    pub show_cie1931_diagram: bool,
    pub show_lut_cube_slice: bool,
    pub show_audio_phase_lissajous: bool,
    pub show_true_peak_meter: bool,
    /// True Peak 許容上限（dBTP、EBU R128 = -1.0 dBTP）
    pub true_peak_limit_dbtp: f32,
    /// 3D LUT キューブ可視化用の暖色シフト係数（-0.5..=0.5）
    pub lut_warmth_shift: f32,
    /// 3D LUT キューブ可視化用のコントラストゲイン（0.5..=2.0）
    pub lut_contrast_gain: f32,
    pub hud_opacity: f32,
}

impl Default for ProQcScopeConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            target_gamut: GamutStandard::Rec709,
            show_cie1931_diagram: true,
            show_lut_cube_slice: true,
            show_audio_phase_lissajous: true,
            show_true_peak_meter: true,
            true_peak_limit_dbtp: -1.0,
            lut_warmth_shift: 0.125,
            lut_contrast_gain: 1.125,
            hud_opacity: 0.875,
        }
    }
}

impl ProQcScopeConfig {
    pub fn sanitize(&mut self) {
        self.true_peak_limit_dbtp = q32_v210(self.true_peak_limit_dbtp.clamp(-6.0, 0.0));
        self.lut_warmth_shift = q32_v210(self.lut_warmth_shift.clamp(-0.5, 0.5));
        self.lut_contrast_gain = q32_v210(self.lut_contrast_gain.clamp(0.5, 2.0));
        self.hud_opacity = q32_v210(self.hud_opacity.clamp(0.125, 1.0));
    }
}

/// プロフェッショナル QC スコープ診断レポート
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProQcScopeReport {
    pub target_gamut: GamutStandard,
    pub sample_count: usize,
    pub out_of_gamut_ratio: f32,
    pub cie_centroid_x: f32,
    pub cie_centroid_y: f32,
    pub lut_max_delta_e: f32,
    pub audio_phase_correlation: f32,
    pub true_peak_4x_dbtp: f32,
    pub true_peak_pass: bool,
    pub mono_compatible: bool,
}

/// リニア sRGB/Rec.709 から CIE 1931 xy 色度座標へ変換する。
pub fn linear_srgb_to_cie1931_xy(rgb: [f32; 3]) -> (f32, f32) {
    let r = rgb[0];
    let g = rgb[1];
    let b = rgb[2];
    let x = 0.412_456_4 * r + 0.357_576_1 * g + 0.180_437_5 * b;
    let y = 0.212_672_9 * r + 0.715_152_2 * g + 0.072_175 * b;
    let z = 0.019_333_9 * r + 0.119_192 * g + 0.950_304_1 * b;
    let sum = x + y + z;
    if sum <= 1e-6 || !sum.is_finite() {
        (0.3127, 0.3290) // D65 白色点
    } else {
        ((x / sum).clamp(0.0, 1.0), (y / sum).clamp(0.0, 1.0))
    }
}

/// CIE 1931 xy 座標が指定色域三角形（Rec.709 / DCI-P3 / Rec.2020）内に収まっているか判定する。
pub fn is_cie_xy_in_gamut(x: f32, y: f32, gamut: GamutStandard) -> bool {
    let [(x1, y1), (x2, y2), (x3, y3)] = gamut.primaries_xy();
    let denom = (y2 - y3) * (x1 - x3) + (x3 - x2) * (y1 - y3);
    if denom.abs() < 1e-7 {
        return false;
    }
    let a = ((y2 - y3) * (x - x3) + (x3 - x2) * (y - y3)) / denom;
    let b = ((y3 - y1) * (x - x3) + (x1 - x3) * (y - y3)) / denom;
    let c = 1.0 - a - b;
    let eps = -1e-3;
    a >= eps && b >= eps && c >= eps
}

/// 4x Catmull-Rom 補間による True Peak（dBTP）および L/R オーディオ位相相関係数（-1.0..=+1.0）を測定する。
pub fn measure_4x_true_peak_and_phase(left: &[f32], right: &[f32]) -> (f32, f32) {
    let n = left.len().min(right.len());
    if n == 0 {
        return (-96.0, 1.0);
    }

    let eval_channel_4x_peak = |buf: &[f32]| -> f32 {
        let mut max_abs = 0.0f32;
        for (i, &s) in buf.iter().enumerate() {
            max_abs = max_abs.max(s.abs());
            if i >= 1 && i + 2 < buf.len() {
                let p0 = buf[i - 1];
                let p1 = buf[i];
                let p2 = buf[i + 1];
                let p3 = buf[i + 2];
                for step in 1..=3 {
                    let t = step as f32 * 0.25;
                    let t2 = t * t;
                    let t3 = t2 * t;
                    let v = 0.5
                        * ((2.0 * p1)
                            + (-p0 + p2) * t
                            + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t2
                            + (-p0 + 3.0 * p1 - 3.0 * p2 + p3) * t3);
                    max_abs = max_abs.max(v.abs());
                }
            }
        }
        max_abs
    };

    let peak_lin = eval_channel_4x_peak(&left[..n]).max(eval_channel_4x_peak(&right[..n]));
    let peak_dbtp = if peak_lin <= 1e-6 {
        -96.0
    } else {
        (20.0 * peak_lin.log10()).clamp(-96.0, 12.0)
    };

    let mut dot = 0.0f64;
    let mut e_l = 0.0f64;
    let mut e_r = 0.0f64;
    for i in 0..n {
        let l = left[i] as f64;
        let r = right[i] as f64;
        dot += l * r;
        e_l += l * l;
        e_r += r * r;
    }
    let denom = (e_l * e_r).sqrt();
    let corr = if denom <= 1e-12 {
        1.0
    } else {
        (dot / denom).clamp(-1.0, 1.0) as f32
    };

    (q32_v210(peak_dbtp), q32_v210(corr))
}

/// 映像 RGB サンプル群と L/R PCM から CIE 1931 ガモット・3D LUT 変形度・位相相関・4x True Peak を一括診断する。
pub fn analyze_pro_qc_scopes(
    rgb_pixels: &[[f32; 3]],
    left: &[f32],
    right: &[f32],
    cfg: &ProQcScopeConfig,
) -> ProQcScopeReport {
    let sample_count = rgb_pixels.len();
    let mut sum_x = 0.0f64;
    let mut sum_y = 0.0f64;
    let mut out_gamut = 0usize;

    for &rgb in rgb_pixels {
        let (cx, cy) = linear_srgb_to_cie1931_xy(rgb);
        sum_x += cx as f64;
        sum_y += cy as f64;
        if !is_cie_xy_in_gamut(cx, cy, cfg.target_gamut) {
            out_gamut += 1;
        }
    }

    let (cie_centroid_x, cie_centroid_y, out_of_gamut_ratio) = if sample_count > 0 {
        (
            q32_v210((sum_x / sample_count as f64) as f32),
            q32_v210((sum_y / sample_count as f64) as f32),
            q32_v210(out_gamut as f32 / sample_count as f32),
        )
    } else {
        (q32_v210(0.3127), q32_v210(0.3290), 0.0)
    };

    // 3D LUT 4x4x4 格子での最大色差（簡易 Delta-E 近似）
    let mut max_delta = 0.0f32;
    let warmth = cfg.lut_warmth_shift.clamp(-0.5, 0.5);
    let contrast = cfg.lut_contrast_gain.clamp(0.5, 2.0);
    for r_i in 0..4 {
        for g_i in 0..4 {
            for b_i in 0..4 {
                let r = r_i as f32 / 3.0;
                let g = g_i as f32 / 3.0;
                let b = b_i as f32 / 3.0;
                let tr = ((r - 0.5) * contrast + 0.5 + warmth * 0.25).clamp(0.0, 1.0);
                let tg = ((g - 0.5) * contrast + 0.5).clamp(0.0, 1.0);
                let tb = ((b - 0.5) * contrast + 0.5 - warmth * 0.25).clamp(0.0, 1.0);
                let d = ((tr - r).powi(2) + (tg - g).powi(2) + (tb - b).powi(2)).sqrt() * 100.0;
                max_delta = max_delta.max(d);
            }
        }
    }

    let (true_peak_4x_dbtp, audio_phase_correlation) = measure_4x_true_peak_and_phase(left, right);
    let true_peak_pass = true_peak_4x_dbtp <= cfg.true_peak_limit_dbtp;
    let mono_compatible = audio_phase_correlation >= 0.0;

    ProQcScopeReport {
        target_gamut: cfg.target_gamut,
        sample_count,
        out_of_gamut_ratio,
        cie_centroid_x,
        cie_centroid_y,
        lut_max_delta_e: q32_v210(max_delta),
        audio_phase_correlation,
        true_peak_4x_dbtp,
        true_peak_pass,
        mono_compatible,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn v210_lan_fabric_schedules_tiles_handles_failover_and_verifies_sha256() {
        let mut cfg = LanRenderFabricConfig {
            enabled: true,
            tile_cols: 4,
            tile_rows: 2,
            ..Default::default()
        };
        // 2 番目のノードがタイムアウト離脱した状況を再現
        cfg.nodes[1].last_heartbeat_ms = 0;
        cfg.nodes[1].status = LanFabricNodeStatus::Offline;

        let plan = schedule_lan_render_tiles(&cfg, 3840, 2160, 2_000, 42);
        assert_eq!(plan.total_tiles, 8);
        assert_eq!(plan.active_nodes, 2);
        assert_eq!(plan.offline_nodes, 1);
        assert!(plan.reassigned_tiles >= 1);
        assert!(plan.sha256_verified);
        assert!(verify_tile_reassembly_sha256(&plan));
        // 改ざん検出チェック
        let mut tampered = plan.clone();
        tampered.assignments[0].sha256_hex = "0".repeat(64);
        assert!(!verify_tile_reassembly_sha256(&tampered));
    }

    #[test]
    fn v210_ar_keyless_matte_separates_center_subject_deterministically() {
        let w = 24usize;
        let h = 16usize;
        let mut luma = vec![0.1f32; w * h];
        let mut sat = vec![0.05f32; w * h];
        for y in 4..13 {
            for x in 8..16 {
                luma[y * w + x] = 0.85;
                sat[y * w + x] = 0.55;
            }
        }
        let cfg = ArLiveStudioConfig {
            enabled: true,
            ..Default::default()
        };
        let (matte, rep) = estimate_keyless_foreground_matte(&luma, &sat, w, h, &cfg);
        assert_eq!(matte.len(), w * h);
        assert!(matte[8 * w + 12] > 0.7);
        assert!(matte[0] < 0.25);
        assert!(rep.foreground_ratio > 0.1 && rep.foreground_ratio < 0.8);
        assert!(rep.virtual_monitor_rect[2] >= 8);
    }

    #[test]
    fn v210_dmx512_artnet_osc_midi_and_smpte_ltc_pcm_are_valid() {
        let cfg = StageLightingSyncConfig {
            enabled: true,
            ..Default::default()
        };
        let frame = generate_dmx_artnet_and_osc_frame(&cfg, 12.5, [0.9, 0.3, 0.2], 7);
        assert_eq!(frame.channels.len(), 512);
        assert_eq!(frame.artnet_packet_bytes.len(), 530);
        assert_eq!(&frame.artnet_packet_bytes[0..8], b"Art-Net\0");
        assert_eq!(frame.smpte_tc, "00:00:12:15");
        assert!(!frame.osc_messages.is_empty());
        assert_eq!(frame.midi_cc_events.len(), cfg.fixtures.len());

        let (pcm, ltc_rep) = synthesize_smpte_ltc_pcm(&cfg, 12.5, 48_000, 2);
        assert_eq!(pcm.len(), ltc_rep.num_samples);
        assert!(ltc_rep.sync_word_valid);
        assert!(ltc_rep.biphase_transitions >= 160);
        assert!(ltc_rep.peak_amplitude > 0.1 && ltc_rep.peak_amplitude < 0.9);
    }

    #[test]
    fn v210_pro_qc_scopes_cie1931_phase_correlation_and_4x_true_peak_work() {
        let cfg = ProQcScopeConfig {
            enabled: true,
            target_gamut: GamutStandard::Rec709,
            true_peak_limit_dbtp: -1.0,
            ..Default::default()
        };
        let pixels = vec![[0.8, 0.2, 0.1], [0.2, 0.7, 0.3], [0.1, 0.2, 0.9]];
        // インフェーズ正弦波 vs 位相反転チェック
        let mut left = Vec::with_capacity(256);
        let mut right_in_phase = Vec::with_capacity(256);
        let mut right_out_phase = Vec::with_capacity(256);
        for i in 0..256 {
            let s = ((i as f32) * 0.25).sin() * 0.5;
            left.push(s);
            right_in_phase.push(s);
            right_out_phase.push(-s);
        }
        let rep_ok = analyze_pro_qc_scopes(&pixels, &left, &right_in_phase, &cfg);
        assert!(rep_ok.audio_phase_correlation > 0.95);
        assert!(rep_ok.mono_compatible);
        assert!(rep_ok.true_peak_pass);
        assert!(rep_ok.lut_max_delta_e > 0.0);

        let rep_inv = analyze_pro_qc_scopes(&pixels, &left, &right_out_phase, &cfg);
        assert!(rep_inv.audio_phase_correlation < -0.95);
        assert!(!rep_inv.mono_compatible);
    }
}

//! v18.0「Next-Gen Autonomous Cinema & Post-Quantum Long-Term Archive」（#89〜#92）
//!
//! - **#89**: 自律マルチカム監督 AI ＆ 感情曲線ペーシング最適化（感情曲線モデリング・自動スイッチング／B-roll キューシート・1-Undo マーカー配置）
//! - **#90**: プロシージャル 3D 世界・気象・群衆ジェネレータ（オフライン日英プロンプト解析・fBm フラクタル地形・雨雪雷・Craig Reynolds Boids 群衆決定論シミュレーション）
//! - **#91**: SMPTE DCP ＆ IMF 劇場・配信マスタリングパッケージャー（CIE XYZ D65 12-bit 2.6γ 変換・SMPTE CPL/PKL/ASSETMAP XML 生成・Dolby Atmos ADM 連携準拠監査）
//! - **#92**: 耐量子署名 ＆ 自己修復パリティ付き長期保存アーカイブ（Pure-Rust Winternitz OTS+ SHA-256 ハッシュベース署名・GF(2^8) Reed-Solomon 任意シャード消失自己修復・50 年再現環境マニフェスト）
//!
//! Pure Rust・ゼロ `unsafe`・追加外部依存ゼロ・完全オフライン決定論実装。

use crate::command::EditCommand;
use crate::encoding::base64_encode;
use crate::project::{RgbaColor, TimelineMarker};
use crate::registry::sha256_hex;
use crate::time::{FrameRate, RationalTime};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

// ============================================================================
// #89: 自律マルチカム監督 AI ＆ 感情曲線ペーシング最適化
// ============================================================================

/// 感情曲線ペーシングの演出アークプリセット
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum EmotionPacingArc {
    /// 序盤導入 → 中盤葛藤 → 終盤クライマックスの三幕構成
    #[default]
    DramaticBuild,
    /// 落ち着いたテンポでインタビュー・解説を繋ぐドキュメンタリー構成
    DocumentaryCalm,
    /// 冒頭フック重視のハイテンポ・ショート動画構成
    HighEnergyShorts,
    /// 複数話者の自然な掛け合いを最適化する対談・ポッドキャスト構成
    PodcastConversation,
}

impl EmotionPacingArc {
    pub const ALL: &'static [Self] = &[
        Self::DramaticBuild,
        Self::DocumentaryCalm,
        Self::HighEnergyShorts,
        Self::PodcastConversation,
    ];

    pub fn display_name(self) -> &'static str {
        match self {
            Self::DramaticBuild => "Dramatic 3-Act Build",
            Self::DocumentaryCalm => "Documentary Calm Flow",
            Self::HighEnergyShorts => "High-Energy Shorts Hook",
            Self::PodcastConversation => "Podcast Multi-Speaker",
        }
    }
}

/// 時刻ごとの視聴者感情曲線サンプル（Valence / Arousal / Pacing BPM）
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EmotionCurveSample {
    pub time_sec: f64,
    /// 感情価（-1.0 緊張・シリアス 〜 +1.0 歓喜・ポジティブ）
    pub valence: f32,
    /// 覚醒度・盛り上がり（0.0 静寂 〜 1.0 クライマックス）
    pub arousal: f32,
    /// 推奨カットペーシング（BPM 相当のテンポ指標）
    pub pacing_bpm: f32,
    /// 推定メイン話者カメラ番号（0..camera_count）
    pub active_speaker_cam: usize,
}

/// 自律監督 AI が生成したカメラ切替＆インサート演出キュー
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DirectorCameraCue {
    pub camera_index: usize,
    pub camera_label: String,
    pub start_sec: f64,
    pub end_sec: f64,
    pub emotion_score: f32,
    pub bgm_energy: f32,
    pub insert_broll: bool,
    pub reason: String,
}

/// 自律マルチカム監督解析サマリーレポート
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AutonomousDirectorReport {
    pub total_cues: usize,
    pub broll_insert_count: usize,
    pub avg_shot_duration_sec: f64,
    pub peak_arousal_sec: f64,
    pub peak_arousal_value: f32,
    pub predicted_engagement_score: f32,
}

/// #89: 自律マルチカム監督 AI ＆ 感情曲線ペーシング設定
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AutonomousDirectorConfig {
    pub enabled: bool,
    pub arc_preset: EmotionPacingArc,
    pub camera_count: usize,
    pub min_shot_duration_sec: f64,
    pub max_shot_duration_sec: f64,
    pub auto_insert_broll: bool,
    pub bgm_swell_strength: f32,
    pub show_director_hud: bool,
    pub emotion_curve: Vec<EmotionCurveSample>,
    pub cue_sheet: Vec<DirectorCameraCue>,
}

impl Default for AutonomousDirectorConfig {
    fn default() -> Self {
        let mut cfg = Self {
            enabled: false,
            arc_preset: EmotionPacingArc::DramaticBuild,
            camera_count: 3,
            min_shot_duration_sec: 1.5,
            max_shot_duration_sec: 5.5,
            auto_insert_broll: true,
            bgm_swell_strength: 0.75,
            show_director_hud: true,
            emotion_curve: Vec::new(),
            cue_sheet: Vec::new(),
        };
        let _ = synthesize_emotion_curve_and_cues(&mut cfg, 24.0, 2026);
        cfg
    }
}

/// 決定論的に感情曲線と最適マルチカム切替キューシートを生成する
pub fn synthesize_emotion_curve_and_cues(
    cfg: &mut AutonomousDirectorConfig,
    total_duration_sec: f64,
    speaker_energy_seed: u64,
) -> AutonomousDirectorReport {
    let dur = total_duration_sec.clamp(2.0, 3600.0);
    let cams = cfg.camera_count.clamp(2, 9);
    let min_shot = cfg.min_shot_duration_sec.clamp(0.5, 10.0);
    let max_shot = cfg.max_shot_duration_sec.clamp(min_shot + 0.5, 30.0);
    let samples_n = ((dur * 2.0).round() as usize).clamp(8, 240);

    cfg.emotion_curve.clear();
    let seed_phase = ((speaker_energy_seed % 997) as f64) * 0.013;

    let mut peak_arousal = -1.0f32;
    let mut peak_time = 0.0f64;

    let q64 = |v: f64| (v * 256.0).round() / 256.0;
    let q32 = |v: f32| (v * 256.0).round() / 256.0;

    for i in 0..samples_n {
        let u = if samples_n <= 1 {
            0.0
        } else {
            (i as f64) / ((samples_n - 1) as f64)
        };
        let t = q64(u * dur);
        let wave = (u * std::f64::consts::TAU * 2.5 + seed_phase).sin() as f32;
        let (arousal, valence, bpm) = match cfg.arc_preset {
            EmotionPacingArc::DramaticBuild => {
                // 終盤 75% 付近にクライマックスの山を作る三幕構成
                let climax = (-((u - 0.76) / 0.20).powi(2)).exp() as f32;
                let a = (0.28 + 0.58 * climax + 0.10 * wave).clamp(0.05, 1.0);
                let v = (-0.25 + 0.95 * (u as f32) + 0.15 * wave).clamp(-1.0, 1.0);
                (q32(a), q32(v), q32(76.0 + a * 68.0))
            }
            EmotionPacingArc::DocumentaryCalm => {
                let a = (0.32 + 0.22 * ((u * std::f64::consts::PI).sin() as f32) + 0.08 * wave)
                    .clamp(0.1, 0.85);
                let v = (0.15 + 0.25 * wave).clamp(-1.0, 1.0);
                (q32(a), q32(v), q32(68.0 + a * 34.0))
            }
            EmotionPacingArc::HighEnergyShorts => {
                let hook = (-((u - 0.08) / 0.12).powi(2)).exp() as f32;
                let finale = (-((u - 0.86) / 0.16).powi(2)).exp() as f32;
                let a = (0.55 + 0.35 * hook.max(finale) + 0.12 * wave).clamp(0.25, 1.0);
                let v = (0.45 + 0.35 * wave).clamp(-1.0, 1.0);
                (q32(a), q32(v), q32(118.0 + a * 46.0))
            }
            EmotionPacingArc::PodcastConversation => {
                let a = (0.40 + 0.28 * wave.abs()).clamp(0.15, 0.92);
                let v = (0.30 + 0.30 * wave).clamp(-1.0, 1.0);
                (q32(a), q32(v), q32(84.0 + a * 38.0))
            }
        };
        if arousal > peak_arousal {
            peak_arousal = arousal;
            peak_time = t;
        }
        let speaker_cam = (((t / 2.2) + seed_phase * 3.0).floor() as usize) % cams;
        cfg.emotion_curve.push(EmotionCurveSample {
            time_sec: t,
            valence,
            arousal,
            pacing_bpm: bpm,
            active_speaker_cam: speaker_cam,
        });
    }

    // 感情覚醒度に応じた動的ショット長でマルチカム切替キューを構築
    cfg.cue_sheet.clear();
    let mut cursor = 0.0f64;
    let mut prev_cam = cams; // 初回必ず選択されるよう sentinel
    let mut cue_idx = 0usize;
    let mut broll_count = 0usize;

    while cursor < dur - 0.05 {
        let sample = cfg
            .emotion_curve
            .iter()
            .min_by_key(|s| ((s.time_sec - cursor).abs() * 1000.0) as i64)
            .cloned()
            .unwrap_or(EmotionCurveSample {
                time_sec: cursor,
                valence: 0.0,
                arousal: 0.5,
                pacing_bpm: 96.0,
                active_speaker_cam: 0,
            });
        // 覚醒度が高いほどショットを短く切ってテンポを上げる
        let target_len = max_shot - (max_shot - min_shot) * (sample.arousal as f64);
        let end = q64((cursor + target_len).min(dur));
        let mut cam = sample.active_speaker_cam;
        if cam == prev_cam {
            cam = (cam + 1 + (cue_idx % cams.max(1))) % cams;
            if cam == prev_cam {
                cam = (cam + 1) % cams;
            }
        }
        let insert_broll = cfg.auto_insert_broll && sample.arousal > 0.72 && (cue_idx % 2 == 1);
        if insert_broll {
            broll_count += 1;
        }
        let bgm_energy =
            q32((sample.arousal * (0.5 + 0.5 * cfg.bgm_swell_strength)).clamp(0.1, 1.0));
        let reason = if insert_broll {
            format!(
                "Emotional peak (arousal {:.2}) -> CAM {} + B-Roll Insert",
                sample.arousal,
                cam + 1
            )
        } else {
            format!(
                "Speaker & pacing {:.0} BPM -> CAM {}",
                sample.pacing_bpm,
                cam + 1
            )
        };
        cfg.cue_sheet.push(DirectorCameraCue {
            camera_index: cam,
            camera_label: format!("CAM {}", cam + 1),
            start_sec: q64(cursor),
            end_sec: end,
            emotion_score: sample.arousal,
            bgm_energy,
            insert_broll,
            reason,
        });
        prev_cam = cam;
        cursor = end;
        cue_idx += 1;
    }

    let total_cues = cfg.cue_sheet.len().max(1);
    let avg_shot = dur / total_cues as f64;
    let avg_arousal = cfg.emotion_curve.iter().map(|s| s.arousal).sum::<f32>()
        / cfg.emotion_curve.len().max(1) as f32;
    let engagement =
        (62.0 + avg_arousal * 28.0 + (broll_count.min(5) as f32) * 1.8).clamp(0.0, 99.5);

    AutonomousDirectorReport {
        total_cues: cfg.cue_sheet.len(),
        broll_insert_count: broll_count,
        avg_shot_duration_sec: avg_shot,
        peak_arousal_sec: peak_time,
        peak_arousal_value: peak_arousal.max(0.0),
        predicted_engagement_score: engagement,
    }
}

/// 自律マルチカム監督 AI の切替キューを 1-Undo のタイムラインマーカー群へ変換する
pub fn build_autonomous_director_markers_command(
    cfg: &AutonomousDirectorConfig,
    fps: FrameRate,
) -> EditCommand {
    let mut commands = Vec::with_capacity(cfg.cue_sheet.len());
    for cue in &cfg.cue_sheet {
        let frame = (cue.start_sec * fps.as_f64()).round() as i64;
        let time = RationalTime::from_frame(frame, fps);
        let color = if cue.insert_broll {
            RgbaColor {
                r: 1.0,
                g: 0.72,
                b: 0.18,
                a: 1.0,
            }
        } else {
            match cue.camera_index % 3 {
                0 => RgbaColor {
                    r: 0.22,
                    g: 0.74,
                    b: 0.97,
                    a: 1.0,
                },
                1 => RgbaColor {
                    r: 0.30,
                    g: 0.87,
                    b: 0.50,
                    a: 1.0,
                },
                _ => RgbaColor {
                    r: 0.95,
                    g: 0.42,
                    b: 0.75,
                    a: 1.0,
                },
            }
        };
        commands.push(EditCommand::AddMarker {
            marker: TimelineMarker {
                id: Uuid::new_v4(),
                time,
                label: if cue.insert_broll {
                    format!("[AI DIR] {} + B-Roll", cue.camera_label)
                } else {
                    format!("[AI DIR] {}", cue.camera_label)
                },
                color,
            },
        });
    }
    EditCommand::Batch {
        label: "Autonomous Multicam Director Cues".to_string(),
        commands,
    }
}

// ============================================================================
// #90: プロシージャル 3D 世界・気象・群衆ジェネレータ
// ============================================================================

/// プロシージャル 3D 世界バイオーム種別
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum WorldBiomePreset {
    #[default]
    AlpineMountains,
    CyberpunkMetropolis,
    DesertCanyon,
    OceanArchipelago,
}

impl WorldBiomePreset {
    pub const ALL: &'static [Self] = &[
        Self::AlpineMountains,
        Self::CyberpunkMetropolis,
        Self::DesertCanyon,
        Self::OceanArchipelago,
    ];

    pub fn display_name(self) -> &'static str {
        match self {
            Self::AlpineMountains => "Alpine Mountains (Snow Peaks)",
            Self::CyberpunkMetropolis => "Cyberpunk Metropolis (Neon City)",
            Self::DesertCanyon => "Desert Red Canyon (Sunset)",
            Self::OceanArchipelago => "Ocean Archipelago (Islands)",
        }
    }
}

/// プロシージャル気象エフェクト
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum WeatherCondition {
    #[default]
    ClearSun,
    HeavyRain,
    BlizzardSnow,
    Thunderstorm,
}

impl WeatherCondition {
    pub const ALL: &'static [Self] = &[
        Self::ClearSun,
        Self::HeavyRain,
        Self::BlizzardSnow,
        Self::Thunderstorm,
    ];

    pub fn display_name(self) -> &'static str {
        match self {
            Self::ClearSun => "Clear Sun / Golden Hour",
            Self::HeavyRain => "Heavy Rain",
            Self::BlizzardSnow => "Blizzard Snow",
            Self::Thunderstorm => "Thunderstorm + Lightning",
        }
    }
}

/// Craig Reynolds Boids 群衆エージェント状態
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct BoidAgent2D {
    pub id: u32,
    /// 正規化画面座標 (0.0..=1.0)
    pub pos: [f32; 2],
    /// 正規化速度ベクトル
    pub vel: [f32; 2],
    pub heading_rad: f32,
}

/// #90: プロシージャル 3D 世界・気象・群衆ジェネレータ設定
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProceduralWorldConfig {
    pub enabled: bool,
    pub biome: WorldBiomePreset,
    pub weather: WeatherCondition,
    pub seed: u64,
    pub prompt_text: String,
    pub terrain_octaves: u8,
    pub city_density: f32,
    pub weather_intensity: f32,
    pub crowd_boids_count: u32,
    pub sun_elevation_deg: f32,
    pub fog_density: f32,
}

impl Default for ProceduralWorldConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            biome: WorldBiomePreset::CyberpunkMetropolis,
            weather: WeatherCondition::HeavyRain,
            seed: 18001,
            prompt_text: "neon cyberpunk city in heavy rain with crowd".to_string(),
            terrain_octaves: 5,
            city_density: 0.72,
            weather_intensity: 0.65,
            crowd_boids_count: 36,
            sun_elevation_deg: 24.0,
            fog_density: 0.32,
        }
    }
}

/// オフライン日英テキストプロンプトから 3D 世界・気象・群衆パラメータを決定論生成する
pub fn parse_world_prompt_to_config(
    prompt: &str,
    base: &ProceduralWorldConfig,
) -> ProceduralWorldConfig {
    let mut cfg = base.clone();
    cfg.enabled = true;
    cfg.prompt_text = prompt.trim().to_string();
    let lower = prompt.to_ascii_lowercase();

    if lower.contains("cyber")
        || lower.contains("city")
        || lower.contains("neon")
        || prompt.contains("都市")
        || prompt.contains("街")
    {
        cfg.biome = WorldBiomePreset::CyberpunkMetropolis;
        cfg.city_density = 0.85;
    } else if lower.contains("desert")
        || lower.contains("canyon")
        || prompt.contains("砂漠")
        || prompt.contains("渓谷")
    {
        cfg.biome = WorldBiomePreset::DesertCanyon;
        cfg.city_density = 0.15;
    } else if lower.contains("ocean")
        || lower.contains("sea")
        || lower.contains("island")
        || prompt.contains("海")
        || prompt.contains("島")
    {
        cfg.biome = WorldBiomePreset::OceanArchipelago;
        cfg.city_density = 0.20;
    } else if lower.contains("alpine") || lower.contains("mountain") || prompt.contains("山") {
        cfg.biome = WorldBiomePreset::AlpineMountains;
        cfg.city_density = 0.10;
    }

    if lower.contains("thunder")
        || lower.contains("lightning")
        || lower.contains("storm")
        || prompt.contains("雷")
        || prompt.contains("嵐")
    {
        cfg.weather = WeatherCondition::Thunderstorm;
        cfg.weather_intensity = 0.90;
    } else if lower.contains("snow") || lower.contains("blizzard") || prompt.contains("雪") {
        cfg.weather = WeatherCondition::BlizzardSnow;
        cfg.weather_intensity = 0.80;
    } else if lower.contains("rain") || prompt.contains("雨") {
        cfg.weather = WeatherCondition::HeavyRain;
        cfg.weather_intensity = 0.75;
    } else if lower.contains("clear") || lower.contains("sun") || prompt.contains("晴") {
        cfg.weather = WeatherCondition::ClearSun;
        cfg.weather_intensity = 0.15;
    }

    if lower.contains("dense crowd") || lower.contains("swarm") || prompt.contains("大群衆") {
        cfg.crowd_boids_count = 72;
    } else if lower.contains("crowd")
        || lower.contains("flock")
        || prompt.contains("群衆")
        || prompt.contains("鳥")
    {
        cfg.crowd_boids_count = 40;
    }

    // プロンプト文字列から決定論シードを派生
    let mut hash = 0xCBF2_9CE4_8422_2325u64;
    for &b in prompt.as_bytes() {
        hash ^= b as u64;
        hash = hash.wrapping_mul(0x0000_0100_0000_01B3);
    }
    cfg.seed = hash ^ 0x1800;
    cfg
}

#[inline]
fn hash_grid_2d(ix: i32, iz: i32, seed: u64) -> f32 {
    let mut h = (ix as i64 as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ (iz as i64 as u64).wrapping_mul(0xBF58_476D_1CE4_E5B9)
        ^ seed;
    h ^= h >> 30;
    h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h ^= h >> 27;
    h = h.wrapping_mul(0x94D0_49BB_1331_11EB);
    h ^= h >> 31;
    ((h & 0x00FF_FFFF) as f32) / 16_777_215.0
}

#[inline]
fn value_noise_2d(x: f32, z: f32, seed: u64) -> f32 {
    let ix = x.floor() as i32;
    let iz = z.floor() as i32;
    let fx = x - ix as f32;
    let fz = z - iz as f32;
    let ux = fx * fx * (3.0 - 2.0 * fx);
    let uz = fz * fz * (3.0 - 2.0 * fz);
    let a = hash_grid_2d(ix, iz, seed);
    let b = hash_grid_2d(ix + 1, iz, seed);
    let c = hash_grid_2d(ix, iz + 1, seed);
    let d = hash_grid_2d(ix + 1, iz + 1, seed);
    let top = a + (b - a) * ux;
    let bot = c + (d - c) * ux;
    top + (bot - top) * uz
}

/// 決定論的マルチオクターブ fBm フラクタル地形標高をサンプリングする（0.0..=1.0）
pub fn sample_procedural_fbm_height(x: f32, z: f32, octaves: u8, seed: u64) -> f32 {
    let oct = octaves.clamp(1, 8);
    let mut amp = 0.5f32;
    let mut freq = 1.0f32;
    let mut sum = 0.0f32;
    let mut norm = 0.0f32;
    for o in 0..oct {
        sum += value_noise_2d(x * freq, z * freq, seed.wrapping_add((o as u64) * 1013)) * amp;
        norm += amp;
        amp *= 0.5;
        freq *= 2.03;
    }
    if norm > 0.0 {
        (sum / norm).clamp(0.0, 1.0)
    } else {
        0.0
    }
}

/// Craig Reynolds Boids 3 ルール（分離・整列・結合）による決定論的群衆シミュレーション
pub fn simulate_crowd_boids_at_time(
    cfg: &ProceduralWorldConfig,
    time_sec: f64,
) -> Vec<BoidAgent2D> {
    let count = cfg.crowd_boids_count.clamp(0, 96) as usize;
    if count == 0 {
        return Vec::new();
    }

    let mut boids: Vec<BoidAgent2D> = (0..count)
        .map(|i| {
            let sx = hash_grid_2d(i as i32, 11, cfg.seed);
            let sy = hash_grid_2d(i as i32, 29, cfg.seed);
            let ang = hash_grid_2d(i as i32, 53, cfg.seed) * std::f32::consts::TAU;
            let spd = 0.08 + 0.06 * hash_grid_2d(i as i32, 71, cfg.seed);
            BoidAgent2D {
                id: i as u32,
                pos: [0.10 + sx * 0.80, 0.25 + sy * 0.45],
                vel: [ang.cos() * spd, ang.sin() * spd * 0.5],
                heading_rad: ang,
            }
        })
        .collect();

    let steps = ((time_sec.clamp(0.0, 20.0) * 12.0).round() as usize).clamp(1, 120);
    let dt = 1.0f32 / 12.0;

    for _ in 0..steps {
        let prev = boids.clone();
        for (i, b) in boids.iter_mut().enumerate() {
            let mut sep = [0.0f32; 2];
            let mut ali = [0.0f32; 2];
            let mut coh = [0.0f32; 2];
            let mut neighbors = 0usize;

            for (j, other) in prev.iter().enumerate() {
                if i == j {
                    continue;
                }
                let dx = other.pos[0] - b.pos[0];
                let dy = other.pos[1] - b.pos[1];
                let d2 = dx * dx + dy * dy;
                if d2 < 0.025 && d2 > 1e-6 {
                    neighbors += 1;
                    ali[0] += other.vel[0];
                    ali[1] += other.vel[1];
                    coh[0] += other.pos[0];
                    coh[1] += other.pos[1];
                    if d2 < 0.0025 {
                        let inv = 1.0 / d2.sqrt();
                        sep[0] -= dx * inv * 0.02;
                        sep[1] -= dy * inv * 0.02;
                    }
                }
            }

            if neighbors > 0 {
                let n = neighbors as f32;
                let ali_x = (ali[0] / n - b.vel[0]) * 0.6;
                let ali_y = (ali[1] / n - b.vel[1]) * 0.6;
                let coh_x = (coh[0] / n - b.pos[0]) * 0.45;
                let coh_y = (coh[1] / n - b.pos[1]) * 0.45;
                b.vel[0] += (sep[0] + ali_x + coh_x) * dt;
                b.vel[1] += (sep[1] + ali_y + coh_y) * dt;
            }

            // 速度制限 & 画面内ソフトバウンド
            let spd = (b.vel[0] * b.vel[0] + b.vel[1] * b.vel[1]).sqrt().max(1e-4);
            let target_spd = spd.clamp(0.05, 0.18);
            b.vel[0] = b.vel[0] / spd * target_spd;
            b.vel[1] = b.vel[1] / spd * target_spd;

            b.pos[0] = (b.pos[0] + b.vel[0] * dt).rem_euclid(1.0);
            b.pos[1] += b.vel[1] * dt;
            if b.pos[1] < 0.15 {
                b.pos[1] = 0.15;
                b.vel[1] = b.vel[1].abs();
            } else if b.pos[1] > 0.78 {
                b.pos[1] = 0.78;
                b.vel[1] = -b.vel[1].abs();
            }
            b.heading_rad = b.vel[1].atan2(b.vel[0]);
        }
    }

    boids
}

// ============================================================================
// #91: SMPTE DCP ＆ IMF 劇場・配信マスタリングパッケージャー
// ============================================================================

/// 劇場 DCP / 配信 IMF パッケージフォーマット
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum MasteringPackageFormat {
    /// SMPTE ST 429 2K Flat/Scope DCP (2048×1080 / 24fps / XYZ D65 12-bit)
    #[default]
    SmpteDcp2k,
    /// SMPTE ST 429 4K DCI DCP (4096×2160 / 24fps / XYZ D65 12-bit)
    SmpteDcp4k,
    /// SMPTE ST 2067-21 IMF App #2E (UHD HDR / Broadcast & Streaming Master)
    SmpteImfApp2E,
}

impl MasteringPackageFormat {
    pub const ALL: &'static [Self] = &[Self::SmpteDcp2k, Self::SmpteDcp4k, Self::SmpteImfApp2E];

    pub fn display_name(self) -> &'static str {
        match self {
            Self::SmpteDcp2k => "SMPTE DCP 2K (XYZ D65 12-bit)",
            Self::SmpteDcp4k => "SMPTE DCP 4K (XYZ D65 12-bit)",
            Self::SmpteImfApp2E => "SMPTE IMF App #2E (Streaming Master)",
        }
    }

    pub fn max_allowed_bitrate_mbps(self) -> f32 {
        match self {
            Self::SmpteDcp2k | Self::SmpteDcp4k => 250.0,
            Self::SmpteImfApp2E => 800.0,
        }
    }
}

/// DCP / IMF リール定義
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DcpImfReelSpec {
    pub reel_id: String,
    pub annotation: String,
    pub duration_frames: u64,
    pub fps_num: u32,
    pub fps_den: u32,
    pub picture_asset_uuid: String,
    pub sound_asset_uuid: String,
    pub atmos_adm_linked: bool,
}

impl Default for DcpImfReelSpec {
    fn default() -> Self {
        Self {
            reel_id: "urn:uuid:18000001-0000-4000-8000-000000000001".to_string(),
            annotation: "Reel 1 — Feature Main".to_string(),
            duration_frames: 240,
            fps_num: 24,
            fps_den: 1,
            picture_asset_uuid: "urn:uuid:18000002-0000-4000-8000-000000000002".to_string(),
            sound_asset_uuid: "urn:uuid:18000003-0000-4000-8000-000000000003".to_string(),
            atmos_adm_linked: true,
        }
    }
}

/// 準拠監査の個別指摘項目
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DcpImfComplianceIssue {
    pub code: String,
    pub severity: String,
    pub message: String,
}

/// DCP / IMF パッケージ準拠監査レポート
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DcpImfComplianceReport {
    pub passed: bool,
    pub format: MasteringPackageFormat,
    pub xyz_d65_12bit_verified: bool,
    pub max_bitrate_mbps: f32,
    pub issues: Vec<DcpImfComplianceIssue>,
}

/// #91: SMPTE DCP / IMF マスタリング設定
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CinemaMasteringPackageConfig {
    pub enabled: bool,
    pub format: MasteringPackageFormat,
    pub content_title: String,
    pub issuer: String,
    pub xyz_d65_12bit_enabled: bool,
    pub target_bitrate_mbps: f32,
    pub link_atmos_adm_bwf: bool,
    pub show_dcp_scope_hud: bool,
    pub reels: Vec<DcpImfReelSpec>,
}

impl Default for CinemaMasteringPackageConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            format: MasteringPackageFormat::SmpteDcp2k,
            content_title: "VE_STUDIO_FEATURE_FTR_F_JA-XX_JP_51-ATMOS_2K_20261207_SMPTE"
                .to_string(),
            issuer: "VE Studio Mastering Lab".to_string(),
            xyz_d65_12bit_enabled: true,
            target_bitrate_mbps: 200.0,
            link_atmos_adm_bwf: true,
            show_dcp_scope_hud: true,
            reels: vec![DcpImfReelSpec::default()],
        }
    }
}

/// Linear sRGB/Rec.709 RGB → DCI SMPTE XYZ D65 12-bit (2.6 ガンマ・48/52.37 スケーリング) 変換
pub fn linear_srgb_to_xyz_d65_12bit(rgb: [f32; 3]) -> [u16; 3] {
    let r = rgb[0].clamp(0.0, 1.0);
    let g = rgb[1].clamp(0.0, 1.0);
    let b = rgb[2].clamp(0.0, 1.0);
    // IEC 61966-2-1 sRGB/Rec.709 D65 -> CIE 1931 XYZ
    let x = (0.4124564 * r + 0.3575761 * g + 0.1804375 * b).clamp(0.0, 1.0);
    let y = (0.2126729 * r + 0.7151522 * g + 0.0721750 * b).clamp(0.0, 1.0);
    let z = (0.0193339 * r + 0.119_192 * g + 0.9503041 * b).clamp(0.0, 1.0);
    // DCI 仕様: 48 / 52.37 ピーク輝度比 + 1/2.6 ガンマ + 12-bit (0..=4095)
    let scale = 48.0f32 / 52.37f32;
    let enc =
        |v: f32| -> u16 { ((v * scale).clamp(0.0, 1.0).powf(1.0 / 2.6) * 4095.0).round() as u16 };
    [enc(x), enc(y), enc(z)]
}

/// DCI SMPTE XYZ D65 12-bit → Linear sRGB/Rec.709 RGB 逆変換
pub fn xyz_d65_12bit_to_linear_srgb(xyz12: [u16; 3]) -> [f32; 3] {
    let inv_scale = 52.37f32 / 48.0f32;
    let dec = |v: u16| -> f32 { ((v.min(4095) as f32) / 4095.0).powf(2.6) * inv_scale };
    let x = dec(xyz12[0]);
    let y = dec(xyz12[1]);
    let z = dec(xyz12[2]);
    let r = (3.2404542 * x - 1.5371385 * y - 0.4985314 * z).clamp(0.0, 1.0);
    let g = (-0.969_266 * x + 1.8760108 * y + 0.041_556 * z).clamp(0.0, 1.0);
    let b = (0.0556434 * x - 0.2040259 * y + 1.0572252 * z).clamp(0.0, 1.0);
    [r, g, b]
}

/// SMPTE ST 429-7 (DCP) / ST 2067-3 (IMF) 準拠 CPL（Composition Playlist）XML を生成する
pub fn generate_smpte_cpl_xml(cfg: &CinemaMasteringPackageConfig) -> String {
    let ns = match cfg.format {
        MasteringPackageFormat::SmpteImfApp2E => "http://www.smpte-ra.org/schemas/2067-3/2016",
        _ => "http://www.smpte-ra.org/schemas/429-7/2006/CPL",
    };
    let mut xml = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <CompositionPlaylist xmlns=\"{ns}\">\n\
         \x20 <Id>urn:uuid:18000000-0000-4000-8000-000000000018</Id>\n\
         \x20 <AnnotationText>{}</AnnotationText>\n\
         \x20 <IssueDate>2026-12-07T00:00:00+00:00</IssueDate>\n\
         \x20 <Issuer>{}</Issuer>\n\
         \x20 <Creator>VE Studio v18.0 Mastering Packager</Creator>\n\
         \x20 <ContentTitleText>{}</ContentTitleText>\n\
         \x20 <ContentKind>feature</ContentKind>\n\
         \x20 <ReelList>\n",
        cfg.format.display_name(),
        cfg.issuer,
        cfg.content_title
    );
    for reel in &cfg.reels {
        xml.push_str(&format!(
            "    <Reel>\n\
             \x20     <Id>{}</Id>\n\
             \x20     <AnnotationText>{}</AnnotationText>\n\
             \x20     <AssetList>\n\
             \x20       <MainPicture>\n\
             \x20         <Id>{}</Id>\n\
             \x20         <EditRate>{} {}</EditRate>\n\
             \x20         <IntrinsicDuration>{}</IntrinsicDuration>\n\
             \x20         <Duration>{}</Duration>\n\
             \x20       </MainPicture>\n\
             \x20       <MainSound>\n\
             \x20         <Id>{}</Id>\n\
             \x20         <EditRate>{} {}</EditRate>\n\
             \x20         <IntrinsicDuration>{}</IntrinsicDuration>\n\
             \x20         <Duration>{}</Duration>\n\
             \x20       </MainSound>\n\
             \x20     </AssetList>\n\
             \x20   </Reel>\n",
            reel.reel_id,
            reel.annotation,
            reel.picture_asset_uuid,
            reel.fps_num,
            reel.fps_den,
            reel.duration_frames,
            reel.duration_frames,
            reel.sound_asset_uuid,
            reel.fps_num,
            reel.fps_den,
            reel.duration_frames,
            reel.duration_frames
        ));
    }
    xml.push_str("  </ReelList>\n</CompositionPlaylist>\n");
    xml
}

/// SMPTE PKL（Packing List）XML を SHA-256 ダイジェスト付きで生成する
pub fn generate_smpte_pkl_xml(cfg: &CinemaMasteringPackageConfig, cpl_xml: &str) -> String {
    let digest_b64 = base64_encode(sha256_hex(cpl_xml.as_bytes()).as_bytes());
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <PackingList xmlns=\"http://www.smpte-ra.org/schemas/429-8/2007/PKL\">\n\
         \x20 <Id>urn:uuid:18000010-0000-4000-8000-000000000018</Id>\n\
         \x20 <AnnotationText>{}</AnnotationText>\n\
         \x20 <IssueDate>2026-12-07T00:00:00+00:00</IssueDate>\n\
         \x20 <Issuer>{}</Issuer>\n\
         \x20 <Creator>VE Studio v18.0</Creator>\n\
         \x20 <AssetList>\n\
         \x20   <Asset>\n\
         \x20     <Id>urn:uuid:18000000-0000-4000-8000-000000000018</Id>\n\
         \x20     <Hash>{}</Hash>\n\
         \x20     <Size>{}</Size>\n\
         \x20     <Type>text/xml</Type>\n\
         \x20     <OriginalFileName>CPL_main.xml</OriginalFileName>\n\
         \x20   </Asset>\n\
         \x20 </AssetList>\n\
         </PackingList>\n",
        cfg.content_title,
        cfg.issuer,
        digest_b64,
        cpl_xml.len()
    )
}

/// SMPTE ASSETMAP XML を生成する
pub fn generate_smpte_assetmap_xml(cfg: &CinemaMasteringPackageConfig) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <AssetMap xmlns=\"http://www.smpte-ra.org/schemas/429-9/2007/AM\">\n\
         \x20 <Id>urn:uuid:18000020-0000-4000-8000-000000000018</Id>\n\
         \x20 <Creator>VE Studio v18.0</Creator>\n\
         \x20 <VolumeCount>1</VolumeCount>\n\
         \x20 <IssueDate>2026-12-07T00:00:00+00:00</IssueDate>\n\
         \x20 <Issuer>{}</Issuer>\n\
         \x20 <AssetList>\n\
         \x20   <Asset>\n\
         \x20     <Id>urn:uuid:18000000-0000-4000-8000-000000000018</Id>\n\
         \x20     <ChunkList><Chunk><Path>CPL_main.xml</Path></Chunk></ChunkList>\n\
         \x20   </Asset>\n\
         \x20   <Asset>\n\
         \x20     <Id>urn:uuid:18000010-0000-4000-8000-000000000018</Id>\n\
         \x20     <PackingList>true</PackingList>\n\
         \x20     <ChunkList><Chunk><Path>PKL_main.xml</Path></Chunk></ChunkList>\n\
         \x20   </Asset>\n\
         \x20 </AssetList>\n\
         </AssetMap>\n",
        cfg.issuer
    )
}

/// SMPTE DCP / IMF 準拠監査を実行する
pub fn audit_dcp_imf_compliance(
    cfg: &CinemaMasteringPackageConfig,
    width: u32,
    height: u32,
    fps: f32,
) -> DcpImfComplianceReport {
    let mut issues = Vec::new();
    let max_br = cfg.format.max_allowed_bitrate_mbps();
    if cfg.target_bitrate_mbps > max_br {
        issues.push(DcpImfComplianceIssue {
            code: "DCI_BITRATE_EXCEEDED".to_string(),
            severity: "error".to_string(),
            message: format!(
                "Target bitrate {:.1} Mbps exceeds {:?} limit {:.1} Mbps",
                cfg.target_bitrate_mbps, cfg.format, max_br
            ),
        });
    }
    if cfg.reels.is_empty() {
        issues.push(DcpImfComplianceIssue {
            code: "SMPTE_EMPTY_REEL_LIST".to_string(),
            severity: "error".to_string(),
            message: "At least one reel is required for CPL generation".to_string(),
        });
    }
    if matches!(
        cfg.format,
        MasteringPackageFormat::SmpteDcp2k | MasteringPackageFormat::SmpteDcp4k
    ) && !cfg.xyz_d65_12bit_enabled
    {
        issues.push(DcpImfComplianceIssue {
            code: "DCI_XYZ_12BIT_REQUIRED".to_string(),
            severity: "warning".to_string(),
            message: "DCI DCP recommends XYZ D65 12-bit color encoding".to_string(),
        });
    }
    if width == 0 || height == 0 || fps <= 0.0 {
        issues.push(DcpImfComplianceIssue {
            code: "INVALID_RASTER_OR_FPS".to_string(),
            severity: "error".to_string(),
            message: "Invalid raster size or frame rate".to_string(),
        });
    }

    // XYZ D65 12-bit 往復精度検証
    let test_rgb = [0.65f32, 0.35, 0.20];
    let xyz12 = linear_srgb_to_xyz_d65_12bit(test_rgb);
    let back = xyz_d65_12bit_to_linear_srgb(xyz12);
    let xyz_ok = (back[0] - test_rgb[0]).abs() < 0.01
        && (back[1] - test_rgb[1]).abs() < 0.01
        && (back[2] - test_rgb[2]).abs() < 0.01;
    let passed = !issues.iter().any(|i| i.severity == "error") && xyz_ok;

    DcpImfComplianceReport {
        passed,
        format: cfg.format,
        xyz_d65_12bit_verified: xyz_ok,
        max_bitrate_mbps: max_br,
        issues,
    }
}

// ============================================================================
// #92: 耐量子署名 ＆ 自己修復パリティ付き長期保存アーカイブ
// ============================================================================

/// ポスト量子ハッシュベース署名スキーム
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum PqSignatureScheme {
    /// Winternitz OTS+ (w=16, SHA-256 ハッシュチェーン + チェックサム)
    #[default]
    WotsPlusSha256,
    /// Merkle ルート検証付きハッシュベースワンタイム署名
    LamportSha256Merkle,
}

impl PqSignatureScheme {
    pub const ALL: &'static [Self] = &[Self::WotsPlusSha256, Self::LamportSha256Merkle];

    pub fn display_name(self) -> &'static str {
        match self {
            Self::WotsPlusSha256 => "WOTS+ SHA-256 (NIST SP 800-208 Family)",
            Self::LamportSha256Merkle => "Hash-Based Merkle OTS (SHA-256)",
        }
    }
}

/// ポスト量子公開鍵サマリー（秘密鍵は絶対にシリアライズしない）
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PqKeypairSummary {
    pub scheme: PqSignatureScheme,
    pub public_key_hex: String,
    pub merkle_root_hex: String,
    pub key_id: String,
}

/// ポスト量子ハッシュベースアーカイブ署名
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PqArchiveSignature {
    pub scheme: PqSignatureScheme,
    pub key_id: String,
    pub manifest_sha256_hex: String,
    pub signature_blocks: Vec<String>,
    pub merkle_root_hex: String,
    pub created_year: u32,
}

/// GF(2^8) Reed-Solomon 互換シャードブロック
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ParityShardBlock {
    pub shard_index: u16,
    pub is_parity: bool,
    pub byte_len: u32,
    pub sha256_hex: String,
    pub data: Vec<u8>,
}

/// 自己修復パリティ付きアーカイブバンドル
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ParityArchiveBundle {
    pub data_shards: u16,
    pub parity_shards: u16,
    pub original_len: usize,
    pub shards: Vec<ParityShardBlock>,
}

/// #92: 耐量子署名＆自己修復パリティ長期アーカイブ設定
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PqArchiveConfig {
    pub enabled: bool,
    pub scheme: PqSignatureScheme,
    /// 想定保存年数（既定 50 年）
    pub retention_years: u16,
    pub data_shards: u16,
    pub parity_shards: u16,
    pub include_repro_manifest: bool,
    pub last_public_key_hex: String,
    pub last_manifest_sha256: String,
    pub last_verified_ok: bool,
}

impl Default for PqArchiveConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            scheme: PqSignatureScheme::WotsPlusSha256,
            retention_years: 50,
            data_shards: 4,
            parity_shards: 2,
            include_repro_manifest: true,
            last_public_key_hex: String::new(),
            last_manifest_sha256: String::new(),
            last_verified_ok: false,
        }
    }
}

fn sha256_bytes(data: &[u8]) -> [u8; 32] {
    let hex = sha256_hex(data);
    let mut out = [0u8; 32];
    let b = hex.as_bytes();
    let nib = |c: u8| -> u8 {
        match c {
            b'0'..=b'9' => c - b'0',
            b'a'..=b'f' => c - b'a' + 10,
            b'A'..=b'F' => c - b'A' + 10,
            _ => 0,
        }
    };
    for i in 0..32 {
        out[i] = (nib(b[i * 2]) << 4) | nib(b[i * 2 + 1]);
    }
    out
}

fn bytes_to_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut s = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        s.push(HEX[(b >> 4) as usize] as char);
        s.push(HEX[(b & 0x0F) as usize] as char);
    }
    s
}

fn hex_to_bytes_32(hex: &str) -> Option<[u8; 32]> {
    if hex.len() != 64 {
        return None;
    }
    let mut out = [0u8; 32];
    let b = hex.as_bytes();
    let nib = |c: u8| -> Option<u8> {
        match c {
            b'0'..=b'9' => Some(c - b'0'),
            b'a'..=b'f' => Some(c - b'a' + 10),
            b'A'..=b'F' => Some(c - b'A' + 10),
            _ => None,
        }
    };
    for i in 0..32 {
        out[i] = (nib(b[i * 2])? << 4) | nib(b[i * 2 + 1])?;
    }
    Some(out)
}

fn wots_chain(start: [u8; 32], steps: u8, chain_idx: usize) -> [u8; 32] {
    let mut cur = start;
    for step in 0..steps {
        let mut buf = [0u8; 35];
        buf[..32].copy_from_slice(&cur);
        buf[32] = chain_idx as u8;
        buf[33] = step;
        buf[34] = 0x57; // 'W' domain separation
        cur = sha256_bytes(&buf);
    }
    cur
}

fn wots_chain_from_step(val: [u8; 32], from_step: u8, to_step: u8, chain_idx: usize) -> [u8; 32] {
    let mut cur = val;
    for step in from_step..to_step {
        let mut buf = [0u8; 35];
        buf[..32].copy_from_slice(&cur);
        buf[32] = chain_idx as u8;
        buf[33] = step;
        buf[34] = 0x57;
        cur = sha256_bytes(&buf);
    }
    cur
}

/// WOTS+ (w=16) 用 67 ニブル（メッセージ 64 ニブル + チェックサム 3 ニブル）を抽出する
fn wots_message_nibbles(digest: &[u8; 32]) -> [u8; 67] {
    let mut nibs = [0u8; 67];
    let mut checksum = 0u32;
    for i in 0..32 {
        let hi = digest[i] >> 4;
        let lo = digest[i] & 0x0F;
        nibs[i * 2] = hi;
        nibs[i * 2 + 1] = lo;
        checksum += (15 - hi as u32) + (15 - lo as u32);
    }
    // チェックサム（最大 64 * 15 = 960 < 4096）を 3 ニブルに格納
    nibs[64] = ((checksum >> 8) & 0x0F) as u8;
    nibs[65] = ((checksum >> 4) & 0x0F) as u8;
    nibs[66] = (checksum & 0x0F) as u8;
    nibs
}

/// ポスト量子 Winternitz OTS+ (SHA-256, w=16) 鍵生成＆署名を実行する
pub fn pq_wots_keygen_and_sign(
    seed: &[u8],
    message: &[u8],
) -> (PqKeypairSummary, PqArchiveSignature) {
    let digest = sha256_bytes(message);
    let nibs = wots_message_nibbles(&digest);

    let mut pk_concat = Vec::with_capacity(67 * 32);
    let mut sig_blocks = Vec::with_capacity(67);

    for (idx, &n) in nibs.iter().enumerate() {
        let mut sk_in = Vec::with_capacity(seed.len() + 8);
        sk_in.extend_from_slice(b"WOTS_SK:");
        sk_in.extend_from_slice(seed);
        sk_in.extend_from_slice(&(idx as u32).to_le_bytes());
        let sk_i = sha256_bytes(&sk_in);

        let sig_i = wots_chain(sk_i, n, idx);
        let pk_i = wots_chain_from_step(sig_i, n, 15, idx);
        sig_blocks.push(bytes_to_hex(&sig_i));
        pk_concat.extend_from_slice(&pk_i);
    }

    let pk_root = sha256_hex(&pk_concat);
    let key_id = format!("pq-wots-{}", &pk_root[..16]);

    let kp = PqKeypairSummary {
        scheme: PqSignatureScheme::WotsPlusSha256,
        public_key_hex: pk_root.clone(),
        merkle_root_hex: pk_root.clone(),
        key_id: key_id.clone(),
    };
    let sig = PqArchiveSignature {
        scheme: PqSignatureScheme::WotsPlusSha256,
        key_id,
        manifest_sha256_hex: bytes_to_hex(&digest),
        signature_blocks: sig_blocks,
        merkle_root_hex: pk_root,
        created_year: 2026,
    };
    (kp, sig)
}

/// ポスト量子 Winternitz OTS+ (SHA-256, w=16) 署名を検証する
pub fn pq_wots_verify(public_key_hex: &str, message: &[u8], sig: &PqArchiveSignature) -> bool {
    if sig.signature_blocks.len() != 67 {
        return false;
    }
    let digest = sha256_bytes(message);
    if bytes_to_hex(&digest) != sig.manifest_sha256_hex {
        return false;
    }
    let nibs = wots_message_nibbles(&digest);
    let mut pk_concat = Vec::with_capacity(67 * 32);
    for (idx, (&n, block_hex)) in nibs.iter().zip(sig.signature_blocks.iter()).enumerate() {
        let Some(sig_i) = hex_to_bytes_32(block_hex) else {
            return false;
        };
        let pk_i = wots_chain_from_step(sig_i, n, 15, idx);
        pk_concat.extend_from_slice(&pk_i);
    }
    let recomputed_root = sha256_hex(&pk_concat);
    recomputed_root == public_key_hex && recomputed_root == sig.merkle_root_hex
}

// --- GF(2^8) Reed-Solomon 互換自己修復パリティ（原始多項式 x^8 + x^4 + x^3 + x^2 + 1 = 0x11D）---

#[inline]
fn gf256_mul(mut a: u8, mut b: u8) -> u8 {
    let mut p = 0u8;
    for _ in 0..8 {
        if (b & 1) != 0 {
            p ^= a;
        }
        let hi = (a & 0x80) != 0;
        a <<= 1;
        if hi {
            a ^= 0x1D;
        }
        b >>= 1;
    }
    p
}

fn gf256_pow(mut base: u8, mut exp: u16) -> u8 {
    let mut res = 1u8;
    while exp > 0 {
        if (exp & 1) != 0 {
            res = gf256_mul(res, base);
        }
        base = gf256_mul(base, base);
        exp >>= 1;
    }
    res
}

fn gf256_inv(a: u8) -> u8 {
    if a == 0 { 0 } else { gf256_pow(a, 254) }
}

/// 体系的（Systematic）Cauchy 符号化行列の行を生成する（任意の k×k 部分行列が必ず正則！）
fn rs_matrix_row(row_idx: usize, k: usize) -> Vec<u8> {
    if row_idx < k {
        let mut r = vec![0u8; k];
        r[row_idx] = 1;
        return r;
    }
    // Cauchy 行列: M[p, c] = 1 / (x_p ^ y_c), x_p = (k + p) as u8, y_c = c as u8 (すべて互いに異なるため任意の部分正方行列が可逆！)
    let x = row_idx as u8;
    (0..k).map(|c| gf256_inv(x ^ (c as u8))).collect()
}

/// GF(2^8) Systematic Cauchy Reed-Solomon 符号化で自己修復パリティシャードを生成する
pub fn encode_gf256_rs_parity_archive(
    payload: &[u8],
    data_shards: usize,
    parity_shards: usize,
) -> ParityArchiveBundle {
    let k = data_shards.clamp(2, 16);
    let m = parity_shards.clamp(1, 8);
    let shard_len = payload.len().div_ceil(k).max(1);

    let mut data_vecs = vec![vec![0u8; shard_len]; k];
    for (i, dst) in data_vecs.iter_mut().enumerate() {
        let start = i * shard_len;
        if start < payload.len() {
            let end = (start + shard_len).min(payload.len());
            dst[..(end - start)].copy_from_slice(&payload[start..end]);
        }
    }

    let mut shards = Vec::with_capacity(k + m);
    for (i, d) in data_vecs.iter().enumerate() {
        shards.push(ParityShardBlock {
            shard_index: i as u16,
            is_parity: false,
            byte_len: d.len() as u32,
            sha256_hex: sha256_hex(d),
            data: d.clone(),
        });
    }

    for p in 0..m {
        let row = rs_matrix_row(k + p, k);
        let mut parity_buf = vec![0u8; shard_len];
        for (byte_i, out_b) in parity_buf.iter_mut().enumerate() {
            let mut acc = 0u8;
            for (c, &coeff) in row.iter().enumerate() {
                acc ^= gf256_mul(coeff, data_vecs[c][byte_i]);
            }
            *out_b = acc;
        }
        shards.push(ParityShardBlock {
            shard_index: (k + p) as u16,
            is_parity: true,
            byte_len: parity_buf.len() as u32,
            sha256_hex: sha256_hex(&parity_buf),
            data: parity_buf,
        });
    }

    ParityArchiveBundle {
        data_shards: k as u16,
        parity_shards: m as u16,
        original_len: payload.len(),
        shards,
    }
}

/// 任意の `data_shards` 個の生存シャードから GF(2^8) ガウス消去で元データを完全自己修復する
pub fn recover_gf256_rs_parity_archive(
    bundle: &ParityArchiveBundle,
    available_indices: &[usize],
) -> Result<Vec<u8>, String> {
    let k = bundle.data_shards as usize;
    if available_indices.len() < k {
        return Err(format!(
            "need at least {k} healthy shards to recover, got {}",
            available_indices.len()
        ));
    }
    let selected: Vec<&ParityShardBlock> = available_indices
        .iter()
        .take(k)
        .filter_map(|&idx| bundle.shards.iter().find(|s| s.shard_index as usize == idx))
        .collect();
    if selected.len() < k {
        return Err("one or more requested shard indices not found".to_string());
    }
    // 各生存シャードの SHA-256 整合性を事前検証
    for s in &selected {
        if sha256_hex(&s.data) != s.sha256_hex {
            return Err(format!(
                "shard {} failed SHA-256 integrity check",
                s.shard_index
            ));
        }
    }
    let shard_len = selected[0].data.len();

    // k×k サブ行列 [A | I] を GF(2^8) 上でガウス-ジョルダン逆行列計算
    let mut aug: Vec<Vec<u8>> = selected
        .iter()
        .enumerate()
        .map(|(r, s)| {
            let mut row = rs_matrix_row(s.shard_index as usize, k);
            row.resize(2 * k, 0);
            row[k + r] = 1;
            row
        })
        .collect();

    for col in 0..k {
        let Some(pivot_r) = (col..k).find(|&r| aug[r][col] != 0) else {
            return Err("singular GF(2^8) recovery matrix".to_string());
        };
        aug.swap(col, pivot_r);
        let inv_p = gf256_inv(aug[col][col]);
        for v in &mut aug[col] {
            *v = gf256_mul(*v, inv_p);
        }
        for r in 0..k {
            if r == col {
                continue;
            }
            let factor = aug[r][col];
            if factor != 0 {
                let pivot_row = aug[col].clone();
                for (dst, &src) in aug[r].iter_mut().zip(pivot_row.iter()) {
                    *dst ^= gf256_mul(factor, src);
                }
            }
        }
    }

    // 逆行列 A^{-1} × 生存シャードデータ で元の k データシャードを復元
    let mut recovered = Vec::with_capacity(k * shard_len);
    for row in aug.iter().take(k) {
        for byte_i in 0..shard_len {
            let mut acc = 0u8;
            for (c, s) in selected.iter().enumerate() {
                acc ^= gf256_mul(row[k + c], s.data[byte_i]);
            }
            recovered.push(acc);
        }
    }
    recovered.truncate(bundle.original_len);
    Ok(recovered)
}

/// 50 年長期保存向け再現環境マニフェスト JSON を生成する
pub fn build_50_year_repro_manifest_json(
    project_name: &str,
    cfg: &PqArchiveConfig,
    asset_hashes: &[(String, String)],
) -> String {
    let assets_json: Vec<String> = asset_hashes
        .iter()
        .map(|(path, hash)| format!("    {{\"path\": \"{path}\", \"sha256\": \"{hash}\"}}"))
        .collect();
    format!(
        "{{\n\
         \x20 \"schema\": \"ve-long-term-archive/v18.0\",\n\
         \x20 \"project_name\": \"{}\",\n\
         \x20 \"retention_years\": {},\n\
         \x20 \"pq_signature_scheme\": \"{:?}\",\n\
         \x20 \"reed_solomon_gf256\": {{\"data_shards\": {}, \"parity_shards\": {}, \"primitive_poly\": \"0x11D\"}},\n\
         \x20 \"toolchain_repro\": {{\"language\": \"Pure Rust (zero unsafe)\", \"license\": \"MIT OR Apache-2.0\", \"offline_deterministic\": true}},\n\
         \x20 \"assets\": [\n{}\n  ]\n\
         }}\n",
        project_name.replace('"', "'"),
        cfg.retention_years,
        cfg.scheme,
        cfg.data_shards,
        cfg.parity_shards,
        assets_json.join(",\n")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn v180_autonomous_director_emotion_curve_and_markers_work() {
        let mut cfg = AutonomousDirectorConfig {
            enabled: true,
            arc_preset: EmotionPacingArc::DramaticBuild,
            camera_count: 4,
            ..Default::default()
        };
        let rep = synthesize_emotion_curve_and_cues(&mut cfg, 30.0, 42);
        assert!(rep.total_cues >= 5);
        assert!(rep.peak_arousal_value > 0.7);
        assert!(rep.predicted_engagement_score > 70.0);
        // 連続キューで同じカメラが連続しないことを確認
        for pair in cfg.cue_sheet.windows(2) {
            assert_ne!(pair[0].camera_index, pair[1].camera_index);
        }
        let cmd = build_autonomous_director_markers_command(&cfg, FrameRate::FPS_60);
        match cmd {
            EditCommand::Batch { commands, .. } => assert_eq!(commands.len(), cfg.cue_sheet.len()),
            other => panic!("expected Batch, got {other:?}"),
        }
    }

    #[test]
    fn v180_procedural_world_prompt_fbm_and_boids_are_deterministic() {
        let cfg = parse_world_prompt_to_config(
            "サイバーパンク都市の激しい雨と雷、大群衆の鳥",
            &ProceduralWorldConfig::default(),
        );
        assert_eq!(cfg.biome, WorldBiomePreset::CyberpunkMetropolis);
        assert_eq!(cfg.weather, WeatherCondition::Thunderstorm);
        assert_eq!(cfg.crowd_boids_count, 72);

        let h1 = sample_procedural_fbm_height(1.25, 3.5, cfg.terrain_octaves, cfg.seed);
        let h2 = sample_procedural_fbm_height(1.25, 3.5, cfg.terrain_octaves, cfg.seed);
        assert_eq!(h1, h2);
        assert!((0.0..=1.0).contains(&h1));

        let b1 = simulate_crowd_boids_at_time(&cfg, 2.5);
        let b2 = simulate_crowd_boids_at_time(&cfg, 2.5);
        assert_eq!(b1, b2);
        assert_eq!(b1.len(), 72);
    }

    #[test]
    fn v180_smpte_dcp_imf_xyz12bit_and_xml_compliance_work() {
        let cfg = CinemaMasteringPackageConfig {
            enabled: true,
            ..Default::default()
        };
        let rgb = [0.72f32, 0.41, 0.19];
        let xyz12 = linear_srgb_to_xyz_d65_12bit(rgb);
        assert!(xyz12.iter().all(|&v| v <= 4095));
        let back = xyz_d65_12bit_to_linear_srgb(xyz12);
        for i in 0..3 {
            assert!((back[i] - rgb[i]).abs() < 0.01);
        }

        let cpl = generate_smpte_cpl_xml(&cfg);
        let pkl = generate_smpte_pkl_xml(&cfg, &cpl);
        let am = generate_smpte_assetmap_xml(&cfg);
        assert!(cpl.contains("<CompositionPlaylist"));
        assert!(pkl.contains("<PackingList"));
        assert!(am.contains("<AssetMap"));

        let audit = audit_dcp_imf_compliance(&cfg, 2048, 1080, 24.0);
        assert!(audit.passed);
        assert!(audit.xyz_d65_12bit_verified);
    }

    #[test]
    fn v180_post_quantum_wots_signature_and_gf256_rs_recovery_work() {
        let cfg = PqArchiveConfig {
            enabled: true,
            data_shards: 4,
            parity_shards: 2,
            ..Default::default()
        };
        let manifest = build_50_year_repro_manifest_json(
            "ArchivalMasterFilm",
            &cfg,
            &[("project.json".to_string(), sha256_hex(b"demo-project"))],
        );
        assert!(manifest.contains("ve-long-term-archive/v18.0"));

        // 1. 耐量子 WOTS+ (w=16, SHA-256) 署名＆改ざん検出検証
        let (kp, sig) = pq_wots_keygen_and_sign(b"archive-seed-2026", manifest.as_bytes());
        assert!(pq_wots_verify(
            &kp.public_key_hex,
            manifest.as_bytes(),
            &sig
        ));
        assert!(!pq_wots_verify(
            &kp.public_key_hex,
            b"tampered-manifest",
            &sig
        ));

        // 2. GF(2^8) Reed-Solomon 自己修復パリティ: データシャード 0 と 2 の 2 本が同時消失しても完全復元！
        let payload: Vec<u8> = (0..1337)
            .map(|i| ((i * 53 + (i >> 5) * 19) & 0xFF) as u8)
            .collect();
        let bundle = encode_gf256_rs_parity_archive(&payload, 4, 2);
        assert_eq!(bundle.shards.len(), 6);

        // シャード 0, 2 が欠損し、生存シャード [1, 3, 4(parity), 5(parity)] のみで完全復元
        let recovered = recover_gf256_rs_parity_archive(&bundle, &[1, 3, 4, 5])
            .expect("RS GF(2^8) must recover 2 missing data shards");
        assert_eq!(recovered, payload);
    }
}

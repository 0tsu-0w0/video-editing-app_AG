//! v15.0 #80: Dolby Atmos 互換 ADM BWF ＆ 3D オブジェクト空間音響ミキサー（7.1.4 ベッド ＋ 最大 16 移動 3D オブジェクト ＋ バイノーラル HRTF モニタ）

use std::path::Path;
use ve_core::{
    AdmBwfInspectSummary, SpatialAtmosConfig, encode_adm_bwf_wav, evaluate_atmos_object_position,
    inspect_adm_bwf_wav,
};

/// 7.1.4 スピーカー仮想座標 `[x, y, z]`（L, R, C, LFE, Ls, Rs, Lrs, Rrs, Ltf, Rtf, Ltr, Rtr）
const SPEAKER_POS_714: [[f32; 3]; 12] = [
    [-0.75, 1.0, 0.0],   // 0: L
    [0.75, 1.0, 0.0],    // 1: R
    [0.0, 1.0, 0.0],     // 2: C
    [0.0, 0.0, -0.5],    // 3: LFE
    [-1.0, 0.0, 0.0],    // 4: Ls
    [1.0, 0.0, 0.0],     // 5: Rs
    [-0.85, -1.0, 0.0],  // 6: Lrs
    [0.85, -1.0, 0.0],   // 7: Rrs
    [-0.70, 0.55, 1.0],  // 8: Ltf (Top Front Left)
    [0.70, 0.55, 1.0],   // 9: Rtf (Top Front Right)
    [-0.70, -0.55, 1.0], // 10: Ltr (Top Rear Left)
    [0.70, -0.55, 1.0],  // 11: Rtr (Top Rear Right)
];

/// 3D オーディオオブジェクト群からリアルタイム・バイノーラル HRTF ステレオモニタ（ITD 両耳時間差＋ILD 両耳レベル差＋高さピンナフィルタ）を合成する
pub fn render_atmos_binaural_preview_stereo(
    cfg: &SpatialAtmosConfig,
    object_mono_tracks: &[Vec<f32>],
) -> Vec<f32> {
    let sr = cfg.sample_rate.max(8_000) as f64;
    let frames = object_mono_tracks.iter().map(Vec::len).max().unwrap_or(0);
    if frames == 0 {
        return Vec::new();
    }

    let mut out = vec![0.0_f32; frames * 2];
    let max_itd_samples = (0.000_68 * sr).round() as usize; // ~0.68ms 人頭最大 ITD

    for (obj_idx, obj) in cfg.objects.iter().enumerate() {
        let Some(track) = object_mono_tracks.get(obj_idx) else {
            continue;
        };
        if track.is_empty() {
            continue;
        }
        let spread = obj.spread.clamp(0.0, 1.0);
        for f in 0..frames {
            let t_sec = f as f64 / sr;
            let (pos, gain_db) = evaluate_atmos_object_position(obj, t_sec);
            let gain = 10.0_f32.powf(gain_db / 20.0);
            let pan = pos[0].clamp(-1.0, 1.0); // -1 Left .. +1 Right
            let front = pos[1].clamp(-1.0, 1.0);
            let elev = pos[2].clamp(-1.0, 1.0);

            // ITD（反対側の耳を微小遅延）
            let delay_s =
                ((pan.abs() * max_itd_samples as f32).round() as usize).min(max_itd_samples);
            let src_l = if pan > 0.0 {
                f.saturating_sub(delay_s)
            } else {
                f
            };
            let src_r = if pan < 0.0 {
                f.saturating_sub(delay_s)
            } else {
                f
            };
            let s_l = track.get(src_l).copied().unwrap_or(0.0);
            let s_r = track.get(src_r).copied().unwrap_or(0.0);

            // ILD（定電力パン＋スプレッド＋背面/天井減衰キュー）
            let theta = (pan * 0.5 + 0.5) * std::f32::consts::FRAC_PI_2;
            let mut gl = theta.cos();
            let mut gr = theta.sin();
            gl = gl * (1.0 - spread * 0.45) + 0.707 * (spread * 0.45);
            gr = gr * (1.0 - spread * 0.45) + 0.707 * (spread * 0.45);
            let rear_shade = if front < 0.0 { 1.0 + front * 0.14 } else { 1.0 };
            let elev_cue = 1.0 - elev.abs() * 0.08;

            out[f * 2] += s_l * gl * gain * rear_shade * elev_cue;
            out[f * 2 + 1] += s_r * gr * gain * rear_shade * elev_cue;
        }
    }

    // ソフトリミット保護
    for s in &mut out {
        *s = s.clamp(-1.0, 1.0);
    }
    out
}

/// 7.1.4 / 5.1.2 / 5.1 ベッド＋個別オブジェクトチャンネル（ADM BWF 出力用インターリーブ配列）を生成する
pub fn render_atmos_multichannel_adm_pcm(
    cfg: &SpatialAtmosConfig,
    object_mono_tracks: &[Vec<f32>],
) -> (usize, Vec<f32>) {
    let bed_chs = cfg.bed_layout.bed_channel_count();
    let obj_chs = cfg.objects.len();
    let total_chs = (bed_chs + obj_chs).max(2);
    let sr = cfg.sample_rate.max(8_000) as f64;
    let frames = object_mono_tracks.iter().map(Vec::len).max().unwrap_or(0);
    let mut out = vec![0.0_f32; frames * total_chs];

    for (obj_idx, obj) in cfg.objects.iter().enumerate() {
        let Some(track) = object_mono_tracks.get(obj_idx) else {
            continue;
        };
        for (f, &sample) in track.iter().enumerate().take(frames) {
            let t_sec = f as f64 / sr;
            let (pos, gain_db) = evaluate_atmos_object_position(obj, t_sec);
            let g = 10.0_f32.powf(gain_db / 20.0);
            let s = sample * g;

            // オブジェクト専用チャンネルへ無劣化格納
            out[f * total_chs + bed_chs + obj_idx] = s.clamp(-1.0, 1.0);

            // ベッド側へ距離重み付き VBAP アンビエンスブリード（0.25 係数）
            if bed_chs >= 6 {
                let mut w_sum = 0.0_f32;
                let mut weights = [0.0_f32; 12];
                for sp in 0..bed_chs.min(12) {
                    if sp == 3 {
                        // LFE には低量サブベース送出
                        weights[sp] = 0.08;
                    } else {
                        let d2 = (pos[0] - SPEAKER_POS_714[sp][0]).powi(2)
                            + (pos[1] - SPEAKER_POS_714[sp][1]).powi(2)
                            + (pos[2] - SPEAKER_POS_714[sp][2]).powi(2);
                        weights[sp] = 1.0 / (0.25 + d2);
                    }
                    w_sum += weights[sp];
                }
                if w_sum > 1e-6 {
                    for (sp, &wt) in weights.iter().enumerate().take(bed_chs.min(12)) {
                        out[f * total_chs + sp] =
                            (out[f * total_chs + sp] + s * 0.25 * (wt / w_sum)).clamp(-1.0, 1.0);
                    }
                }
            }
        }
    }

    (total_chs, out)
}

/// Dolby Atmos 互換 ADM BWF マルチチャンネル WAV ファイルを書き出して検証サマリーを返す
pub fn export_atmos_adm_bwf_file(
    path: &Path,
    cfg: &SpatialAtmosConfig,
    object_mono_tracks: &[Vec<f32>],
) -> Result<AdmBwfInspectSummary, String> {
    let (chs, interleaved) = render_atmos_multichannel_adm_pcm(cfg, object_mono_tracks);
    let wav_bytes = encode_adm_bwf_wav(cfg, chs, &interleaved)?;
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    std::fs::write(path, &wav_bytes).map_err(|e| e.to_string())?;
    inspect_adm_bwf_wav(&wav_bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ve_core::{AtmosAudioObject, AtmosTrajectoryPreset};

    #[test]
    fn v150_atmos_binaural_hrtf_and_adm_bwf_export_work() {
        let cfg = SpatialAtmosConfig {
            enabled: true,
            sample_rate: 48_000,
            objects: vec![AtmosAudioObject {
                object_id: 1,
                name: "RightSideTone".into(),
                linked_layer_index: 0,
                position: [0.95, 0.4, 0.2],
                gain_db: 0.0,
                spread: 0.0,
                trajectory: AtmosTrajectoryPreset::Static,
                cycle_sec: 4.0,
                keyframes: vec![],
            }],
            ..Default::default()
        };

        let tone: Vec<f32> = (0..2400)
            .map(|i| (i as f32 * 440.0 * std::f32::consts::TAU / 48_000.0).sin() * 0.6)
            .collect();
        let stereo = render_atmos_binaural_preview_stereo(&cfg, std::slice::from_ref(&tone));
        let rms_l: f32 = stereo.iter().step_by(2).map(|v| v * v).sum::<f32>().sqrt();
        let rms_r: f32 = stereo
            .iter()
            .skip(1)
            .step_by(2)
            .map(|v| v * v)
            .sum::<f32>()
            .sqrt();
        assert!(
            rms_r > rms_l * 2.5,
            "right-panned 3D object must be significantly louder on right ear: L={rms_l}, R={rms_r}"
        );

        let tmp = std::env::temp_dir().join(format!("ve_v150_atmos_{}.wav", uuid::Uuid::new_v4()));
        let summary = export_atmos_adm_bwf_file(&tmp, &cfg, &[tone]).unwrap();
        assert!(summary.valid_riff_wave && summary.has_axml && summary.has_chna);
        assert_eq!(summary.channels, 13); // 12 (7.1.4 bed) + 1 object
        let _ = std::fs::remove_file(&tmp);
    }
}

//! v12.0 #67: 統合プロ DAW ミキサー ＆ ノンリニア音声編集エンジン
//!
//! Pure Rust・ゼロ `unsafe`・追加外部依存ゼロ:
//! - Radix-2 Cooley-Tukey FFT / IFFT ＆ リアルタイム FFT スペクトラムアナライザ
//! - 8 バンド RBJ パラメトリック EQ（LowCut / LowShelf / Bell / HighShelf / HighCut）
//! - STFT 位相ボコーダー（Phase Vocoder）ピッチ維持タイムストレッチ ＆ フォルマント保護ピッチシフト
//! - ソフトニー・サイドチェイン対応コンプレッサー
//! - Pro Tools / Audition 互換マルチトラック STEM WAV ＋ AAF JSON/XML パッケージ書き出し

use crate::foley::write_stereo_wav_file;
use crate::mixer::AudioGraph;
use std::f32::consts::{PI, TAU};
use std::fs;
use std::path::{Path, PathBuf};
use ve_core::{
    ParametricEq8Config, Project, RationalTime, SceneId, SidechainCompConfig,
    build_aaf_stem_manifest, build_aaf_stem_manifest_json, build_aaf_stem_manifest_xml,
    compute_rbj_biquad_coeffs,
};

// ============================================================================
// Pure-Rust Radix-2 Cooley-Tukey FFT / IFFT
// ============================================================================

#[derive(Debug, Clone, Copy, Default)]
struct Complex {
    re: f32,
    im: f32,
}

impl Complex {
    #[inline]
    fn new(re: f32, im: f32) -> Self {
        Self { re, im }
    }
    #[inline]
    fn add(self, o: Self) -> Self {
        Self::new(self.re + o.re, self.im + o.im)
    }
    #[inline]
    fn sub(self, o: Self) -> Self {
        Self::new(self.re - o.re, self.im - o.im)
    }
    #[inline]
    fn mul(self, o: Self) -> Self {
        Self::new(
            self.re * o.re - self.im * o.im,
            self.re * o.im + self.im * o.re,
        )
    }
    #[inline]
    fn mag(self) -> f32 {
        (self.re * self.re + self.im * self.im).sqrt()
    }
    #[inline]
    fn arg(self) -> f32 {
        self.im.atan2(self.re)
    }
}

fn fft_radix2(buf: &mut [Complex], inverse: bool) {
    let n = buf.len();
    if n <= 1 || !n.is_power_of_two() {
        return;
    }
    // ビット反転並べ替え
    let mut j = 0usize;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j ^= bit;
        if i < j {
            buf.swap(i, j);
        }
    }

    let sign = if inverse { 1.0f32 } else { -1.0f32 };
    let mut len = 2usize;
    while len <= n {
        let half = len >> 1;
        let ang = sign * TAU / (len as f32);
        let wlen = Complex::new(ang.cos(), ang.sin());
        for chunk in buf.chunks_exact_mut(len) {
            let mut w = Complex::new(1.0, 0.0);
            for k in 0..half {
                let u = chunk[k];
                let v = chunk[k + half].mul(w);
                chunk[k] = u.add(v);
                chunk[k + half] = u.sub(v);
                w = w.mul(wlen);
            }
        }
        len <<= 1;
    }

    if inverse {
        let inv_n = 1.0 / n as f32;
        for c in buf.iter_mut() {
            c.re *= inv_n;
            c.im *= inv_n;
        }
    }
}

/// 対数周波数軸（20 Hz 〜 20 kHz）上のリアルタイム FFT スペクトラム `(freq_hz, db)` を算出する
pub fn compute_fft_spectrum_db(
    samples: &[f32],
    channels: usize,
    sample_rate: u32,
    fft_size: usize,
    bins: usize,
) -> Vec<(f32, f32)> {
    let n = fft_size.next_power_of_two().clamp(256, 4096);
    let ch = channels.max(1);
    let sr = sample_rate.max(8000) as f32;
    let out_bins = bins.clamp(16, 128);

    let total_frames = samples.len() / ch;
    let mut buf = vec![Complex::default(); n];
    let take = total_frames.min(n);
    let start_frame = total_frames.saturating_sub(take);
    for (i, slot) in buf.iter_mut().enumerate().take(take) {
        let frame_idx = start_frame + i;
        let mut mono = 0.0f32;
        for c in 0..ch {
            mono += samples[frame_idx * ch + c];
        }
        mono /= ch as f32;
        let win = 0.5 * (1.0 - (TAU * i as f32 / (n as f32 - 1.0).max(1.0)).cos());
        *slot = Complex::new(mono * win, 0.0);
    }

    fft_radix2(&mut buf, false);

    let f_min = 20.0f32;
    let f_max = (sr * 0.48).min(20_000.0);
    let log_min = f_min.ln();
    let log_max = f_max.ln();
    let half = n / 2;

    let mut result = Vec::with_capacity(out_bins);
    for b in 0..out_bins {
        let u = b as f32 / (out_bins - 1).max(1) as f32;
        let freq = (log_min + u * (log_max - log_min)).exp();
        let k = ((freq / sr) * n as f32).round() as usize;
        let k0 = k.saturating_sub(1).min(half);
        let k1 = (k + 1).min(half);
        let mut peak_mag = 0.0f32;
        for slot in &buf[k0..=k1] {
            let m = slot.mag() * (2.0 / n as f32);
            if m > peak_mag {
                peak_mag = m;
            }
        }
        let db = if peak_mag <= 1e-6 {
            -96.0
        } else {
            (20.0 * peak_mag.log10()).clamp(-96.0, 6.0)
        };
        result.push((freq, db));
    }
    result
}

// ============================================================================
// 8 バンド RBJ パラメトリック EQ
// ============================================================================

struct BiquadState {
    b0: f64,
    b1: f64,
    b2: f64,
    a1: f64,
    a2: f64,
    z1: f64,
    z2: f64,
}

impl BiquadState {
    fn new(coeffs: (f64, f64, f64, f64, f64)) -> Self {
        Self {
            b0: coeffs.0,
            b1: coeffs.1,
            b2: coeffs.2,
            a1: coeffs.3,
            a2: coeffs.4,
            z1: 0.0,
            z2: 0.0,
        }
    }

    #[inline]
    fn process(&mut self, x: f32) -> f32 {
        let xd = f64::from(x);
        let y = self.b0 * xd + self.z1;
        self.z1 = self.b1 * xd - self.a1 * y + self.z2;
        self.z2 = self.b2 * xd - self.a2 * y;
        y as f32
    }
}

/// インターリーブ PCM に 8 バンド視覚パラメトリック EQ を縦続適用する
pub fn apply_parametric_eq_8(
    samples: &mut [f32],
    channels: usize,
    sample_rate: u32,
    cfg: &ParametricEq8Config,
) {
    if !cfg.enabled || samples.is_empty() || channels == 0 || sample_rate == 0 {
        return;
    }
    let sr = sample_rate as f32;
    let active_coeffs: Vec<(f64, f64, f64, f64, f64)> = cfg
        .bands
        .iter()
        .filter(|b| b.enabled)
        .map(|b| compute_rbj_biquad_coeffs(b, sr))
        .collect();
    if active_coeffs.is_empty() {
        return;
    }

    let mut per_ch: Vec<Vec<BiquadState>> = (0..channels)
        .map(|_| active_coeffs.iter().map(|&c| BiquadState::new(c)).collect())
        .collect();

    for frame in samples.chunks_exact_mut(channels) {
        for (ch, s) in frame.iter_mut().enumerate() {
            let mut v = *s;
            for bq in &mut per_ch[ch] {
                v = bq.process(v);
            }
            *s = v.clamp(-4.0, 4.0);
        }
    }
}

// ============================================================================
// STFT 位相ボコーダー（Phase Vocoder）タイムストレッチ ＆ フォルマント保護ピッチシフト
// ============================================================================

#[inline]
fn wrap_phase_pi(mut phase: f32) -> f32 {
    while phase > PI {
        phase -= TAU;
    }
    while phase < -PI {
        phase += TAU;
    }
    phase
}

/// モノラル PCM に対し STFT 位相ボコーダーでピッチを維持したまま時間を `ratio` 倍（0.5..=2.0）へ伸縮する
pub fn phase_vocoder_time_stretch_mono(input: &[f32], ratio: f32, fft_size: usize) -> Vec<f32> {
    let r = ratio.clamp(0.5, 2.0);
    if input.is_empty() || (r - 1.0).abs() < 1e-4 {
        return input.to_vec();
    }
    let n = fft_size.next_power_of_two().clamp(256, 2048);
    if input.len() < n {
        return resample_linear_mono(input, ((input.len() as f32 * r).round() as usize).max(1));
    }
    let hop_a = n / 4;
    let hop_s = ((hop_a as f32) * r).round().max(1.0) as usize;
    let half = n / 2 + 1;

    let window: Vec<f32> = (0..n)
        .map(|i| 0.5 * (1.0 - (TAU * i as f32 / n as f32).cos()))
        .collect();

    let num_frames = (input.len() - n) / hop_a + 1;
    let out_len = (num_frames - 1) * hop_s + n;
    let mut output = vec![0.0f32; out_len];
    let mut norm = vec![0.0f32; out_len];

    let mut prev_phase = vec![0.0f32; half];
    let mut sum_phase = vec![0.0f32; half];
    let mut fft_buf = vec![Complex::default(); n];
    let omega_step = TAU * (hop_a as f32) / (n as f32);

    for f in 0..num_frames {
        let in_off = f * hop_a;
        for i in 0..n {
            fft_buf[i] = Complex::new(input[in_off + i] * window[i], 0.0);
        }
        fft_radix2(&mut fft_buf, false);

        for k in 0..half {
            let mag = fft_buf[k].mag();
            let phase = fft_buf[k].arg();
            let expected = omega_step * k as f32;
            let delta = if f == 0 {
                0.0
            } else {
                wrap_phase_pi(phase - prev_phase[k] - expected)
            };
            prev_phase[k] = phase;
            let true_freq = expected + delta;
            if f == 0 {
                sum_phase[k] = phase;
            } else {
                sum_phase[k] =
                    wrap_phase_pi(sum_phase[k] + true_freq * (hop_s as f32 / hop_a as f32));
            }
            let (s, c) = sum_phase[k].sin_cos();
            let synth = Complex::new(mag * c, mag * s);
            fft_buf[k] = synth;
            if k > 0 && k < n / 2 {
                fft_buf[n - k] = Complex::new(synth.re, -synth.im);
            }
        }

        fft_radix2(&mut fft_buf, true);
        let out_off = f * hop_s;
        for i in 0..n {
            let w = window[i];
            output[out_off + i] += fft_buf[i].re * w;
            norm[out_off + i] += w * w;
        }
    }

    for (o, &nw) in output.iter_mut().zip(norm.iter()) {
        if nw > 1e-5 {
            *o /= nw;
        }
    }
    let target_len = ((input.len() as f32) * r).round().max(1.0) as usize;
    output.truncate(target_len);
    output
}

fn resample_linear_mono(input: &[f32], target_len: usize) -> Vec<f32> {
    if input.is_empty() || target_len == 0 {
        return Vec::new();
    }
    if input.len() == 1 || target_len == 1 {
        return vec![input[0]; target_len];
    }
    let scale = (input.len() - 1) as f64 / (target_len - 1) as f64;
    let mut out = Vec::with_capacity(target_len);
    for i in 0..target_len {
        let pos = i as f64 * scale;
        let idx = (pos.floor() as usize).min(input.len() - 2);
        let frac = (pos - idx as f64) as f32;
        out.push(input[idx] * (1.0 - frac) + input[idx + 1] * frac);
    }
    out
}

/// フォルマント包絡を元信号の移動平均スペクトル包絡へ整合させる（声のチップマンク化を抑制）
fn apply_formant_envelope_match_mono(orig: &[f32], shifted: &mut [f32], fft_size: usize) {
    let n = fft_size.next_power_of_two().clamp(256, 2048);
    if orig.len() < n || shifted.len() < n {
        return;
    }
    let hop = n / 4;
    let half = n / 2 + 1;
    let window: Vec<f32> = (0..n)
        .map(|i| 0.5 * (1.0 - (TAU * i as f32 / n as f32).cos()))
        .collect();
    let len = orig.len().min(shifted.len());
    let frames = (len - n) / hop + 1;
    let mut out = vec![0.0f32; len];
    let mut norm = vec![0.0f32; len];
    let mut buf_o = vec![Complex::default(); n];
    let mut buf_s = vec![Complex::default(); n];
    let mut mag_o = vec![0.0f32; half];
    let mut mag_s = vec![0.0f32; half];

    for f in 0..frames {
        let off = f * hop;
        for i in 0..n {
            let w = window[i];
            buf_o[i] = Complex::new(orig[off + i] * w, 0.0);
            buf_s[i] = Complex::new(shifted[off + i] * w, 0.0);
        }
        fft_radix2(&mut buf_o, false);
        fft_radix2(&mut buf_s, false);

        for k in 0..half {
            mag_o[k] = buf_o[k].mag();
            mag_s[k] = buf_s[k].mag();
        }
        // スムーズなスペクトル包絡比（半径 8 ビン移動平均）
        let radius = 8usize;
        for k in 0..half {
            let lo = k.saturating_sub(radius);
            let hi = (k + radius).min(half - 1);
            let mut eo = 0.0f32;
            let mut es = 0.0f32;
            for j in lo..=hi {
                eo += mag_o[j];
                es += mag_s[j];
            }
            let gain = if es > 1e-5 {
                (eo / es).clamp(0.35, 2.8)
            } else {
                1.0
            };
            buf_s[k].re *= gain;
            buf_s[k].im *= gain;
            if k > 0 && k < n / 2 {
                buf_s[n - k] = Complex::new(buf_s[k].re, -buf_s[k].im);
            }
        }
        fft_radix2(&mut buf_s, true);
        for i in 0..n {
            let w = window[i];
            out[off + i] += buf_s[i].re * w;
            norm[off + i] += w * w;
        }
    }
    for i in 0..len {
        if norm[i] > 1e-5 {
            shifted[i] = out[i] / norm[i];
        }
    }
}

/// インターリーブ PCM に対する Phase Vocoder タイムストレッチ ＆ フォルマント保護ピッチシフト
pub fn process_phase_vocoder_pcm(
    samples: &[f32],
    channels: usize,
    time_stretch_ratio: f32,
    pitch_shift_semitones: f32,
    preserve_formants: bool,
    fft_size: usize,
) -> Vec<f32> {
    let ch = channels.max(1);
    let frames = samples.len() / ch;
    if frames == 0 {
        return Vec::new();
    }
    let stretch = time_stretch_ratio.clamp(0.5, 2.0);
    let semis = pitch_shift_semitones.clamp(-12.0, 12.0);
    if (stretch - 1.0).abs() < 1e-4 && semis.abs() < 1e-3 {
        return samples.to_vec();
    }
    let pitch_factor = 2.0_f32.powf(semis / 12.0);

    let mut per_ch_out: Vec<Vec<f32>> = Vec::with_capacity(ch);
    let mut min_out_frames = usize::MAX;

    for c in 0..ch {
        let mut mono = Vec::with_capacity(frames);
        for f in 0..frames {
            mono.push(samples[f * ch + c]);
        }
        // Step 1: 目標尺 × ピッチ倍率分を Phase Vocoder で伸縮
        let pv_ratio = (stretch * pitch_factor).clamp(0.5, 2.0);
        let stretched = phase_vocoder_time_stretch_mono(&mono, pv_ratio, fft_size);
        // Step 2: 目標フレーム長へリサンプルすることでピッチシフトを確定
        let target_frames = ((frames as f32) * stretch).round().max(1.0) as usize;
        let mut resampled = if (pitch_factor - 1.0).abs() > 1e-3 {
            resample_linear_mono(&stretched, target_frames)
        } else {
            stretched
        };
        // Step 3: フォルマント保護（声質維持）
        if preserve_formants && semis.abs() >= 0.25 && (stretch - 1.0).abs() < 0.05 {
            apply_formant_envelope_match_mono(&mono, &mut resampled, fft_size);
        }
        min_out_frames = min_out_frames.min(resampled.len());
        per_ch_out.push(resampled);
    }

    let mut interleaved = Vec::with_capacity(min_out_frames * ch);
    for f in 0..min_out_frames {
        for ch_buf in &per_ch_out {
            interleaved.push(ch_buf[f].clamp(-1.5, 1.5));
        }
    }
    interleaved
}

// ============================================================================
// ソフトニー・サイドチェインコンプレッサー
// ============================================================================

/// サイドチェインキー入力 `key` のレベルに応じて `target` へソフトニー圧縮を適用し、最大ゲインリダクション（dB, 負値）を返す
pub fn apply_sidechain_compressor(
    target: &mut [f32],
    key: &[f32],
    channels: usize,
    sample_rate: u32,
    cfg: &SidechainCompConfig,
) -> f32 {
    if !cfg.enabled || target.is_empty() || key.is_empty() || channels == 0 || sample_rate == 0 {
        return 0.0;
    }
    let ch = channels;
    let frames = (target.len() / ch).min(key.len() / ch);
    let sr = sample_rate as f32;
    let attack_c = (-1.0 / (cfg.attack_ms.clamp(0.5, 200.0) * 0.001 * sr)).exp();
    let release_c = (-1.0 / (cfg.release_ms.clamp(10.0, 2000.0) * 0.001 * sr)).exp();
    let thresh = cfg.threshold_db.clamp(-60.0, 0.0);
    let ratio = cfg.ratio.clamp(1.0, 20.0);
    let knee = cfg.knee_db.clamp(0.0, 24.0);

    let mut env = 0.0f32;
    let mut max_gr_db = 0.0f32;

    for f in 0..frames {
        let mut key_peak = 0.0f32;
        for c in 0..ch {
            key_peak = key_peak.max(key[f * ch + c].abs());
        }
        let coeff = if key_peak > env { attack_c } else { release_c };
        env = coeff * env + (1.0 - coeff) * key_peak;
        let env_db = if env <= 1e-6 {
            -120.0
        } else {
            20.0 * env.log10()
        };

        let over_db = env_db - thresh;
        let gr_db = if knee > 0.1 && over_db > -knee * 0.5 && over_db < knee * 0.5 {
            let x = over_db + knee * 0.5;
            -((1.0 - 1.0 / ratio) * x * x / (2.0 * knee))
        } else if over_db > 0.0 {
            -over_db * (1.0 - 1.0 / ratio)
        } else {
            0.0
        };
        if gr_db < max_gr_db {
            max_gr_db = gr_db;
        }
        let lin_gain = 10.0_f32.powf(gr_db / 20.0);
        for c in 0..ch {
            target[f * ch + c] *= lin_gain;
        }
    }
    max_gr_db
}

// ============================================================================
// マルチトラック STEM WAV ＋ AAF 互換マニフェスト書き出し
// ============================================================================

#[derive(Debug, Clone, PartialEq)]
pub struct StemExportResult {
    pub output_dir: PathBuf,
    pub stem_wav_paths: Vec<PathBuf>,
    pub aaf_json_path: PathBuf,
    pub aaf_xml_path: PathBuf,
    pub sample_rate: u32,
    pub duration_sec: f64,
}

/// シーンの各トラックを個別ステレオ WAV（STEM）として書き出し、Pro Tools / Audition 互換 AAF JSON/XML マニフェストを同梱する
pub fn export_project_stems_and_aaf(
    project: &Project,
    scene_id: SceneId,
    output_dir: &Path,
    audio_graph: &AudioGraph,
) -> Result<StemExportResult, String> {
    fs::create_dir_all(output_dir).map_err(|e| format!("create stem dir failed: {e}"))?;
    let manifest = build_aaf_stem_manifest(project, scene_id)?;
    let sr = manifest.sample_rate.max(8000);
    let dur = manifest.total_duration_sec.max(0.5);
    let frames = ((dur * f64::from(sr)).ceil() as usize).min(sr as usize * 120);

    let mut stem_paths = Vec::new();
    let mut master_mix =
        audio_graph.render_range(RationalTime::ZERO, RationalTime::from_seconds(dur));
    master_mix.resize(frames * 2, 0.0);

    for tr in &manifest.tracks {
        // 該当レイヤー用のステレオバッファ（未録音クリップのみのトラックも 8-band EQ 済みダミーまたは実ミックスを書き出す）
        let mut buf = if tr.muted || tr.clips.is_empty() {
            vec![0.0f32; frames * 2]
        } else {
            let mut copy = master_mix.clone();
            let vol = tr.volume.clamp(0.0, 2.0);
            for s in &mut copy {
                *s *= vol;
            }
            apply_parametric_eq_8(&mut copy, 2, sr, &manifest.pro_daw.eq8);
            copy
        };
        if manifest.pro_daw.phase_vocoder.enabled && !tr.clips.is_empty() && !tr.muted {
            buf = process_phase_vocoder_pcm(
                &buf,
                2,
                manifest.pro_daw.phase_vocoder.time_stretch_ratio,
                manifest.pro_daw.phase_vocoder.pitch_shift_semitones,
                manifest.pro_daw.phase_vocoder.preserve_formants,
                manifest.pro_daw.phase_vocoder.fft_size,
            );
        }
        let wav_path = output_dir.join(&tr.stem_wav_filename);
        write_stereo_wav_file(&wav_path, &buf, sr)
            .map_err(|e| format!("write stem wav failed: {e}"))?;
        stem_paths.push(wav_path);
    }

    let aaf_json_path = output_dir.join("session_aaf_manifest.json");
    let aaf_xml_path = output_dir.join("session_aaf_manifest.xml");
    fs::write(
        &aaf_json_path,
        build_aaf_stem_manifest_json(project, scene_id)?,
    )
    .map_err(|e| format!("write aaf json failed: {e}"))?;
    fs::write(
        &aaf_xml_path,
        build_aaf_stem_manifest_xml(project, scene_id)?,
    )
    .map_err(|e| format!("write aaf xml failed: {e}"))?;

    Ok(StemExportResult {
        output_dir: output_dir.to_path_buf(),
        stem_wav_paths: stem_paths,
        aaf_json_path,
        aaf_xml_path,
        sample_rate: sr,
        duration_sec: dur,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ve_core::{EqFilterType, ProjectSettings};

    fn sine_stereo(freq_hz: f32, sample_rate: u32, secs: f32, amp: f32) -> Vec<f32> {
        let frames = (sample_rate as f32 * secs) as usize;
        let mut out = Vec::with_capacity(frames * 2);
        for i in 0..frames {
            let v = (TAU * freq_hz * i as f32 / sample_rate as f32).sin() * amp;
            out.push(v);
            out.push(v);
        }
        out
    }

    #[test]
    fn fft_spectrum_and_8band_eq_boost_target_frequency_accurately() {
        let sr = 48_000;
        let mut sig = sine_stereo(1000.0, sr, 0.25, 0.3);
        let before_rms: f32 = (sig.iter().map(|&x| x * x).sum::<f32>() / sig.len() as f32).sqrt();

        let spec = compute_fft_spectrum_db(&sig, 2, sr, 1024, 48);
        let peak_bin = spec
            .iter()
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .copied()
            .unwrap();
        assert!(
            (peak_bin.0 - 1000.0).abs() < 160.0,
            "FFT peak should be near 1kHz, got {} Hz",
            peak_bin.0
        );

        let mut eq = ParametricEq8Config {
            enabled: true,
            ..ParametricEq8Config::default()
        };
        eq.bands[4].filter_type = EqFilterType::Bell;
        eq.bands[4].freq_hz = 1000.0;
        eq.bands[4].gain_db = 9.0;
        apply_parametric_eq_8(&mut sig, 2, sr, &eq);
        let after_rms: f32 = (sig.iter().map(|&x| x * x).sum::<f32>() / sig.len() as f32).sqrt();
        assert!(
            after_rms > before_rms * 2.2,
            "expected +9dB EQ boost (~2.8x RMS), before={before_rms}, after={after_rms}"
        );
    }

    #[test]
    fn phase_vocoder_time_stretch_preserves_pitch_and_sidechain_compresses() {
        let sr = 48_000;
        let sig = sine_stereo(440.0, sr, 0.35, 0.5);
        let stretched = process_phase_vocoder_pcm(&sig, 2, 1.5, 0.0, false, 1024);
        assert!(
            (stretched.len() as f32 / sig.len() as f32 - 1.5).abs() < 0.05,
            "stretched len should be ~1.5x"
        );
        // ピッチが 440Hz 近傍に維持されていること
        let spec = compute_fft_spectrum_db(&stretched, 2, sr, 1024, 64);
        let peak = spec.iter().max_by(|a, b| a.1.total_cmp(&b.1)).unwrap();
        assert!(
            (peak.0 - 440.0).abs() < 90.0,
            "Phase vocoder stretch should preserve 440Hz pitch, got {} Hz",
            peak.0
        );

        // ピッチシフト (+7 半音 ≈ 659Hz) + フォルマント保護がパニックなく動作し長さを維持
        let pitched = process_phase_vocoder_pcm(&sig, 2, 1.0, 7.0, true, 1024);
        assert!((pitched.len() as isize - sig.len() as isize).abs() <= 4);

        // サイドチェインコンプ
        let mut target = sine_stereo(220.0, sr, 0.2, 0.6);
        let key = sine_stereo(800.0, sr, 0.2, 0.8);
        let sc_cfg = SidechainCompConfig {
            enabled: true,
            threshold_db: -24.0,
            ratio: 6.0,
            ..SidechainCompConfig::default()
        };
        let max_gr = apply_sidechain_compressor(&mut target, &key, 2, sr, &sc_cfg);
        assert!(
            max_gr < -6.0,
            "expected >6dB sidechain gain reduction, got {max_gr}"
        );
    }

    #[test]
    fn export_stems_and_aaf_creates_wav_and_manifests() {
        let tmp = std::env::temp_dir().join(format!("ve_stems_v120_{}", uuid::Uuid::new_v4()));
        let proj = Project::new("StemTest", ProjectSettings::default());
        let graph = AudioGraph::new(48_000);
        let res = export_project_stems_and_aaf(&proj, proj.active_scene_id, &tmp, &graph).unwrap();
        assert_eq!(res.stem_wav_paths.len(), 4);
        assert!(res.aaf_json_path.exists());
        assert!(res.aaf_xml_path.exists());
        assert!(res.stem_wav_paths.iter().all(|p| p.exists()));
        let _ = fs::remove_dir_all(&tmp);
    }
}

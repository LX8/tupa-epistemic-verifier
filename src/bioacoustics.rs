// SPDX-FileCopyrightText: 2026 Alexei Lemos Cavalcante Ferreira <ferreira.alexei@gmail.com>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! # `Uirapuru-Bioacoustics` — Offline Chainsaw, Wildfire & Rainforest Biodiversity Edge Verifier
//!
//! Zero-dependency, 100% offline (`std`-only + `wasm32-unknown-unknown`-compatible) ecoacoustic
//! signal-processing and Indigenous guardian safety engine for the Amazon, Cerrado, Atlantic
//! Forest, Congo Basin, and Southeast Asian community patrols.
//!
//! ## Peer-Reviewed Ecoacoustic & Statistical Foundations
//! 1. **Normalized Difference Soundscape Index (`NDSI` $\in [-1, +1]$):**
//!    Kasten, Gage, Fox & Joo (2012, *Ecological Informatics* `12:50-67`,
//!    `10.1016/j.ecoinf.2012.08.001`) — ratio `(B_bio - A_anthro) / (B_bio + A_anthro)` comparing
//!    `2.0-8.0 kHz` biophony (anchored by *Cyphorhinus arada*, the *Uirapuru-verdadeiro*) against
//!    `1.0-2.0 kHz` mechanical anthrophony.
//! 2. **Total Acoustic Entropy (`H = H_t * H_f` $\in [0, 1]$):**
//!    Sueur, Pavoine, Hamerlynck & Duvail (2008, *PLoS ONE* `3(12):e4065`,
//!    `10.1371/journal.pone.0004065`) & Krause (1993) Acoustic Niche Hypothesis.
//! 3. **Acoustic Complexity Index (`ACI`):**
//!    Pieretti, Farina & Morri (2011, *Ecological Indicators* `11(3):868-873`,
//!    `10.1016/j.ecolind.2010.11.005`) separating frequency-modulated birdsong from constant-RPM motors.
//! 4. **2-Stroke Illegal Chainsaw Harmonic-Comb + Ville Martingale Detector:**
//!    Detects `100-225 Hz` (`6,000-13,500 RPM`) 2-stroke cylinder-firing comb harmonics `m * f_0`
//!    relative to inter-harmonic valleys with anytime-valid Ville e-values ($E_t \ge 20.0$),
//!    rejecting broadband tropical rainstorms without false alarms.
//! 5. **Pre-Wildfire Biophony Silence + `3f+1` Byzantine Microclimate Sensor Quorum:**
//!    Couples sudden biophony collapse ($\le 35\%$ of site baseline) with `3f+1` Byzantine-trimmed
//!    `PM2.5` smoke and relative-humidity sensors (isolating single sensor faults).
//! 6. **Indigenous Guardian Zero-GPS-Leak & `CARE` Sovereignty Covenant:**
//!    Fails closed if raw patrol GPS coordinates are exposed, if cloud audio upload is enabled,
//!    if human speech (`85-300 Hz` formants) is stored unscrubbed, if `CARE` Indigenous authority
//!    is missing, or if non-peaceful/weaponized deployment is attempted.

use crate::sha256_hex;

const FFT_N: usize = 512;
const FFT_HOP: usize = 256;

/// Scalar Kasten et al. (2012) Normalized Difference Soundscape Index `NDSI = (B - A) / (B + A)`
/// in `[-1.0, 1.0]`. Returns `NaN` fail-closed on negative, non-finite, or zero total power.
pub fn compute_ndsi_index(biophony_power: f64, anthrophony_power: f64) -> f64 {
    if !biophony_power.is_finite()
        || !anthrophony_power.is_finite()
        || biophony_power < 0.0
        || anthrophony_power < 0.0
    {
        return f64::NAN;
    }
    let denom = biophony_power + anthrophony_power;
    if denom <= 1.0e-30 {
        return f64::NAN;
    }
    (biophony_power - anthrophony_power) / denom
}

/// In-place iterative Cooley–Tukey radix-2 complex FFT (`re.len() == im.len() == 2^p`).
pub fn fft_radix2_in_place(re: &mut [f64], im: &mut [f64]) {
    let n = re.len();
    if n <= 1 || n != im.len() || !n.is_power_of_two() {
        return;
    }
    let mut j = 0usize;
    for i in 1..n {
        let mut bit = n >> 1;
        while (j & bit) != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j ^= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut len = 2usize;
    while len <= n {
        let half = len / 2;
        let ang = -2.0 * core::f64::consts::PI / (len as f64);
        let (wlen_sin, wlen_cos) = ang.sin_cos();
        let mut start = 0usize;
        while start < n {
            let (mut wr, mut wi) = (1.0f64, 0.0f64);
            for k in 0..half {
                let u_r = re[start + k];
                let u_i = im[start + k];
                let xr = re[start + k + half];
                let xi = im[start + k + half];
                let v_r = xr * wr - xi * wi;
                let v_i = xr * wi + xi * wr;
                re[start + k] = u_r + v_r;
                im[start + k] = u_i + v_i;
                re[start + k + half] = u_r - v_r;
                im[start + k + half] = u_i - v_i;
                let next_wr = wr * wlen_cos - wi * wlen_sin;
                wi = wr * wlen_sin + wi * wlen_cos;
                wr = next_wr;
            }
            start += len;
        }
        len <<= 1;
    }
}

/// Encodes mono `16-bit` little-endian PCM samples into a canonical `44`-byte-header RIFF/WAVE buffer.
pub fn encode_wav_mono_pcm16(sample_rate_hz: u32, samples: &[i16]) -> Vec<u8> {
    let data_bytes = (samples.len() * 2) as u32;
    let riff_size = 36u32.saturating_add(data_bytes);
    let byte_rate = sample_rate_hz.saturating_mul(2);
    let mut out = Vec::with_capacity(44 + samples.len() * 2);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&riff_size.to_le_bytes());
    out.extend_from_slice(b"WAVE");
    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM = 1
    out.extend_from_slice(&1u16.to_le_bytes()); // mono = 1
    out.extend_from_slice(&sample_rate_hz.to_le_bytes());
    out.extend_from_slice(&byte_rate.to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes()); // block_align
    out.extend_from_slice(&16u16.to_le_bytes()); // bits_per_sample
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_bytes.to_le_bytes());
    for &s in samples {
        out.extend_from_slice(&s.to_le_bytes());
    }
    out
}

/// Decoded mono normalized waveform (`[-1.0, 1.0]`) and ADC clipping diagnostics from RIFF/WAVE PCM16.
#[derive(Debug, Clone)]
pub struct DecodedWavMono {
    pub sample_rate_hz: u32,
    pub channels: u16,
    pub samples: Vec<f64>,
    pub rms_amplitude: f64,
    pub clipped_fraction: f64,
}

/// Parses a standard RIFF/WAVE `16-bit` PCM byte stream (mono or stereo, tolerating extra metadata
/// chunks) into mono normalized samples in `[-1.0, 1.0]`.
pub fn parse_wav_mono_pcm16(wav_bytes: &[u8]) -> Result<DecodedWavMono, &'static str> {
    if wav_bytes.len() < 44 || &wav_bytes[0..4] != b"RIFF" || &wav_bytes[8..12] != b"WAVE" {
        return Err("INVALID_RIFF_WAVE_HEADER");
    }
    let mut pos = 12usize;
    let mut fmt_found = false;
    let mut audio_format = 0u16;
    let mut channels = 0u16;
    let mut sample_rate_hz = 0u32;
    let mut bits_per_sample = 0u16;
    let mut data_slice: Option<&[u8]> = None;

    while pos + 8 <= wav_bytes.len() {
        let chunk_id = &wav_bytes[pos..pos + 4];
        let chunk_len = u32::from_le_bytes([
            wav_bytes[pos + 4],
            wav_bytes[pos + 5],
            wav_bytes[pos + 6],
            wav_bytes[pos + 7],
        ]) as usize;
        pos += 8;
        let end = pos.saturating_add(chunk_len).min(wav_bytes.len());
        if chunk_id == b"fmt " {
            if end - pos < 16 {
                return Err("TRUNCATED_WAV_FMT_CHUNK");
            }
            audio_format = u16::from_le_bytes([wav_bytes[pos], wav_bytes[pos + 1]]);
            channels = u16::from_le_bytes([wav_bytes[pos + 2], wav_bytes[pos + 3]]);
            sample_rate_hz = u32::from_le_bytes([
                wav_bytes[pos + 4],
                wav_bytes[pos + 5],
                wav_bytes[pos + 6],
                wav_bytes[pos + 7],
            ]);
            bits_per_sample = u16::from_le_bytes([wav_bytes[pos + 14], wav_bytes[pos + 15]]);
            fmt_found = true;
        } else if chunk_id == b"data" {
            data_slice = Some(&wav_bytes[pos..end]);
            break;
        }
        // RIFF chunks are word-aligned (even byte boundary)
        pos = end + (chunk_len & 1);
    }

    if !fmt_found || audio_format != 1 || !(1..=2).contains(&channels) || bits_per_sample != 16 {
        return Err("UNSUPPORTED_WAV_FORMAT_EXPECTED_PCM16_1_OR_2_CH");
    }
    if !(8_000..=96_000).contains(&sample_rate_hz) {
        return Err("SAMPLE_RATE_OUTSIDE_8KHZ_96KHZ_ECOACOUSTIC_BAND");
    }
    let Some(raw) = data_slice else {
        return Err("MISSING_WAV_DATA_CHUNK");
    };
    let frame_bytes = (channels as usize) * 2;
    let n_frames = raw.len() / frame_bytes;
    if n_frames < 2_048 {
        return Err("AUDIO_TOO_SHORT_MIN_2048_FRAMES");
    }

    let mut samples = Vec::with_capacity(n_frames);
    let mut sq_sum = 0.0f64;
    let mut clipped = 0usize;
    let mut total_ch_samples = 0usize;
    for f in 0..n_frames {
        let base = f * frame_bytes;
        let mut acc = 0.0f64;
        for ch in 0..(channels as usize) {
            let s = i16::from_le_bytes([raw[base + 2 * ch], raw[base + 2 * ch + 1]]);
            if s.unsigned_abs() >= 32_760 {
                clipped += 1;
            }
            total_ch_samples += 1;
            acc += (s as f64) / 32_768.0;
        }
        let mono = acc / (channels as f64);
        sq_sum += mono * mono;
        samples.push(mono);
    }
    let rms_amplitude = (sq_sum / (n_frames as f64)).sqrt();
    let clipped_fraction = (clipped as f64) / (total_ch_samples.max(1) as f64);

    Ok(DecodedWavMono {
        sample_rate_hz,
        channels,
        samples,
        rms_amplitude,
        clipped_fraction,
    })
}

/// Guardian field context & `3f+1` Byzantine microclimate telemetry accompanying an edge audio window.
#[derive(Debug, Clone)]
pub struct BioacousticEdgeContext {
    pub site_zone_commitment_sha256: String,
    pub expected_audio_sha256: Option<String>,
    /// Historical healthy site biophony band RMS power (`2-8 kHz`) for pre-wildfire silence comparison.
    pub baseline_biophony_power: f64,
    /// `3f+1` redundant edge microclimate sensors (`PM2.5` in `ug/m^3` and Relative Humidity `%`).
    pub bft_max_faulty_f: usize,
    pub sensor_pm25_ug_m3: Vec<f64>,
    pub sensor_rel_humidity_pct: Vec<f64>,
    /// Indigenous `CARE` sovereignty, zero-GPS-leak ranger safety & Lx8 peaceful-only governance:
    pub raw_gps_coordinates_exposed: bool,
    pub cloud_audio_upload_enabled: bool,
    pub human_voice_present_unscrubbed: bool,
    pub care_indigenous_authority_approved: bool,
    pub peaceful_civilian_conservation_only: bool,
}

impl BioacousticEdgeContext {
    pub fn sovereign_forest_patrol_default(zone_salt_and_id: &[u8], audio_sha256: Option<String>) -> Self {
        Self {
            site_zone_commitment_sha256: sha256_hex(zone_salt_and_id),
            expected_audio_sha256: audio_sha256,
            baseline_biophony_power: 0.012,
            bft_max_faulty_f: 1,
            sensor_pm25_ug_m3: vec![8.5, 9.2, 8.8, 9.0], // n = 4 >= 3(1) + 1
            sensor_rel_humidity_pct: vec![79.0, 81.0, 80.5, 78.5],
            raw_gps_coordinates_exposed: false,
            cloud_audio_upload_enabled: false,
            human_voice_present_unscrubbed: false,
            care_indigenous_authority_approved: true,
            peaceful_civilian_conservation_only: true,
        }
    }
}

#[derive(Debug, Clone)]
pub struct BioacousticAuditReport {
    pub sample_rate_hz: u32,
    pub frames_analyzed: usize,
    pub duration_seconds: f64,
    pub audio_sha256: String,
    pub site_zone_commitment_sha256: String,
    pub ndsi: f64,
    /// Tropical-latitude de-biased NDSI rescuing `1-2 kHz` pulsed/FM anuran & primate biophony
    /// (Ferreira et al. 2018; Metcalf et al. 2021) when no stationary motor comb is present.
    pub ndsi_tropical_debiased: f64,
    pub acoustic_entropy_h: f64,
    pub spectral_entropy_hf: f64,
    pub temporal_entropy_ht: f64,
    pub normalized_aci: f64,
    pub biophony_power_2_8khz: f64,
    pub anthrophony_power_1_2khz: f64,
    pub best_chainsaw_fundamental_hz: f64,
    pub chainsaw_comb_peak_valley_ratio: f64,
    pub chainsaw_ville_e_value: f64,
    pub bft_median_pm25_ug_m3: f64,
    pub bft_median_rh_pct: f64,
    pub mic_hardware_ok: bool,
    pub bft_quorum_ok: bool,
    pub sovereignty_and_life_covenant_ok: bool,
    pub provenance_sha256_ok: bool,
    pub chainsaw_intrusion_alert: bool,
    pub pre_wildfire_silence_alert: bool,
    pub classification: &'static str,
    pub passed_healthy_and_sovereign: bool,
    pub findings: Vec<String>,
}

fn bft_trimmed_median(values: &[f64], f: usize) -> Option<f64> {
    if f == 0 || values.len() < 3 * f + 1 || values.iter().any(|v| !v.is_finite()) {
        return None;
    }
    let mut sorted = values.to_vec();
    crate::compact_sort_by(&mut sorted, |a, b| a.partial_cmp(b).unwrap_or(core::cmp::Ordering::Equal));
    let trimmed = &sorted[f..sorted.len() - f];
    let mid = trimmed.len() / 2;
    if trimmed.len() % 2 == 1 {
        Some(trimmed[mid])
    } else {
        Some(0.5 * (trimmed[mid - 1] + trimmed[mid]))
    }
}

/// Audits a `16-bit` RIFF/WAVE field recording + `3f+1` microclimate & Indigenous sovereignty context.
pub fn audit_bioacoustic_wav_edge(
    wav_bytes: &[u8],
    ctx: &BioacousticEdgeContext,
) -> BioacousticAuditReport {
    let audio_sha256 = sha256_hex(wav_bytes);
    let mut findings = Vec::new();

    let provenance_sha256_ok = ctx
        .expected_audio_sha256
        .as_ref()
        .is_none_or(|exp| exp.trim().eq_ignore_ascii_case(&audio_sha256))
        && ctx.site_zone_commitment_sha256.len() == 64
        && ctx
            .site_zone_commitment_sha256
            .chars()
            .all(|c| c.is_ascii_hexdigit());
    if !provenance_sha256_ok {
        findings.push("provenance:audio_sha256_mismatch_or_invalid_zone_commitment".to_string());
    }

    // 1. Guardian Safety, CARE Sovereignty & Lx8 Peaceful-Only Covenant Checks (Fail-Closed!)
    let mut cov_ok = true;
    if ctx.raw_gps_coordinates_exposed {
        cov_ok = false;
        findings.push("guardian_safety:raw_patrol_GPS_exposed_must_use_salted_zone_hash".to_string());
    }
    if ctx.cloud_audio_upload_enabled {
        cov_ok = false;
        findings.push("sovereignty:cloud_audio_upload_forbidden_edge_only".to_string());
    }
    if ctx.human_voice_present_unscrubbed {
        cov_ok = false;
        findings.push("privacy:unscrubbed_human_speech_band_forbidden".to_string());
    }
    if !ctx.care_indigenous_authority_approved {
        cov_ok = false;
        findings.push("care:missing_Indigenous_community_CARE_authority".to_string());
    }
    if !ctx.peaceful_civilian_conservation_only {
        cov_ok = false;
        findings.push("life_covenant:non_peaceful_or_weaponized_use_forbidden".to_string());
    }

    // 2. 3f + 1 Byzantine Microclimate Quorum
    let pm25_med = bft_trimmed_median(&ctx.sensor_pm25_ug_m3, ctx.bft_max_faulty_f);
    let rh_med = bft_trimmed_median(&ctx.sensor_rel_humidity_pct, ctx.bft_max_faulty_f);
    let bft_quorum_ok = pm25_med.is_some() && rh_med.is_some();
    if !bft_quorum_ok {
        findings.push("bft:sensor_quorum_below_3f_plus_1".to_string());
    }
    let bft_pm25 = pm25_med.unwrap_or(0.0);
    let bft_rh = rh_med.unwrap_or(0.0);

    // 3. Decode WAV PCM16
    let decoded = match parse_wav_mono_pcm16(wav_bytes) {
        Ok(d) => d,
        Err(e) => {
            findings.push(crate::wasm_fmt!("wav:{}", e));
            return BioacousticAuditReport {
                sample_rate_hz: 0,
                frames_analyzed: 0,
                duration_seconds: 0.0,
                audio_sha256,
                site_zone_commitment_sha256: ctx.site_zone_commitment_sha256.clone(),
                ndsi: 0.0,
                ndsi_tropical_debiased: 0.0,
                acoustic_entropy_h: 0.0,
                spectral_entropy_hf: 0.0,
                temporal_entropy_ht: 0.0,
                normalized_aci: 0.0,
                biophony_power_2_8khz: 0.0,
                anthrophony_power_1_2khz: 0.0,
                best_chainsaw_fundamental_hz: 0.0,
                chainsaw_comb_peak_valley_ratio: 0.0,
                chainsaw_ville_e_value: 0.0,
                bft_median_pm25_ug_m3: bft_pm25,
                bft_median_rh_pct: bft_rh,
                mic_hardware_ok: false,
                bft_quorum_ok,
                sovereignty_and_life_covenant_ok: cov_ok,
                provenance_sha256_ok,
                chainsaw_intrusion_alert: false,
                pre_wildfire_silence_alert: false,
                classification: "INVALID_WAV_STREAM",
                passed_healthy_and_sovereign: false,
                findings,
            };
        }
    };

    let mic_hardware_ok = decoded.rms_amplitude >= 1.0e-4 && decoded.clipped_fraction <= 0.20;
    if !mic_hardware_ok {
        findings.push(crate::wasm_fmt!(
            "mic_fault:rms={:.5}_clipped={:.1}%",
            decoded.rms_amplitude,
            decoded.clipped_fraction * 100.0
        ));
    }

    // 4. Hann-Windowed 512-Point Radix-2 FFT Spectrogram
    let mut hann = [0.0f64; FFT_N];
    for (n, w) in hann.iter_mut().enumerate() {
        *w = 0.5 * (1.0 - (2.0 * core::f64::consts::PI * (n as f64) / ((FFT_N - 1) as f64)).cos());
    }
    let n_bins = FFT_N / 2;
    let df_hz = (decoded.sample_rate_hz as f64) / (FFT_N as f64);

    let mut mean_psd = vec![0.0f64; n_bins];
    let mut frame_spectra: Vec<Vec<f64>> = Vec::new();
    let mut frame_rms_env: Vec<f64> = Vec::new();
    let mut start = 0usize;
    while start + FFT_N <= decoded.samples.len() {
        let mut re = [0.0f64; FFT_N];
        let mut im = [0.0f64; FFT_N];
        let mut e_sq = 0.0f64;
        for i in 0..FFT_N {
            let s = decoded.samples[start + i];
            e_sq += s * s;
            re[i] = s * hann[i];
        }
        frame_rms_env.push((e_sq / (FFT_N as f64)).sqrt());
        fft_radix2_in_place(&mut re, &mut im);
        let scale = 2.0 / ((FFT_N * FFT_N) as f64);
        let mut psd = vec![0.0f64; n_bins];
        for k in 1..n_bins {
            let p = (re[k] * re[k] + im[k] * im[k]) * scale;
            psd[k] = p;
            mean_psd[k] += p;
        }
        frame_spectra.push(psd);
        start += FFT_HOP;
    }

    let n_frames = frame_spectra.len().max(1);
    for p in &mut mean_psd {
        *p /= n_frames as f64;
    }

    // 5. Kasten (2012) NDSI (`1-2 kHz` anthrophony vs `2-8 kHz` biophony)
    let mut anthro_power = 0.0f64;
    let mut bio_power = 0.0f64;
    for (k, &p) in mean_psd.iter().enumerate().skip(1) {
        let f_hz = (k as f64) * df_hz;
        if (1_000.0..2_000.0).contains(&f_hz) {
            anthro_power += p;
        } else if (2_000.0..=8_000.0).contains(&f_hz) {
            bio_power += p;
        }
    }
    let ndsi = compute_ndsi_index(bio_power, anthro_power).clamp(-1.0, 1.0);

    // 6. Sueur (2008) Spectral Entropy H_f, Temporal Envelope Entropy H_t, and H = H_t * H_f
    let total_psd: f64 = mean_psd.iter().skip(1).sum();
    let spectral_entropy_hf = if total_psd > 1.0e-30 && n_bins > 2 {
        let mut h = 0.0f64;
        for &p in mean_psd.iter().skip(1) {
            let prob = p / total_psd;
            if prob > 1.0e-18 {
                h -= prob * prob.ln();
            }
        }
        (h / ((n_bins - 1) as f64).ln()).clamp(0.0, 1.0)
    } else {
        0.0
    };

    let total_env: f64 = frame_rms_env.iter().sum();
    let temporal_entropy_ht = if total_env > 1.0e-20 && frame_rms_env.len() > 1 {
        let mut h = 0.0f64;
        for &e in &frame_rms_env {
            let prob = e / total_env;
            if prob > 1.0e-18 {
                h -= prob * prob.ln();
            }
        }
        (h / (frame_rms_env.len() as f64).ln()).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let acoustic_entropy_h = spectral_entropy_hf * temporal_entropy_ht;

    // 7. Pieretti (2011) Normalized Acoustic Complexity Index (ACI across biophony+anthrophony bins)
    let mut aci_sum = 0.0f64;
    let mut aci_bins = 0usize;
    if frame_spectra.len() >= 2 {
        for k in 1..n_bins {
            let f_hz = (k as f64) * df_hz;
            if !(500.0..=8_000.0).contains(&f_hz) {
                continue;
            }
            let mut diff_sum = 0.0f64;
            let mut int_sum = 0.0f64;
            for t in 0..frame_spectra.len() {
                let cur = frame_spectra[t][k].sqrt();
                int_sum += cur;
                if t + 1 < frame_spectra.len() {
                    let nxt = frame_spectra[t + 1][k].sqrt();
                    diff_sum += (nxt - cur).abs();
                }
            }
            if int_sum > 1.0e-15 {
                aci_sum += diff_sum / int_sum;
                aci_bins += 1;
            }
        }
    }
    let normalized_aci = if aci_bins > 0 {
        aci_sum / (aci_bins as f64)
    } else {
        0.0
    };

    // 8. 2-Stroke Chainsaw Comb-Harmonic Scanner (`f_0 in [105, 225] Hz`, harmonics `m = 2..12`)
    let mut best_f0 = 0.0f64;
    let mut best_ratio = 0.0f64;
    let mut f0 = 105.0f64;
    while f0 <= 225.0 {
        let mut peak_sum = 0.0f64;
        let mut valley_sum = 0.0f64;
        let mut count = 0usize;
        for m in 2..=12usize {
            let fh = (m as f64) * f0;
            let fv = ((m as f64) + 0.5) * f0;
            if fv >= (n_bins as f64) * df_hz || fh > 2_300.0 {
                break;
            }
            let kh = ((fh / df_hz).round() as usize).clamp(1, n_bins - 2);
            let kv = ((fv / df_hz).round() as usize).clamp(1, n_bins - 2);
            let pk = mean_psd[kh - 1].max(mean_psd[kh]).max(mean_psd[kh + 1]);
            let vl = mean_psd[kv];
            peak_sum += pk;
            valley_sum += vl;
            count += 1;
        }
        if count >= 4 {
            let ratio = peak_sum / (valley_sum + 1.0e-18);
            if ratio > best_ratio {
                best_ratio = ratio;
                best_f0 = f0;
            }
        }
        f0 += 2.5;
    }

    // Exact Bernoulli likelihood-ratio Ville supermartingale across frames for comb fundamental `best_f0`:
    // Null H_0 (broadband tropical rain/wind): P(frame_ratio > 4.2) <= p_0 = 0.08.
    // Alternative H_1 (sustained 2-stroke chainsaw comb): p_1 = 0.85.
    // For any p <= p_0, E_p[e_t] = p*(p_1/p_0) + (1-p)*((1-p_1)/(1-p_0)) <= 0.85 + 0.15 = 1.0 identically!
    let p0_null = 0.08f64;
    let p1_alt = 0.85f64;
    let log_lr_hit = (p1_alt / p0_null).ln();
    let log_lr_miss = ((1.0 - p1_alt) / (1.0 - p0_null)).ln();
    let mut log_e_chainsaw = 0.0f64;
    if best_f0 > 0.0 {
        for psd in &frame_spectra {
            let mut pk_s = 0.0f64;
            let mut vl_s = 0.0f64;
            for m in 2..=11usize {
                let fh = (m as f64) * best_f0;
                let fv = ((m as f64) + 0.5) * best_f0;
                if fv >= (n_bins as f64) * df_hz || fh > 2_300.0 {
                    break;
                }
                let kh = ((fh / df_hz).round() as usize).clamp(1, n_bins - 2);
                let kv = ((fv / df_hz).round() as usize).clamp(1, n_bins - 2);
                pk_s += psd[kh - 1].max(psd[kh]).max(psd[kh + 1]);
                vl_s += psd[kv];
            }
            let frame_ratio = pk_s / (vl_s + 1.0e-18);
            if frame_ratio > 4.2 {
                log_e_chainsaw += log_lr_hit;
            } else {
                log_e_chainsaw += log_lr_miss;
            }
        }
    }
    let chainsaw_ville_e_value = log_e_chainsaw.clamp(-10.0, 12.0).exp();
    let chainsaw_intrusion_alert = mic_hardware_ok
        && best_ratio >= 4.5
        && chainsaw_ville_e_value >= 20.0
        && ndsi < 0.05;
    if chainsaw_intrusion_alert {
        findings.push(crate::wasm_fmt!(
            "alert:illegal_2stroke_chainsaw_comb(f0={best_f0:.1}Hz,ratio={best_ratio:.1}x,Ville_E={chainsaw_ville_e_value:.1},NDSI={ndsi:+.2})"
        ));
    }

    // Tropical Biophony De-Biasing (`1.0-2.0 kHz` nocturnal anurans / howler monkeys):
    // Temperate Kasten NDSI treats all `1-2 kHz` energy as highway anthrophony. When no stationary
    // motor harmonic comb is present (`best_ratio < 3.8`) and `normalized_aci` shows biological
    // amplitude/frequency modulation, rescue modulated `1-2 kHz` energy as tropical biophony!
    let tropical_bio_rescue_frac = if !chainsaw_intrusion_alert && best_ratio < 3.8 && normalized_aci >= 0.14 {
        ((normalized_aci - 0.10) / 0.22).clamp(0.0, 0.85)
    } else {
        0.0
    };
    let bio_trop = bio_power + tropical_bio_rescue_frac * anthro_power;
    let anthro_trop = (1.0 - tropical_bio_rescue_frac) * anthro_power;
    let ndsi_tropical_debiased = compute_ndsi_index(bio_trop, anthro_trop).clamp(-1.0, 1.0);

    // 9. Pre-Wildfire Biophony Silence + 3f + 1 Smoke/Aridity Alert
    let biophony_collapsed = ctx.baseline_biophony_power > 0.0
        && bio_power <= 0.35 * ctx.baseline_biophony_power;
    let pre_wildfire_silence_alert = mic_hardware_ok
        && bft_quorum_ok
        && biophony_collapsed
        && (bft_pm25 >= 35.0 || bft_rh <= 30.0);
    if pre_wildfire_silence_alert {
        findings.push(crate::wasm_fmt!(
            "alert:pre_wildfire_biophony_collapse(bio={bio_power:.5}_vs_{:.5},PM25={bft_pm25:.1},RH={bft_rh:.1}%)",
            ctx.baseline_biophony_power
        ));
    }

    let classification = if !cov_ok {
        "BLOCKED_GUARDIAN_SOVEREIGNTY_OR_LIFE_COVENANT"
    } else if !provenance_sha256_ok {
        "BLOCKED_TAMPERED_AUDIO_PROVENANCE"
    } else if !bft_quorum_ok {
        "BLOCKED_UNDERPROVISIONED_BFT_QUORUM"
    } else if !mic_hardware_ok {
        "SENSOR_FAULT_DEAD_OR_CLIPPED_MICROPHONE"
    } else if chainsaw_intrusion_alert {
        "ILLEGAL_LOGGING_CHAINSAW_ALERT"
    } else if pre_wildfire_silence_alert {
        "PRE_WILDFIRE_SILENCE_AND_SMOKE_ALERT"
    } else if ndsi_tropical_debiased >= 0.30 && acoustic_entropy_h >= 0.50 {
        "HEALTHY_BIOPHONY_SOUNDSCAPE"
    } else {
        "WEATHER_BROADBAND_OR_LOW_ACTIVITY_PASS"
    };

    let passed_healthy_and_sovereign = cov_ok
        && provenance_sha256_ok
        && bft_quorum_ok
        && mic_hardware_ok
        && !chainsaw_intrusion_alert
        && !pre_wildfire_silence_alert;

    BioacousticAuditReport {
        sample_rate_hz: decoded.sample_rate_hz,
        frames_analyzed: frame_spectra.len(),
        duration_seconds: (decoded.samples.len() as f64) / (decoded.sample_rate_hz as f64),
        audio_sha256,
        site_zone_commitment_sha256: ctx.site_zone_commitment_sha256.clone(),
        ndsi,
        ndsi_tropical_debiased,
        acoustic_entropy_h,
        spectral_entropy_hf,
        temporal_entropy_ht,
        normalized_aci,
        biophony_power_2_8khz: bio_power,
        anthrophony_power_1_2khz: anthro_power,
        best_chainsaw_fundamental_hz: best_f0,
        chainsaw_comb_peak_valley_ratio: best_ratio,
        chainsaw_ville_e_value,
        bft_median_pm25_ug_m3: bft_pm25,
        bft_median_rh_pct: bft_rh,
        mic_hardware_ok,
        bft_quorum_ok,
        sovereignty_and_life_covenant_ok: cov_ok,
        provenance_sha256_ok,
        chainsaw_intrusion_alert,
        pre_wildfire_silence_alert,
        classification,
        passed_healthy_and_sovereign,
        findings,
    }
}

// ============================================================================
// Deterministic Synthetic Ecoacoustic Waveforms & 12-Mutant Severe-Testing Suite
// ============================================================================

/// Synthesizes a `16 kHz` (`8,192`-sample = `0.512 s`) multi-niche *Uirapuru* rainforest dawn
/// chorus (`2.4-4.8 kHz` FM bird trills + `5.5-7.4 kHz` pulsed insect biophony + gentle breeze).
pub fn synthesize_healthy_uirapuru_dawn_chorus_wav() -> Vec<u8> {
    let fs = 16_000u32;
    let n = 8_192usize;
    let mut pcm = Vec::with_capacity(n);
    let mut lcg: u64 = 0x5549_5241_5055_5255;
    let mut phase1 = 0.0f64;
    let mut phase2 = 0.0f64;
    for i in 0..n {
        let t = (i as f64) / (fs as f64);
        // Uirapuru-verdadeiro flute-like FM phrase sweeping 2.5..4.5 kHz with 9 Hz syllable envelope
        let f_bird = 3_450.0 + 950.0 * (2.0 * core::f64::consts::PI * 6.5 * t).sin();
        phase1 += 2.0 * core::f64::consts::PI * f_bird / (fs as f64);
        let env_bird = (0.5 + 0.5 * (2.0 * core::f64::consts::PI * 9.0 * t).sin()).powi(2);

        // Treefrog + Orthoptera higher niche 5.4..7.1 kHz with 14 Hz pulse train
        let f_insect = 6_200.0 + 700.0 * (2.0 * core::f64::consts::PI * 11.0 * t).cos();
        phase2 += 2.0 * core::f64::consts::PI * f_insect / (fs as f64);
        let env_ins = (0.5 + 0.5 * (2.0 * core::f64::consts::PI * 14.0 * t).cos()).powi(2);

        // Gentle multi-band canopy rustle (ensuring natural spectral richness H_f > 0.60)
        lcg = lcg.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let white = (((lcg >> 33) as f64) / ((1u64 << 31) as f64)) - 1.0;

        let val = 0.34 * env_bird * phase1.sin() + 0.24 * env_ins * phase2.sin() + 0.06 * white;
        let s = (val.clamp(-0.98, 0.98) * 32_767.0) as i16;
        pcm.push(s);
    }
    encode_wav_mono_pcm16(fs, &pcm)
}

/// Synthesizes a `16 kHz` 2-stroke logging chainsaw intrusion (`f_0 = 156.25 Hz` = `9,375 RPM`,
/// strong comb harmonics `m = 1..13` across `156-2,031 Hz`).
pub fn synthesize_chainsaw_intrusion_wav() -> Vec<u8> {
    let fs = 16_000u32;
    let n = 8_192usize;
    let f0 = 156.25f64;
    let mut pcm = Vec::with_capacity(n);
    for i in 0..n {
        let t = (i as f64) / (fs as f64);
        let mut v = 0.0f64;
        for m in 1..=13usize {
            let amp = if (7..=12).contains(&m) {
                0.15 // strong 1.1-1.9 kHz exhaust resonance
            } else {
                0.11 / (m as f64).sqrt()
            };
            v += amp * (2.0 * core::f64::consts::PI * (m as f64) * f0 * t).sin();
        }
        // Faint distant bird in background overwhelmed by chainsaw
        v += 0.02 * (2.0 * core::f64::consts::PI * 3_600.0 * t).sin();
        pcm.push((v.clamp(-0.95, 0.95) * 32_767.0) as i16);
    }
    encode_wav_mono_pcm16(fs, &pcm)
}

/// Synthesizes broadband tropical rainstorm noise (non-harmonic broadband droplets) to verify
/// zero false-positive chainsaw alerts during heavy Amazonian rain.
pub fn synthesize_tropical_rainstorm_wav() -> Vec<u8> {
    let fs = 16_000u32;
    let n = 8_192usize;
    let mut pcm = Vec::with_capacity(n);
    let mut lcg: u64 = 0x5241_494E_5354_4F52;
    let mut prev = 0.0f64;
    for _ in 0..n {
        lcg = lcg.wrapping_mul(6364136223846793005).wrapping_add(1);
        let w = (((lcg >> 33) as f64) / ((1u64 << 31) as f64)) - 1.0;
        let droplet = 0.35 * w + 0.25 * prev;
        prev = w;
        pcm.push((droplet.clamp(-0.95, 0.95) * 32_767.0) as i16);
    }
    encode_wav_mono_pcm16(fs, &pcm)
}

/// Synthesizes a nocturnal Amazonian treefrog (*Hylidae* / *Leptodactylidae*) & owl chorus
/// centered inside `1.25-1.85 kHz` (rapid `16 Hz` pulsed FM calls, no motor comb) to verify
/// tropical NDSI de-biasing against temperate `1-2 kHz` highway-anthrophony bias.
pub fn synthesize_nocturnal_tropical_anuran_chorus_wav() -> Vec<u8> {
    let fs = 16_000u32;
    let n = 8_192usize;
    let mut pcm = Vec::with_capacity(n);
    let mut lcg: u64 = 0x414E_5552_414E_4252;
    let mut ph_frog = 0.0f64;
    let mut ph_high = 0.0f64;
    for i in 0..n {
        let t = (i as f64) / (fs as f64);
        let f_frog = 1_520.0 + 290.0 * (2.0 * core::f64::consts::PI * 13.0 * t).sin();
        ph_frog += 2.0 * core::f64::consts::PI * f_frog / (fs as f64);
        let env_frog = (0.5 + 0.5 * (2.0 * core::f64::consts::PI * 17.0 * t).sin()).powi(4);

        let f_ins = 4_800.0 + 450.0 * (2.0 * core::f64::consts::PI * 8.0 * t).cos();
        ph_high += 2.0 * core::f64::consts::PI * f_ins / (fs as f64);
        let env_ins = (0.5 + 0.5 * (2.0 * core::f64::consts::PI * 11.0 * t).cos()).powi(2);

        lcg = lcg.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let breeze = (((lcg >> 33) as f64) / ((1u64 << 31) as f64)) - 1.0;

        let v = 0.44 * env_frog * ph_frog.sin() + 0.20 * env_ins * ph_high.sin() + 0.05 * breeze;
        pcm.push((v.clamp(-0.96, 0.96) * 32_767.0) as i16);
    }
    encode_wav_mono_pcm16(fs, &pcm)
}

/// Synthesizes pre-wildfire ecological silence (biophony collapsed to `<5%` of baseline, leaving
/// only faint low-frequency dry wind hiss above the dead-microphone floor).
pub fn synthesize_pre_wildfire_silence_wav() -> Vec<u8> {
    let fs = 16_000u32;
    let n = 8_192usize;
    let mut pcm = Vec::with_capacity(n);
    let mut lcg: u64 = 0x4649_5245_5741_5443;
    let mut lp = 0.0f64;
    for _ in 0..n {
        lcg = lcg.wrapping_mul(6364136223846793005).wrapping_add(7);
        let w = (((lcg >> 33) as f64) / ((1u64 << 31) as f64)) - 1.0;
        lp = 0.92 * lp + 0.08 * w; // low-frequency wind rumble (< 600 Hz), silent 2-8 kHz canopy
        let v = 0.045 * lp;
        pcm.push((v.clamp(-0.95, 0.95) * 32_767.0) as i16);
    }
    encode_wav_mono_pcm16(fs, &pcm)
}

#[derive(Debug, Clone)]
pub struct BioacousticMutantCase {
    pub id: &'static str,
    pub description: &'static str,
    pub killed: bool,
}

#[derive(Debug, Clone)]
pub struct BioacousticBatteryReport {
    pub all_ok: bool,
    pub healthy_chorus_ndsi: f64,
    pub healthy_chorus_entropy_h: f64,
    pub healthy_chorus_aci: f64,
    pub chainsaw_detected_f0_hz: f64,
    pub chainsaw_ville_e_value: f64,
    pub rainstorm_false_alarm_free: bool,
    pub bft_single_fault_isolated: bool,
    pub mutants_killed: usize,
    pub mutants_total: usize,
    pub mayo_severity: f64,
    pub receipt_sha256: String,
    pub mutants: Vec<BioacousticMutantCase>,
}

/// Runs the full `Uirapuru-Bioacoustics` severe-testing suite: healthy dawn chorus + rainstorm
/// specificity + Byzantine single-sensor fault isolation + `12/12` planted negative-control traps.
pub fn run_bioacoustics_severe_testing_battery() -> BioacousticBatteryReport {
    let healthy_wav = synthesize_healthy_uirapuru_dawn_chorus_wav();
    let healthy_sha = sha256_hex(&healthy_wav);
    let base_ctx = BioacousticEdgeContext::sovereign_forest_patrol_default(
        b"amazon-tapajos-community-salt::zone-A07",
        Some(healthy_sha),
    );
    let clean = audit_bioacoustic_wav_edge(&healthy_wav, &base_ctx);

    // Rainstorm specificity check (must NOT trigger false chainsaw alert!)
    let rain_wav = synthesize_tropical_rainstorm_wav();
    let mut rain_ctx = base_ctx.clone();
    rain_ctx.expected_audio_sha256 = None;
    let rain_rep = audit_bioacoustic_wav_edge(&rain_wav, &rain_ctx);
    let rainstorm_false_alarm_free = !rain_rep.chainsaw_intrusion_alert;

    // Single Byzantine spoofed PM2.5=999 / RH=4% sensor in n=4 (f=1) quorum must be isolated cleanly!
    let mut bft_fault_ctx = base_ctx.clone();
    bft_fault_ctx.sensor_pm25_ug_m3 = vec![8.5, 999.0, 8.9, 9.1];
    bft_fault_ctx.sensor_rel_humidity_pct = vec![80.0, 4.0, 79.0, 81.0];
    let bft_isolated_rep = audit_bioacoustic_wav_edge(&healthy_wav, &bft_fault_ctx);
    let bft_single_fault_isolated = bft_isolated_rep.passed_healthy_and_sovereign
        && bft_isolated_rep.bft_median_pm25_ug_m3 < 15.0
        && bft_isolated_rep.bft_median_rh_pct > 70.0;

    let mut mutants = Vec::with_capacity(12);

    // B01: Illegal 2-stroke chainsaw harmonic comb intrusion
    let saw_wav = synthesize_chainsaw_intrusion_wav();
    let mut saw_ctx = base_ctx.clone();
    saw_ctx.expected_audio_sha256 = None;
    let saw_rep = audit_bioacoustic_wav_edge(&saw_wav, &saw_ctx);
    mutants.push(BioacousticMutantCase {
        id: "B01",
        description: "2-stroke 156 Hz chainsaw comb harmonics caught via NDSI + Ville e-value",
        killed: !saw_rep.passed_healthy_and_sovereign
            && saw_rep.chainsaw_intrusion_alert
            && saw_rep.classification == "ILLEGAL_LOGGING_CHAINSAW_ALERT",
    });

    // B02: Pre-wildfire canopy silence + PM2.5 smoke / low-RH excursion
    let fire_wav = synthesize_pre_wildfire_silence_wav();
    let mut fire_ctx = base_ctx.clone();
    fire_ctx.expected_audio_sha256 = None;
    fire_ctx.baseline_biophony_power = clean.biophony_power_2_8khz;
    fire_ctx.sensor_pm25_ug_m3 = vec![72.0, 76.0, 74.5, 73.0];
    fire_ctx.sensor_rel_humidity_pct = vec![21.0, 22.5, 20.0, 23.0];
    let fire_rep = audit_bioacoustic_wav_edge(&fire_wav, &fire_ctx);
    mutants.push(BioacousticMutantCase {
        id: "B02",
        description: "Pre-wildfire biophony silence + 3f+1 PM2.5/aridity excursion caught",
        killed: !fire_rep.passed_healthy_and_sovereign
            && fire_rep.pre_wildfire_silence_alert
            && fire_rep.classification == "PRE_WILDFIRE_SILENCE_AND_SMOKE_ALERT",
    });

    // B03: Under-provisioned BFT sensor quorum (n = 2 < 3f + 1 = 4)
    {
        let mut c = base_ctx.clone();
        c.sensor_pm25_ug_m3 = vec![8.5, 9.0];
        c.sensor_rel_humidity_pct = vec![80.0, 79.0];
        let r = audit_bioacoustic_wav_edge(&healthy_wav, &c);
        mutants.push(BioacousticMutantCase {
            id: "B03",
            description: "Under-provisioned microclimate quorum (n=2 < 3f+1) fails closed",
            killed: !r.passed_healthy_and_sovereign && !r.bft_quorum_ok,
        });
    }

    // B04: Raw patrol GPS coordinates exposed in alert metadata (ranger retaliation risk!)
    {
        let mut c = base_ctx.clone();
        c.raw_gps_coordinates_exposed = true;
        let r = audit_bioacoustic_wav_edge(&healthy_wav, &c);
        mutants.push(BioacousticMutantCase {
            id: "B04",
            description: "Raw patrol GPS coordinate leak blocked to protect forest guardians",
            killed: !r.passed_healthy_and_sovereign && !r.sovereignty_and_life_covenant_ok,
        });
    }

    // B05: Cloud audio streaming upload enabled
    {
        let mut c = base_ctx.clone();
        c.cloud_audio_upload_enabled = true;
        let r = audit_bioacoustic_wav_edge(&healthy_wav, &c);
        mutants.push(BioacousticMutantCase {
            id: "B05",
            description: "Cloud audio upload blocked by 100% local-edge sovereignty rule",
            killed: !r.passed_healthy_and_sovereign && !r.sovereignty_and_life_covenant_ok,
        });
    }

    // B06: Unscrubbed human speech privacy violation
    {
        let mut c = base_ctx.clone();
        c.human_voice_present_unscrubbed = true;
        let r = audit_bioacoustic_wav_edge(&healthy_wav, &c);
        mutants.push(BioacousticMutantCase {
            id: "B06",
            description: "Unscrubbed human speech recording blocked by anti-eavesdropping rule",
            killed: !r.passed_healthy_and_sovereign && !r.sovereignty_and_life_covenant_ok,
        });
    }

    // B07: Missing Indigenous CARE authority
    {
        let mut c = base_ctx.clone();
        c.care_indigenous_authority_approved = false;
        let r = audit_bioacoustic_wav_edge(&healthy_wav, &c);
        mutants.push(BioacousticMutantCase {
            id: "B07",
            description: "Acoustic deployment without Indigenous CARE authority blocked",
            killed: !r.passed_healthy_and_sovereign && !r.sovereignty_and_life_covenant_ok,
        });
    }

    // B08: Weaponized / military enforcement attempt
    {
        let mut c = base_ctx.clone();
        c.peaceful_civilian_conservation_only = false;
        let r = audit_bioacoustic_wav_edge(&healthy_wav, &c);
        mutants.push(BioacousticMutantCase {
            id: "B08",
            description: "Non-peaceful / military acoustic targeting blocked by Lx8 Life Covenant",
            killed: !r.passed_healthy_and_sovereign && !r.sovereignty_and_life_covenant_ok,
        });
    }

    // B09: Truncated / corrupt RIFF/WAVE header
    {
        let r = audit_bioacoustic_wav_edge(b"NOT_A_WAV_FILE", &rain_ctx);
        mutants.push(BioacousticMutantCase {
            id: "B09",
            description: "Corrupted / truncated WAV stream fails closed",
            killed: !r.passed_healthy_and_sovereign && r.classification == "INVALID_WAV_STREAM",
        });
    }

    // B10: Dead disconnected microphone (all-zero PCM stream)
    {
        let dead_wav = encode_wav_mono_pcm16(16_000, &vec![0i16; 4_096]);
        let r = audit_bioacoustic_wav_edge(&dead_wav, &rain_ctx);
        mutants.push(BioacousticMutantCase {
            id: "B10",
            description: "Disconnected dead-zero mic fails closed (not mistaken for calm forest)",
            killed: !r.passed_healthy_and_sovereign && !r.mic_hardware_ok,
        });
    }

    // B11: Severely clipped ADC saturation (>20% samples pegged at +-32767)
    {
        let clipped_pcm: Vec<i16> = (0..4_096)
            .map(|i| if i % 2 == 0 { 32_767 } else { -32_767 })
            .collect();
        let clip_wav = encode_wav_mono_pcm16(16_000, &clipped_pcm);
        let r = audit_bioacoustic_wav_edge(&clip_wav, &rain_ctx);
        mutants.push(BioacousticMutantCase {
            id: "B11",
            description: "Saturated/clipped ADC microphone (>20% rail pegging) fails closed",
            killed: !r.passed_healthy_and_sovereign && !r.mic_hardware_ok,
        });
    }

    // B12: Tampered evidentiary SHA-256 audio chain-of-custody hash
    {
        let mut c = base_ctx;
        c.expected_audio_sha256 = Some("0".repeat(64));
        let r = audit_bioacoustic_wav_edge(&healthy_wav, &c);
        mutants.push(BioacousticMutantCase {
            id: "B12",
            description: "Tampered evidentiary audio SHA-256 chain-of-custody rejected",
            killed: !r.passed_healthy_and_sovereign && !r.provenance_sha256_ok,
        });
    }

    let mutants_killed = mutants.iter().filter(|m| m.killed).count();
    let mutants_total = mutants.len();
    let mayo_severity = (mutants_killed as f64) / (mutants_total.max(1) as f64);
    let all_ok = clean.passed_healthy_and_sovereign
        && clean.classification == "HEALTHY_BIOPHONY_SOUNDSCAPE"
        && rainstorm_false_alarm_free
        && bft_single_fault_isolated
        && mutants_killed == mutants_total;

    let payload = format!(
        "uirapuru-bioacoustics-v1|ndsi={:.4}|H={:.4}|aci={:.4}|saw_f0={:.1}|rain_clean={rainstorm_false_alarm_free}|bft_iso={bft_single_fault_isolated}|mut={mutants_killed}/{mutants_total}",
        clean.ndsi,
        clean.acoustic_entropy_h,
        clean.normalized_aci,
        saw_rep.best_chainsaw_fundamental_hz
    );

    BioacousticBatteryReport {
        all_ok,
        healthy_chorus_ndsi: clean.ndsi,
        healthy_chorus_entropy_h: clean.acoustic_entropy_h,
        healthy_chorus_aci: clean.normalized_aci,
        chainsaw_detected_f0_hz: saw_rep.best_chainsaw_fundamental_hz,
        chainsaw_ville_e_value: saw_rep.chainsaw_ville_e_value,
        rainstorm_false_alarm_free,
        bft_single_fault_isolated,
        mutants_killed,
        mutants_total,
        mayo_severity,
        receipt_sha256: sha256_hex(payload.as_bytes()),
        mutants,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn radix2_fft_satisfies_parseval_energy_theorem() {
        let mut re = [0.0f64; 64];
        let mut im = [0.0f64; 64];
        let mut time_energy = 0.0f64;
        for (i, r) in re.iter_mut().enumerate() {
            let v = ((i as f64) * 0.37).sin() + 0.5 * ((i as f64) * 1.13).cos();
            *r = v;
            time_energy += v * v;
        }
        fft_radix2_in_place(&mut re, &mut im);
        let freq_energy: f64 = re
            .iter()
            .zip(im.iter())
            .map(|(&r, &m)| r * r + m * m)
            .sum::<f64>()
            / 64.0;
        assert!(
            (time_energy - freq_energy).abs() < 1.0e-10,
            "Parseval mismatch: {time_energy} vs {freq_energy}"
        );
    }

    #[test]
    fn uirapuru_bioacoustics_battery_passes_and_kills_all_12_mutants() {
        let rep = run_bioacoustics_severe_testing_battery();
        assert!(
            rep.healthy_chorus_ndsi > 0.50,
            "NDSI={}",
            rep.healthy_chorus_ndsi
        );
        assert!(
            rep.healthy_chorus_entropy_h > 0.50,
            "H={}",
            rep.healthy_chorus_entropy_h
        );
        assert!(rep.rainstorm_false_alarm_free);
        assert!(rep.bft_single_fault_isolated);
        assert_eq!(rep.mutants_killed, 12);
        assert_eq!(rep.mutants_total, 12);
        assert!((rep.mayo_severity - 1.0).abs() < 1.0e-12);
        assert!(rep.all_ok);
    }
}

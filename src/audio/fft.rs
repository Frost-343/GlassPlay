use super::AudioFrame;
use std::f32::consts::PI;

pub(super) const FFT_SIZE: usize = 1024;
pub(super) const NUM_BANDS: usize = 8;

/// 1024-point Hann-windowed Radix-2 FFT with true Parseval band RMS energy across
/// 8 octave-spaced bands, adaptive dBFS auto-gain control (works on loud Spotify & quiet YouTube),
/// per-band transient contrast, and dB-jump beat detection.
pub(super) struct SpectrumAnalyzer {
    window: [f32; FFT_SIZE],
    fft_re: [f32; FFT_SIZE],
    fft_im: [f32; FFT_SIZE],
    band_ranges: [(usize, usize); NUM_BANDS],
    ref_db: f32,
    band_slow_db: [f32; NUM_BANDS],
    bass_slow_db: f32,
    mid_slow_db: f32,
    smooth_bands: [f32; NUM_BANDS],
}

impl SpectrumAnalyzer {
    pub(super) fn new(sample_rate: u32) -> Self {
        let mut window = [0.0f32; FFT_SIZE];
        for (i, w) in window.iter_mut().enumerate() {
            *w = 0.5 * (1.0 - (2.0 * PI * i as f32 / (FFT_SIZE - 1) as f32).cos());
        }
        Self {
            window,
            fft_re: [0.0; FFT_SIZE],
            fft_im: [0.0; FFT_SIZE],
            band_ranges: compute_band_ranges(sample_rate),
            ref_db: -26.0,
            band_slow_db: [-54.0; NUM_BANDS],
            bass_slow_db: -54.0,
            mid_slow_db: -54.0,
            smooth_bands: [0.0; NUM_BANDS],
        }
    }

    pub(super) fn analyze_ring(
        &mut self,
        ring: &[f32; FFT_SIZE],
        ring_pos: usize,
        peak_l: f32,
        peak_r: f32,
    ) -> AudioFrame {
        // Time-domain RMS for wide-range noise gating + adaptive dBFS reference
        let mut sum_sq = 0.0f32;
        for i in 0..FFT_SIZE {
            let s = ring[(ring_pos + i) & (FFT_SIZE - 1)];
            sum_sq += s * s;
            self.fft_re[i] = s * self.window[i];
            self.fft_im[i] = 0.0;
        }
        let rms = (sum_sq / FFT_SIZE as f32).sqrt();

        // Noise gate at ~-72 dBFS: silent pauses drop cleanly to 0, while very quiet YouTube
        // audio (-55 dBFS / ~5% volume) still passes through and auto-gains cleanly.
        if rms < 0.00025 {
            for b in &mut self.smooth_bands {
                *b *= 0.62;
            }
            for s in &mut self.band_slow_db {
                *s = (*s - 1.5).max(-72.0);
            }
            self.bass_slow_db = (self.bass_slow_db - 1.5).max(-72.0);
            self.mid_slow_db = (self.mid_slow_db - 1.5).max(-72.0);
            return AudioFrame {
                bands: self.smooth_bands,
                bass: self.smooth_bands[0].max(self.smooth_bands[1]) * 0.6,
                treble: self.smooth_bands[6].max(self.smooth_bands[7]) * 0.6,
                beat: 0.0,
                peak_l: peak_l.clamp(0.0, 1.0),
                peak_r: peak_r.clamp(0.0, 1.0),
                has_fft: true,
                has_meter: true,
            };
        }

        let rms_db = (20.0 * (rms + 1e-6).log10()).clamp(-68.0, 0.0);
        // Adaptive loudness reference tracks each track / video volume smoothly
        let target_ref = rms_db.clamp(-54.0, -4.0);
        let ref_k = if target_ref > self.ref_db { 0.14 } else { 0.018 };
        self.ref_db += (target_ref - self.ref_db) * ref_k;

        fft_radix2_in_place(&mut self.fft_re, &mut self.fft_im);

        // One-sided Parseval + Hann RMS correction: sqrt(2 / 0.375) / N ≈ 2.3094 / N
        let bin_scale = 2.3094 / FFT_SIZE as f32;
        let scale_sq = bin_scale * bin_scale;

        // Balanced perceptual pink-noise tilt (+0 dB sub-bass -> +9.0 dB air) with studio headroom
        // so loud modern Spotify/YouTube masters stay dynamic instead of brickwalling at 1.0.
        const BAND_TILT_DB: [f32; NUM_BANDS] = [0.0, 1.0, 2.5, 4.0, 5.5, 6.8, 8.0, 9.0];

        let floor_db = self.ref_db - 26.0;
        let ceil_db = self.ref_db + 9.5;
        let span_db = (ceil_db - floor_db).max(16.0);

        let mut band_dbs = [0.0f32; NUM_BANDS];
        for (bi, &(lo, hi)) in self.band_ranges.iter().enumerate() {
            let mut band_sum_sq = 0.0f32;
            let mut band_peak_sq = 0.0f32;
            for k in lo..=hi {
                let m2 = (self.fft_re[k] * self.fft_re[k] + self.fft_im[k] * self.fft_im[k])
                    * scale_sq;
                band_sum_sq += m2;
                if m2 > band_peak_sq {
                    band_peak_sq = m2;
                }
            }
            // True Parseval band RMS (invariant to bin count!) blended with bin peak for crisp tonal pops
            let band_rms = (band_sum_sq * 0.78 + band_peak_sq * 0.22).sqrt();
            let band_db = 20.0 * (band_rms + 1e-6).log10() + BAND_TILT_DB[bi];
            band_dbs[bi] = band_db;

            let base_lvl = ((band_db - floor_db) / span_db).clamp(0.0, 1.0);
            // Per-band transient contrast preserves generous headroom (~40%+) for real hits & drops
            let delta_db = (band_db - self.band_slow_db[bi]).max(0.0);
            let slow_k = if band_db > self.band_slow_db[bi] {
                0.11
            } else {
                0.065
            };
            self.band_slow_db[bi] += (band_db - self.band_slow_db[bi]) * slow_k;

            let transient = (delta_db / 9.5).clamp(0.0, 1.0);
            let raw_lvl = (base_lvl * 0.58 + transient * 0.52).powf(1.18);
            // Soft-knee musical ceiling above 0.76 prevents flat-topping on loud compressed tracks
            let shaped = if raw_lvl <= 0.76 {
                raw_lvl.clamp(0.0, 1.0)
            } else {
                (0.76 + 0.24 * (1.0 - (-(raw_lvl - 0.76) * 3.0).exp())).clamp(0.0, 1.0)
            };

            // Light anti-jitter smoothing with brisk release so valleys visibly drop between hits
            let cur = &mut self.smooth_bands[bi];
            let alpha = if shaped > *cur { 0.86 } else { 0.58 };
            *cur += (shaped - *cur) * alpha;
        }

        // Scale-invariant dB-jump onset detector: kicks (20-185 Hz) + snare/vocal punch (185-760 Hz)
        let bass_db = band_dbs[0].max(band_dbs[1]) * 0.65 + (band_dbs[0] + band_dbs[1]) * 0.175;
        let mid_db = band_dbs[2].max(band_dbs[3]);

        let bass_jump = (bass_db - self.bass_slow_db).max(0.0);
        let mid_jump = (mid_db - self.mid_slow_db).max(0.0);

        let bk = if bass_db > self.bass_slow_db { 0.13 } else { 0.07 };
        self.bass_slow_db += (bass_db - self.bass_slow_db) * bk;
        let mk = if mid_db > self.mid_slow_db { 0.13 } else { 0.07 };
        self.mid_slow_db += (mid_db - self.mid_slow_db) * mk;

        let onset_db = bass_jump + mid_jump * 0.30;
        let beat = if onset_db > 1.75 {
            ((onset_db - 1.45) / 6.2).clamp(0.0, 1.0)
        } else {
            0.0
        };

        let bass = (self.smooth_bands[0] * 0.58 + self.smooth_bands[1] * 0.42).clamp(0.0, 1.0);
        let treble = (self.smooth_bands[5] * 0.25
            + self.smooth_bands[6] * 0.40
            + self.smooth_bands[7] * 0.35)
            .clamp(0.0, 1.0);

        AudioFrame {
            bands: self.smooth_bands,
            bass,
            treble,
            beat,
            peak_l: peak_l.clamp(0.0, 1.0),
            peak_r: peak_r.clamp(0.0, 1.0),
            has_fft: true,
            has_meter: true,
        }
    }
}

pub(super) fn compute_band_ranges(sample_rate: u32) -> [(usize, usize); NUM_BANDS] {
    // 8 perceptual octave-spaced frequency bands from 20 Hz to 15 kHz
    const EDGES_HZ: [f32; NUM_BANDS + 1] = [
        20.0, 90.0, 185.0, 380.0, 760.0, 1500.0, 3100.0, 6400.0, 15000.0,
    ];
    let sr = (sample_rate.max(8000)) as f32;
    let bin_hz = sr / FFT_SIZE as f32;
    let max_bin = FFT_SIZE / 2 - 1;

    let mut ranges = [(1usize, 1usize); NUM_BANDS];
    let mut prev_hi = 0usize;
    for i in 0..NUM_BANDS {
        let mut lo = (EDGES_HZ[i] / bin_hz).floor() as usize;
        let mut hi = (EDGES_HZ[i + 1] / bin_hz).ceil() as usize;
        lo = lo.max(prev_hi + 1).clamp(1, max_bin);
        hi = hi.max(lo).clamp(lo, max_bin);
        ranges[i] = (lo, hi);
        prev_hi = hi;
    }
    ranges
}

/// Zero-allocation in-place iterative Cooley-Tukey Radix-2 FFT (power-of-two length).
pub(super) fn fft_radix2_in_place(re: &mut [f32; FFT_SIZE], im: &mut [f32; FFT_SIZE]) {
    let n = FFT_SIZE;
    // Bit-reversal permutation
    let mut j = 0usize;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j ^= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }

    // Butterfly stages
    let mut len = 2usize;
    while len <= n {
        let half = len >> 1;
        let ang = -2.0 * PI / len as f32;
        let (wlen_sin, wlen_cos) = ang.sin_cos();
        let mut start = 0usize;
        while start < n {
            let mut wr = 1.0f32;
            let mut wi = 0.0f32;
            for k in 0..half {
                let u_idx = start + k;
                let v_idx = u_idx + half;
                let vr = re[v_idx] * wr - im[v_idx] * wi;
                let vi = re[v_idx] * wi + im[v_idx] * wr;
                re[v_idx] = re[u_idx] - vr;
                im[v_idx] = im[u_idx] - vi;
                re[u_idx] += vr;
                im[u_idx] += vi;

                let nwr = wr * wlen_cos - wi * wlen_sin;
                wi = wr * wlen_sin + wi * wlen_cos;
                wr = nwr;
            }
            start += len;
        }
        len <<= 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dominant_band_for_freq(freq_hz: f32, sr: u32) -> usize {
        let mut re = [0.0f32; FFT_SIZE];
        let mut im = [0.0f32; FFT_SIZE];
        for (i, sample) in re.iter_mut().enumerate() {
            let w = 0.5 * (1.0 - (2.0 * PI * i as f32 / (FFT_SIZE - 1) as f32).cos());
            *sample = (2.0 * PI * freq_hz * i as f32 / sr as f32).sin() * w;
        }
        fft_radix2_in_place(&mut re, &mut im);
        let ranges = compute_band_ranges(sr);
        let mut best_band = 0;
        let mut best_mag = -1.0f32;
        for (bi, &(lo, hi)) in ranges.iter().enumerate() {
            let mut max_m = 0.0f32;
            for k in lo..=hi {
                let m = (re[k] * re[k] + im[k] * im[k]).sqrt();
                if m > max_m {
                    max_m = m;
                }
            }
            if max_m > best_mag {
                best_mag = max_m;
                best_band = bi;
            }
        }
        best_band
    }

    #[test]
    fn fft_isolates_sub_bass_mid_and_treble_bands() {
        assert_eq!(dominant_band_for_freq(55.0, 48_000), 0);
        assert_eq!(dominant_band_for_freq(135.0, 48_000), 1);
        assert_eq!(dominant_band_for_freq(520.0, 48_000), 3);
        assert_eq!(dominant_band_for_freq(2200.0, 48_000), 5);
        assert_eq!(dominant_band_for_freq(9500.0, 48_000), 7);
    }

    #[test]
    fn band_ranges_cover_monotonic_bins() {
        let ranges = compute_band_ranges(48_000);
        for i in 0..NUM_BANDS {
            assert!(ranges[i].0 <= ranges[i].1);
            assert!(ranges[i].1 < FFT_SIZE / 2);
            if i > 0 {
                assert!(ranges[i].0 > ranges[i - 1].1);
            }
        }
    }

    #[test]
    fn quiet_broadband_youtube_and_kick_beats_drive_full_dynamic_range() {
        let sr = 48_000u32;
        let mut analyzer = SpectrumAnalyzer::new(sr);
        let mut ring = [0.0f32; FFT_SIZE];

        // 1. Quiet broadband background (~-38 dBFS, like a soft YouTube video at low volume)
        for frame in 0..25 {
            let ph = frame as f32 * 0.37;
            for (i, sample) in ring.iter_mut().enumerate() {
                let t = i as f32 / sr as f32;
                *sample = 0.008 * (2.0 * PI * 320.0 * t + ph).sin()
                    + 0.006 * (2.0 * PI * 1100.0 * t + ph * 1.3).sin()
                    + 0.004 * (2.0 * PI * 4800.0 * t + ph * 1.7).sin();
            }
            let _ = analyzer.analyze_ring(&ring, 0, 0.02, 0.02);
        }
        let steady = analyzer.analyze_ring(&ring, 0, 0.02, 0.02);
        assert!(
            steady.bands[2] > 0.20
                && steady.bands[2] < 0.78
                && steady.bands[4] > 0.20
                && steady.bands[4] < 0.78
                && steady.bands[6] > 0.18
                && steady.bands[6] < 0.78,
            "quiet YouTube bands should stay lively without pinning at ceiling: {:?}",
            steady.bands
        );

        // 2. Kick drum hit on top of the quiet track
        for (i, sample) in ring.iter_mut().enumerate() {
            let t = i as f32 / sr as f32;
            *sample += 0.032 * (2.0 * PI * 62.0 * t).sin();
        }
        let kick = analyzer.analyze_ring(&ring, 0, 0.05, 0.05);
        assert!(
            kick.bands[0] > 0.60 && kick.beat > 0.38,
            "kick drum must produce strong bass & beat: bass0={} beat={}",
            kick.bands[0],
            kick.beat
        );
    }

    #[test]
    fn loud_mastered_track_preserves_headroom_without_pinning_at_max() {
        let sr = 48_000u32;
        let mut analyzer = SpectrumAnalyzer::new(sr);
        let mut ring = [0.0f32; FFT_SIZE];

        // Dense loud mastered wall of sound (~-6 dBFS across bass, mids, and highs)
        for frame in 0..35 {
            let ph = frame as f32 * 0.51;
            for (i, sample) in ring.iter_mut().enumerate() {
                let t = i as f32 / sr as f32;
                *sample = 0.28 * (2.0 * PI * 95.0 * t + ph).sin()
                    + 0.22 * (2.0 * PI * 420.0 * t + ph * 1.2).sin()
                    + 0.18 * (2.0 * PI * 1800.0 * t + ph * 1.5).sin()
                    + 0.12 * (2.0 * PI * 6800.0 * t + ph * 1.9).sin();
            }
            let _ = analyzer.analyze_ring(&ring, 0, 0.85, 0.85);
        }
        let steady = analyzer.analyze_ring(&ring, 0, 0.85, 0.85);
        for (bi, &val) in steady.bands.iter().enumerate() {
            assert!(
                val < 0.82,
                "loud steady band {bi} should preserve headroom below 0.82, got {val:.3} (all={:?})",
                steady.bands
            );
        }
    }
}

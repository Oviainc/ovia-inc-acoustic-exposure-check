use std::f32::consts::PI;

pub struct WavData {
    pub sample_rate: u32,
    pub samples: Vec<f32>,
}

pub struct EventFeatures {
    pub start_ms: f64,
    pub duration_ms: f64,
    pub peak_freq_hz: f64,
    pub centroid_hz: f64,
    pub zero_crossing_rate: f64,
    pub peak_amplitude: f64,
    pub rms: f64,
}

fn read_u16(bytes: &[u8], at: usize) -> Result<u16, String> {
    bytes
        .get(at..at + 2)
        .map(|s| u16::from_le_bytes([s[0], s[1]]))
        .ok_or_else(|| "unexpected end of file".to_string())
}

fn read_u32(bytes: &[u8], at: usize) -> Result<u32, String> {
    bytes
        .get(at..at + 4)
        .map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
        .ok_or_else(|| "unexpected end of file".to_string())
}

/// Reads a PCM WAV file (16 bit, mono or stereo) into mono f32 samples.
/// Stereo input is averaged down to one channel.
pub fn read_wav(bytes: &[u8]) -> Result<WavData, String> {
    if bytes.len() < 44 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return Err("not a RIFF WAV file".to_string());
    }
    let mut sample_rate: u32 = 0;
    let mut channels: u16 = 1;
    let mut bits_per_sample: u16 = 16;
    let mut data: Option<&[u8]> = None;
    let mut pos = 12usize;
    while pos + 8 <= bytes.len() {
        let chunk_id = &bytes[pos..pos + 4];
        let chunk_size = read_u32(bytes, pos + 4)? as usize;
        let body_start = pos + 8;
        let body_end = (body_start + chunk_size).min(bytes.len());
        match chunk_id {
            b"fmt " => {
                let format = read_u16(bytes, body_start)?;
                if format != 1 {
                    return Err(format!("unsupported WAV format {format}, PCM only"));
                }
                channels = read_u16(bytes, body_start + 2)?;
                sample_rate = read_u32(bytes, body_start + 4)?;
                bits_per_sample = read_u16(bytes, body_start + 14)?;
            }
            b"data" => {
                data = Some(&bytes[body_start..body_end]);
            }
            _ => {}
        }
        pos = body_start + chunk_size + (chunk_size % 2);
    }
    if bits_per_sample != 16 {
        return Err(format!("unsupported bit depth {bits_per_sample}, 16 bit only"));
    }
    let data = data.ok_or_else(|| "no data chunk found".to_string())?;
    let frames = data.len() / 2 / channels.max(1) as usize;
    let mut samples = Vec::with_capacity(frames);
    for f in 0..frames {
        let mut acc = 0.0f32;
        for c in 0..channels.max(1) as usize {
            let idx = (f * channels.max(1) as usize + c) * 2;
            let v = i16::from_le_bytes([data[idx], data[idx + 1]]) as f32 / 32768.0;
            acc += v;
        }
        samples.push(acc / channels.max(1) as f32);
    }
    Ok(WavData {
        sample_rate,
        samples,
    })
}

/// Writes mono f32 samples as a 16 bit PCM WAV file. Used by the test suite
/// and available to callers that need a fixture on disk.
pub fn write_wav(sample_rate: u32, samples: &[f32]) -> Vec<u8> {
    let data_size = (samples.len() * 2) as u32;
    let mut out = Vec::with_capacity(44 + samples.len() * 2);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_size).to_le_bytes());
    out.extend_from_slice(b"WAVE");
    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&sample_rate.to_le_bytes());
    out.extend_from_slice(&(sample_rate * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_size.to_le_bytes());
    for s in samples {
        let v = (s.clamp(-1.0, 1.0) * 32767.0) as i16;
        out.extend_from_slice(&v.to_le_bytes());
    }
    out
}

/// Segments keystroke events by frame energy. Returns (start, end) sample
/// index pairs. Frames are 5 ms, runs separated by at most 60 ms merge, and
/// events shorter than 8 ms drop out as noise.
pub fn segment_events(samples: &[f32], sample_rate: u32) -> Vec<(usize, usize)> {
    let frame = ((sample_rate as f64 * 0.005) as usize).max(1);
    let n_frames = samples.len() / frame;
    if n_frames == 0 {
        return Vec::new();
    }
    let mut rms = Vec::with_capacity(n_frames);
    let mut max_rms = 0.0f32;
    for i in 0..n_frames {
        let seg = &samples[i * frame..(i + 1) * frame];
        let v = (seg.iter().map(|s| s * s).sum::<f32>() / seg.len() as f32).sqrt();
        if v > max_rms {
            max_rms = v;
        }
        rms.push(v);
    }
    if max_rms <= 0.0 {
        return Vec::new();
    }
    let threshold = (max_rms * 0.12).max(0.004);
    let max_gap_frames = 12usize; // 60 ms
    let mut runs: Vec<(usize, usize)> = Vec::new();
    let mut i = 0usize;
    while i < n_frames {
        if rms[i] > threshold {
            let start = i;
            let mut end = i;
            let mut gap = 0usize;
            let mut j = i + 1;
            while j < n_frames {
                if rms[j] > threshold {
                    end = j;
                    gap = 0;
                } else {
                    gap += 1;
                    if gap > max_gap_frames {
                        break;
                    }
                }
                j += 1;
            }
            runs.push((start, end));
            i = end + 1;
        } else {
            i += 1;
        }
    }
    let pad = (sample_rate as f64 * 0.005) as usize;
    let min_len = (sample_rate as f64 * 0.008) as usize;
    runs.iter()
        .map(|(s, e)| {
            let start = (s * frame).saturating_sub(pad);
            let end = (((e + 1) * frame) + pad).min(samples.len());
            (start, end)
        })
        .filter(|(s, e)| e - s >= min_len)
        .collect()
}

/// Extracts spectral features for one event: dominant frequency and spectral
/// centroid from a Hann windowed DFT over 200 to 6000 Hz, plus zero crossing
/// rate, peak amplitude and RMS.
pub fn extract_features(samples: &[f32], sample_rate: u32, start: usize, end: usize) -> EventFeatures {
    let seg = &samples[start..end];
    let n = seg.len();
    let sr = sample_rate as f64;
    let mut peak_amplitude = 0.0f64;
    let mut sum_sq = 0.0f64;
    let mut crossings = 0usize;
    for (i, s) in seg.iter().enumerate() {
        let v = *s as f64;
        if v.abs() > peak_amplitude {
            peak_amplitude = v.abs();
        }
        sum_sq += v * v;
        if i > 0 && (seg[i - 1] < 0.0) != (*s < 0.0) {
            crossings += 1;
        }
    }
    let rms = (sum_sq / n.max(1) as f64).sqrt();
    let zcr = crossings as f64 / (n as f64 / sr).max(1e-9) / 2.0;

    let freq_lo = 200.0f64;
    let freq_hi = 6000.0f64;
    let freq_step = 5.0f64;
    let bins = ((freq_hi - freq_lo) / freq_step) as usize + 1;
    let mut best_freq = freq_lo;
    let mut best_mag = -1.0f64;
    let mut mag_sum = 0.0f64;
    let mut weighted = 0.0f64;
    for b in 0..bins {
        let freq = freq_lo + b as f64 * freq_step;
        let mut re = 0.0f64;
        let mut im = 0.0f64;
        for (i, s) in seg.iter().enumerate() {
            let window = 0.5 - 0.5 * (2.0 * PI as f64 * i as f64 / (n.max(2) - 1) as f64).cos();
            let angle = -2.0 * PI as f64 * freq * i as f64 / sr;
            let v = *s as f64 * window;
            re += v * angle.cos();
            im += v * angle.sin();
        }
        let mag = (re * re + im * im).sqrt();
        if mag > best_mag {
            best_mag = mag;
            best_freq = freq;
        }
        mag_sum += mag;
        weighted += mag * freq;
    }
    let centroid = if mag_sum > 0.0 {
        weighted / mag_sum
    } else {
        0.0
    };
    EventFeatures {
        start_ms: start as f64 / sr * 1000.0,
        duration_ms: n as f64 / sr * 1000.0,
        peak_freq_hz: best_freq,
        centroid_hz: centroid,
        zero_crossing_rate: zcr,
        peak_amplitude,
        rms,
    }
}

/// Runs segmentation and feature extraction over a whole recording and
/// renders the result as JSON for the Python classifier.
pub fn features_json(wav: &WavData) -> String {
    let events = segment_events(&wav.samples, wav.sample_rate);
    let mut out = String::new();
    out.push_str(&format!(
        "{{\"sample_rate\":{},\"event_count\":{},\"events\":[",
        wav.sample_rate,
        events.len()
    ));
    for (i, (s, e)) in events.iter().enumerate() {
        let f = extract_features(&wav.samples, wav.sample_rate, *s, *e);
        if i > 0 {
            out.push(',');
        }
        out.push_str(&format!(
            "{{\"start_ms\":{:.1},\"duration_ms\":{:.1},\"peak_freq_hz\":{:.1},\"centroid_hz\":{:.1},\"zero_crossing_rate\":{:.1},\"peak_amplitude\":{:.3},\"rms\":{:.3}}}",
            f.start_ms,
            f.duration_ms,
            f.peak_freq_hz,
            f.centroid_hz,
            f.zero_crossing_rate,
            f.peak_amplitude,
            f.rms
        ));
    }
    out.push_str("]}");
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn synth_signal() -> (u32, Vec<f32>) {
        let sr = 22050u32;
        let mut samples = vec![0.0f32; sr as usize]; // 1 second
        let bursts = [(0.10f64, 1000.0f64), (0.40, 1500.0), (0.70, 2100.0)];
        for (at, freq) in bursts {
            let start = (at * sr as f64) as usize;
            let len = (0.04 * sr as f64) as usize;
            for i in 0..len {
                let t = i as f64 / sr as f64;
                let env = (-t * 90.0).exp();
                samples[start + i] +=
                    (env * (2.0 * PI as f64 * freq * t).sin() * 0.8) as f32;
            }
        }
        (sr, samples)
    }

    #[test]
    fn segments_three_bursts() {
        let (sr, samples) = synth_signal();
        let events = segment_events(&samples, sr);
        assert_eq!(events.len(), 3, "expected 3 events, got {}", events.len());
    }

    #[test]
    fn peak_frequencies_match_bursts() {
        let (sr, samples) = synth_signal();
        let events = segment_events(&samples, sr);
        let expected = [1000.0, 1500.0, 2100.0];
        assert_eq!(events.len(), expected.len());
        for ((s, e), want) in events.iter().zip(expected.iter()) {
            let f = extract_features(&samples, sr, *s, *e);
            assert!(
                (f.peak_freq_hz - want).abs() <= 40.0,
                "peak {} too far from expected {}",
                f.peak_freq_hz,
                want
            );
        }
    }

    #[test]
    fn silence_yields_no_events() {
        let samples = vec![0.0f32; 22050];
        assert!(segment_events(&samples, 22050).is_empty());
    }

    #[test]
    fn wav_round_trip() {
        let (sr, samples) = synth_signal();
        let bytes = write_wav(sr, &samples);
        let back = read_wav(&bytes).expect("round trip read");
        assert_eq!(back.sample_rate, sr);
        assert_eq!(back.samples.len(), samples.len());
        let events = segment_events(&back.samples, back.sample_rate);
        assert_eq!(events.len(), 3);
    }
}

//! Audio de la voz: a mono 16 kHz, a WAV en memoria (nunca en disco) y detección de silencio.

pub const RATE: u32 = 16_000;

/// Mezcla a mono y remuestrea (lineal) a 16 kHz en enteros de 16 bits.
pub fn to_mono_16k(samples: &[f32], channels: u16, rate: u32) -> Vec<i16> {
    let ch = channels.max(1) as usize;
    let mono: Vec<f32> = samples.chunks(ch).map(|f| f.iter().sum::<f32>() / f.len() as f32).collect();
    if mono.is_empty() || rate == 0 {
        return Vec::new();
    }
    let n = (mono.len() as u64 * RATE as u64 / rate as u64) as usize;
    let step = rate as f64 / RATE as f64;
    (0..n)
        .map(|i| {
            let pos = i as f64 * step;
            let j = pos as usize;
            let frac = (pos - j as f64) as f32;
            let a = mono[j.min(mono.len() - 1)];
            let b = mono[(j + 1).min(mono.len() - 1)];
            ((a + (b - a) * frac).clamp(-1.0, 1.0) * i16::MAX as f32) as i16
        })
        .collect()
}

/// Mezcla a mono sin cambiar la frecuencia.
pub fn to_mono(samples: &[f32], channels: u16) -> Vec<f32> {
    let ch = channels.max(1) as usize;
    samples.chunks(ch).map(|f| f.iter().sum::<f32>() / f.len() as f32).collect()
}

/// Remuestreo de calidad para Whisper: primero un filtro paso bajo (sinc con ventana de
/// Blackman, corte a 7,2 kHz) para que el ruido agudo del micrófono no se convierta en
/// sonidos falsos dentro de la voz, y después interpolación a 16 kHz.
pub fn resample_16k(mono: &[f32], rate: u32) -> Vec<i16> {
    if mono.is_empty() || rate == 0 {
        return Vec::new();
    }
    let filtered = if rate > RATE { low_pass(mono, 7_200.0 / rate as f32) } else { mono.to_vec() };
    let n = (filtered.len() as u64 * RATE as u64 / rate as u64) as usize;
    let step = rate as f64 / RATE as f64;
    (0..n)
        .map(|i| {
            let pos = i as f64 * step;
            let j = pos as usize;
            let frac = (pos - j as f64) as f32;
            let a = filtered[j.min(filtered.len() - 1)];
            let b = filtered[(j + 1).min(filtered.len() - 1)];
            ((a + (b - a) * frac).clamp(-1.0, 1.0) * i16::MAX as f32) as i16
        })
        .collect()
}

/// FIR paso bajo; `cut`: frecuencia de corte / frecuencia de muestreo.
fn low_pass(x: &[f32], cut: f32) -> Vec<f32> {
    const TAPS: usize = 101;
    let m = (TAPS - 1) as f32;
    let pi = std::f32::consts::PI;
    let mut h: Vec<f32> = (0..TAPS)
        .map(|i| {
            let t = i as f32 - m / 2.0;
            let sinc = if t == 0.0 { 2.0 * cut } else { (2.0 * pi * cut * t).sin() / (pi * t) };
            let w = 0.42 - 0.5 * (2.0 * pi * i as f32 / m).cos() + 0.08 * (4.0 * pi * i as f32 / m).cos();
            sinc * w
        })
        .collect();
    let sum: f32 = h.iter().sum();
    h.iter_mut().for_each(|v| *v /= sum);
    let half = TAPS / 2;
    (0..x.len())
        .map(|i| {
            let mut acc = 0.0;
            for (k, hk) in h.iter().enumerate() {
                let j = i as isize + k as isize - half as isize;
                if j >= 0 && (j as usize) < x.len() {
                    acc += hk * x[j as usize];
                }
            }
            acc
        })
        .collect()
}

/// Silencio que se añade delante y detrás (0,25 s): Whisper entiende mejor las frases cortas.
pub const PAD: usize = RATE as usize / 4;
/// Lo máximo que se sube una voz baja (más, y solo se subiría el ruido).
pub const MAX_GAIN: f32 = 8.0;

/// Clip listo para Whisper: volumen ajustado (pico al 90 %) y con silencio en los bordes.
pub fn for_whisper(pcm: &[i16]) -> Vec<i16> {
    let peak = pcm.iter().map(|v| v.unsigned_abs()).max().unwrap_or(0).max(1) as f32;
    let gain = (0.9 * i16::MAX as f32 / peak).min(MAX_GAIN);
    let mut out = vec![0i16; PAD];
    out.extend(pcm.iter().map(|&v| (v as f32 * gain).clamp(i16::MIN as f32, i16::MAX as f32) as i16));
    out.extend(std::iter::repeat_n(0i16, PAD));
    out
}

/// WAV PCM 16 bits mono.
pub fn wav_bytes(pcm: &[i16], rate: u32) -> Vec<u8> {
    let data = (pcm.len() * 2) as u32;
    let mut w = Vec::with_capacity(44 + data as usize);
    w.extend_from_slice(b"RIFF");
    w.extend_from_slice(&(36 + data).to_le_bytes());
    w.extend_from_slice(b"WAVEfmt ");
    w.extend_from_slice(&16u32.to_le_bytes());
    w.extend_from_slice(&1u16.to_le_bytes()); // PCM
    w.extend_from_slice(&1u16.to_le_bytes()); // mono
    w.extend_from_slice(&rate.to_le_bytes());
    w.extend_from_slice(&(rate * 2).to_le_bytes());
    w.extend_from_slice(&2u16.to_le_bytes());
    w.extend_from_slice(&16u16.to_le_bytes());
    w.extend_from_slice(b"data");
    w.extend_from_slice(&data.to_le_bytes());
    for s in pcm {
        w.extend_from_slice(&s.to_le_bytes());
    }
    w
}

/// Corta la grabación tras 1,2 s de silencio, solo después de haber oído voz.
pub struct Silence {
    heard: bool,
    quiet: usize,
}

impl Silence {
    pub fn new() -> Self {
        Silence { heard: false, quiet: 0 }
    }

    /// Añade un trozo a 16 kHz; true = ya puede terminar.
    pub fn push(&mut self, chunk: &[i16]) -> bool {
        if level(chunk) > VOICE_LEVEL {
            self.heard = true;
            self.quiet = 0;
        } else if self.heard {
            self.quiet += chunk.len();
        }
        self.heard && self.quiet >= (RATE as usize * 12) / 10
    }
}

/// Nivel (0..1) de un trozo, para las barras del notch.
pub fn level(chunk: &[i16]) -> f32 {
    if chunk.is_empty() {
        return 0.0;
    }
    let sum: f64 = chunk.iter().map(|&s| (s as f64) * (s as f64)).sum();
    ((sum / chunk.len() as f64).sqrt() / i16::MAX as f64) as f32
}

/// Por encima de este nivel se considera que hay voz.
// Unos -32 dBFS: la voz suave de un micrófono de portátil (-30 dBFS) cuenta, el ruido de la sala no.
const VOICE_LEVEL: f32 = 0.025;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stereo_48k_becomes_mono_16k() {
        let s = vec![0.5f32; 4800 * 2];
        let out = to_mono_16k(&s, 2, 48_000);
        assert_eq!(out.len(), 1600);
        assert!((out[10] as i32 - 16383).abs() < 3);
    }

    fn tone(freq: f32, rate: u32, secs: f32) -> Vec<f32> {
        (0..(rate as f32 * secs) as usize).map(|i| 0.5 * (2.0 * std::f32::consts::PI * freq * i as f32 / rate as f32).sin()).collect()
    }

    fn rms(x: &[i16]) -> f32 {
        let mid = &x[x.len() / 4..x.len() * 3 / 4]; // sin los bordes del filtro
        (mid.iter().map(|&v| (v as f32 / i16::MAX as f32).powi(2)).sum::<f32>() / mid.len() as f32).sqrt()
    }

    #[test]
    fn resampling_keeps_the_voice_band_and_blocks_hiss() {
        let voice = resample_16k(&tone(1000.0, 48_000, 1.0), 48_000);
        let hiss = resample_16k(&tone(10_000.0, 48_000, 1.0), 48_000);
        assert_eq!(voice.len(), 16_000);
        assert!(rms(&voice) > 0.3, "1 kHz pasa entero: {}", rms(&voice));
        assert!(rms(&hiss) < 0.02, "10 kHz no se cuela como un tono falso de 6 kHz: {}", rms(&hiss));
        let cd = resample_16k(&tone(1000.0, 44_100, 1.0), 44_100);
        assert_eq!(cd.len(), 16_000);
    }

    #[test]
    fn whisper_gets_a_padded_normalized_clip() {
        let quiet: Vec<i16> = (0..16_000).map(|i| if i % 2 == 0 { 3000 } else { -3000 }).collect();
        let out = for_whisper(&quiet);
        assert_eq!(out.len(), 16_000 + 2 * PAD);
        assert!(out[..PAD].iter().all(|&v| v == 0), "silencio delante");
        let peak = out.iter().map(|v| v.unsigned_abs()).max().unwrap();
        assert!(peak > 20_000, "la voz baja se sube: {peak}");
        let noise: Vec<i16> = vec![30; 16_000];
        assert!(for_whisper(&noise).iter().all(|v| v.unsigned_abs() <= 30 * MAX_GAIN as u16), "el ruido no se dispara");
    }

    #[test]
    fn wav_header() {
        let w = wav_bytes(&[1, -1, 3], RATE);
        assert_eq!(&w[0..4], b"RIFF");
        assert_eq!(&w[8..12], b"WAVE");
        assert_eq!(w.len(), 44 + 6);
        assert_eq!(u32::from_le_bytes(w[24..28].try_into().unwrap()), RATE);
    }

    #[test]
    fn quiet_speech_of_a_laptop_mic_still_counts_as_voice() {
        // Voz suave en un micrófono de portátil: unos -30 dBFS (RMS 0,032). No debe cortarse la frase.
        let soft: Vec<i16> = (0..1600).map(|i| ((i as f32 * 0.2).sin() * 0.045 * i16::MAX as f32) as i16).collect();
        let mut s = Silence::new();
        assert!(!s.push(&soft));
        assert!(s.heard, "la voz suave cuenta como voz");
        // El ruido de fondo de la sala (unos -45 dBFS) no.
        let hum: Vec<i16> = (0..1600).map(|i| ((i as f32 * 0.2).sin() * 0.008 * i16::MAX as f32) as i16).collect();
        let mut q = Silence::new();
        q.push(&hum);
        assert!(!q.heard, "el ruido de fondo no cuenta como voz");
    }

    #[test]
    fn silence_waits_for_voice_then_cuts_after_1_2_s() {
        let quiet = vec![0i16; 1600]; // 0,1 s
        let loud = vec![8000i16; 1600];
        let mut s = Silence::new();
        for _ in 0..30 {
            assert!(!s.push(&quiet), "sin voz no corta");
        }
        assert!(!s.push(&loud));
        for _ in 0..11 {
            assert!(!s.push(&quiet));
        }
        assert!(s.push(&quiet), "corta a los 1,2 s de silencio");
    }

    #[test]
    fn level_is_between_0_and_1() {
        assert_eq!(level(&[0; 10]), 0.0);
        assert!(level(&[i16::MAX; 10]) > 0.9);
    }
}

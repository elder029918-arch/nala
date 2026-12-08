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
const VOICE_LEVEL: f32 = 0.045;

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

    #[test]
    fn wav_header() {
        let w = wav_bytes(&[1, -1, 3], RATE);
        assert_eq!(&w[0..4], b"RIFF");
        assert_eq!(&w[8..12], b"WAVE");
        assert_eq!(w.len(), 44 + 6);
        assert_eq!(u32::from_le_bytes(w[24..28].try_into().unwrap()), RATE);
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

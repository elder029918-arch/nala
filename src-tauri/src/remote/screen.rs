//! Pantalla del PC en el móvil: fotos JPEG reducidas de la pantalla principal, una por petición.
//! Nada se guarda: cada imagen vive en memoria lo justo para enviarse.

/// Ancho máximo de la imagen (px). El móvil pide menos si su pantalla es pequeña.
pub const MAX_WIDTH: u32 = 1600;
pub const MIN_WIDTH: u32 = 320;
/// Ancho si el móvil no dice cuál quiere.
pub const DEFAULT_WIDTH: u32 = 1280;
/// Calidad JPEG: legible y ligera en Wi‑Fi.
pub const QUALITY: u8 = 60;

/// Sin imágenes durante este tiempo, el móvil dejó de mirar.
pub const IDLE_MS: u64 = 4_000;

/// Sabe si el móvil está mirando, para avisar en el PC al empezar y al terminar.
#[derive(Default)]
pub struct Watch {
    last: Option<u64>,
}

impl Watch {
    pub const fn new() -> Self {
        Watch { last: None }
    }
    /// Se pidió una imagen. `true` si con ella empieza a mirar.
    pub fn frame(&mut self, now: u64) -> bool {
        let start = self.last.is_none_or(|l| now.saturating_sub(l) >= IDLE_MS);
        self.last = Some(now);
        start
    }
    /// `true` (una sola vez) cuando lleva un rato sin pedir imágenes.
    pub fn idle(&mut self, now: u64) -> bool {
        match self.last {
            Some(l) if now.saturating_sub(l) >= IDLE_MS => {
                self.last = None;
                true
            }
            _ => false,
        }
    }
}

/// Tamaño de la imagen: ancho `want` (acotado) sin agrandar y con la misma proporción.
pub fn fit(w: u32, h: u32, want: u32) -> (u32, u32) {
    let nw = want.clamp(MIN_WIDTH, MAX_WIDTH).min(w).max(1);
    let nh = ((h as u64 * nw as u64) / w.max(1) as u64).max(1) as u32;
    (nw, nh)
}

/// Reduce una imagen BGRA promediando cada bloque (sin dientes de sierra en el texto).
pub fn downscale(px: &[u8], w: u32, h: u32, nw: u32, nh: u32) -> Vec<u8> {
    if nw == w && nh == h {
        return px.to_vec();
    }
    let mut out = vec![0u8; (nw * nh * 4) as usize];
    for y in 0..nh {
        let y0 = y * h / nh;
        let y1 = ((y + 1) * h / nh).max(y0 + 1).min(h);
        for x in 0..nw {
            let x0 = x * w / nw;
            let x1 = ((x + 1) * w / nw).max(x0 + 1).min(w);
            let mut acc = [0u32; 4];
            for sy in y0..y1 {
                let row = (sy * w) as usize * 4;
                for sx in x0..x1 {
                    let i = row + sx as usize * 4;
                    for c in 0..4 {
                        acc[c] += px[i + c] as u32;
                    }
                }
            }
            let n = (y1 - y0) * (x1 - x0);
            let o = ((y * nw + x) * 4) as usize;
            for c in 0..4 {
                out[o + c] = (acc[c] / n) as u8;
            }
        }
    }
    out
}

/// JPEG de una imagen BGRA.
pub fn encode(px: &[u8], w: u32, h: u32) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    let enc = jpeg_encoder::Encoder::new(&mut out, QUALITY);
    enc.encode(px, u16::try_from(w).ok()?, u16::try_from(h).ok()?, jpeg_encoder::ColorType::Bgra).ok()?;
    Some(out)
}

/// Tamaño de la pantalla principal en píxeles físicos.
#[cfg(windows)]
pub fn screen_size() -> (i32, i32) {
    use windows::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CXSCREEN, SM_CYSCREEN};
    unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) }
}

#[cfg(not(windows))]
pub fn screen_size() -> (i32, i32) {
    (0, 0)
}

/// Foto JPEG de la pantalla principal, de unos `want` px de ancho.
#[cfg(windows)]
pub fn frame(want: u32) -> Option<Vec<u8>> {
    let (w, h) = screen_size();
    let px = crate::ocr::capture::capture_with_cursor(0, 0, w, h)?;
    let (w, h) = (w as u32, h as u32);
    let (nw, nh) = fit(w, h, want);
    encode(&downscale(&px, w, h, nw, nh), nw, nh)
}

#[cfg(not(windows))]
pub fn frame(_want: u32) -> Option<Vec<u8>> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fit_keeps_proportion_and_never_upscales() {
        assert_eq!(fit(1920, 1080, 960), (960, 540));
        assert_eq!(fit(1920, 1080, 5000), (1600, 900));
        assert_eq!(fit(1280, 720, 1600), (1280, 720), "no agranda");
        assert_eq!(fit(1920, 1080, 10), (320, 180));
    }

    #[test]
    fn downscale_averages_blocks() {
        // 2×1 → 1×1: blanco y negro dan gris.
        let px = [255, 255, 255, 255, 0, 0, 0, 255];
        assert_eq!(downscale(&px, 2, 1, 1, 1), vec![127, 127, 127, 255]);
        let big = vec![10u8; 1920 * 1080 * 4];
        assert_eq!(downscale(&big, 1920, 1080, 960, 540).len(), 960 * 540 * 4);
    }

    #[test]
    fn watch_reports_start_and_stop_once() {
        let mut w = Watch::default();
        assert!(w.frame(1_000), "primera imagen: empieza");
        assert!(!w.frame(1_200));
        assert!(!w.idle(1_200 + IDLE_MS - 1));
        assert!(w.idle(1_200 + IDLE_MS), "sin imágenes un rato: terminó");
        assert!(!w.idle(9_999_999), "solo se avisa una vez");
        assert!(w.frame(10_000_000), "vuelve a mirar: aviso nuevo");
    }

    #[test]
    fn encodes_a_jpeg() {
        let px = vec![200u8; 64 * 32 * 4];
        let j = encode(&px, 64, 32).unwrap();
        assert_eq!(&j[..2], &[0xFF, 0xD8], "cabecera JPEG");
        assert_eq!(&j[j.len() - 2..], &[0xFF, 0xD9]);
    }

}

#[cfg(all(test, windows))]
mod real {
    #[test]
    #[ignore = "captura la pantalla real (no guarda nada)"]
    fn real_frame_size_and_time() {
        let (w, h) = super::screen_size();
        let t = std::time::Instant::now();
        let j = super::frame(1280).unwrap();
        println!("pantalla {w}x{h}: jpeg {} KB en {} ms", j.len() / 1024, t.elapsed().as_millis());
    }
}

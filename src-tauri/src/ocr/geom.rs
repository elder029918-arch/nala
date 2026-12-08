//! Cálculos puros del OCR: escala de la imagen, recorte y unión de líneas.

/// Factor de escala para el OCR de Windows: ×2 si el texto es bajo (< 40 px de alto),
/// reducción si algún lado supera `max_dim`; nunca más de ×4.
pub fn scale_for_ocr(w: u32, h: u32, max_dim: u32) -> f32 {
    let longest = w.max(h).max(1) as f32;
    let fit = max_dim as f32 / longest;
    if fit < 1.0 {
        return fit;
    }
    let want: f32 = if h < 40 { 2.0 } else { 1.0 };
    want.min(4.0).min(fit).max(1.0)
}

/// Une las líneas reconocidas con saltos de línea, sin vacías ni espacios sobrantes.
pub fn join_lines(lines: &[String]) -> String {
    lines.iter().map(|l| l.trim()).filter(|l| !l.is_empty()).collect::<Vec<_>>().join("\n")
}

/// Redimensiona una imagen BGRA (bilineal). Devuelve los píxeles y el nuevo tamaño.
pub fn resize_bgra(src: &[u8], w: u32, h: u32, factor: f32) -> (Vec<u8>, u32, u32) {
    let nw = ((w as f32 * factor).round() as u32).max(1);
    let nh = ((h as f32 * factor).round() as u32).max(1);
    if nw == w && nh == h {
        return (src.to_vec(), w, h);
    }
    let mut out = vec![0u8; (nw * nh * 4) as usize];
    let px = |x: u32, y: u32, c: usize| src[((y * w + x) * 4) as usize + c] as f32;
    for y in 0..nh {
        let sy = ((y as f32 + 0.5) / factor - 0.5).clamp(0.0, (h - 1) as f32);
        let (y0, fy) = (sy.floor() as u32, sy.fract());
        let y1 = (y0 + 1).min(h - 1);
        for x in 0..nw {
            let sx = ((x as f32 + 0.5) / factor - 0.5).clamp(0.0, (w - 1) as f32);
            let (x0, fx) = (sx.floor() as u32, sx.fract());
            let x1 = (x0 + 1).min(w - 1);
            for c in 0..4 {
                let top = px(x0, y0, c) * (1.0 - fx) + px(x1, y0, c) * fx;
                let bottom = px(x0, y1, c) * (1.0 - fx) + px(x1, y1, c) * fx;
                out[((y * nw + x) * 4) as usize + c] = (top * (1.0 - fy) + bottom * fy).round() as u8;
            }
        }
    }
    (out, nw, nh)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_text_is_doubled() {
        assert_eq!(scale_for_ocr(300, 20, 2600), 2.0);
        assert_eq!(scale_for_ocr(300, 200, 2600), 1.0);
    }

    #[test]
    fn huge_selection_is_reduced_to_max_dim() {
        let f = scale_for_ocr(5200, 1000, 2600);
        assert!((f - 0.5).abs() < 1e-6);
    }

    #[test]
    fn doubling_never_exceeds_max_dim() {
        // 2000 px de ancho y 30 de alto: ×2 daría 4000 > 2600.
        let f = scale_for_ocr(2000, 30, 2600);
        assert!((2000.0 * f) <= 2600.0 && f >= 1.0);
    }

    #[test]
    fn lines_are_trimmed_and_joined() {
        let l = vec!["  Hola ".to_string(), "".into(), "mundo".into(), "   ".into()];
        assert_eq!(join_lines(&l), "Hola\nmundo");
        assert_eq!(join_lines(&[]), "");
    }

    #[test]
    fn resize_doubles_dimensions_and_keeps_color() {
        let px = [10u8, 20, 30, 255].repeat(4); // 2×2 de un solo color
        let (out, w, h) = resize_bgra(&px, 2, 2, 2.0);
        assert_eq!((w, h), (4, 4));
        assert_eq!(out.len(), 4 * 4 * 4);
        assert!(out.chunks(4).all(|p| p == [10, 20, 30, 255]));
    }
}

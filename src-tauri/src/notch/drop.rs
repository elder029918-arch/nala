//! Soltar archivos en el notch: mientras se arrastra algo cerca, la ventana acepta el ratón para
//! que Windows la ofrezca como destino (si no, sale el cursor de prohibido).

use super::geometry::Rect;

/// Margen alrededor del área clicable, en px CSS, donde un arrastre ya cuenta como "cerca".
const DROP_MARGIN_CSS: f64 = 48.0;

/// La ventana acepta el ratón dentro de su área clicable, o cerca de ella con el botón pulsado.
pub fn accept_mouse(inside_hit: bool, in_drop_zone: bool, left_down: bool) -> bool {
    inside_hit || (left_down && in_drop_zone)
}

/// Área clicable ampliada por `DROP_MARGIN_CSS` (escalado al monitor) en cada lado.
pub fn drop_zone(hit: Rect, scale: f64) -> Rect {
    let m = (DROP_MARGIN_CSS * scale).round() as i32;
    Rect { x: hit.x - m, y: hit.y - m, w: hit.w + 2 * m, h: hit.h + 2 * m }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inside_always_accepts() {
        assert!(accept_mouse(true, false, false));
    }

    #[test]
    fn drag_near_the_notch_accepts() {
        assert!(accept_mouse(false, true, true));
    }

    #[test]
    fn hover_near_without_button_passes_through() {
        assert!(!accept_mouse(false, true, false));
    }

    #[test]
    fn button_down_far_away_passes_through() {
        assert!(!accept_mouse(false, false, true));
    }

    #[test]
    fn zone_grows_48_css_px_scaled() {
        let z = drop_zone(Rect { x: 100, y: 0, w: 200, h: 34 }, 1.5);
        assert_eq!((z.x, z.y, z.w, z.h), (28, -72, 344, 178));
    }
}

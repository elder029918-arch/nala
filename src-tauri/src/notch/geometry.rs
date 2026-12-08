//! Cálculo de dónde va la ventana del notch.

use crate::settings::Attach;
use serde::Serialize;

/// Tamaño base (a escala 1.0) de la ventana del notch: cabe el notch abierto
/// a 150 % y la zona de la mascota bajo la píldora.
pub const NOTCH_WINDOW_BASE: (i32, i32) = (880, 320);

/// Separación del borde superior cuando el notch flota.
const FLOATING_GAP: f64 = 8.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Rect {
    pub fn contains(&self, px: i32, py: i32) -> bool {
        px >= self.x && px < self.x + self.w && py >= self.y && py < self.y + self.h
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct MonitorInfo {
    pub id: String,
    pub rect: Rect,
    pub scale: f64,
    pub primary: bool,
}

/// Hay que recolocar si cambian monitores, resolución, posición o escalado DPI.
pub fn monitors_changed(prev: &[MonitorInfo], cur: &[MonitorInfo]) -> bool {
    prev != cur
}

/// El monitor elegido; si ya no existe, el principal; si no hay principal, el primero.
pub fn pick_monitor<'a>(monitors: &'a [MonitorInfo], wanted: Option<&str>) -> Option<&'a MonitorInfo> {
    wanted
        .and_then(|id| monitors.iter().find(|m| m.id == id))
        .or_else(|| monitors.iter().find(|m| m.primary))
        .or_else(|| monitors.first())
}

/// Rect físico de la ventana: tamaño base × escala del monitor, centrada arriba.
/// Con el notch oculto la ventana siempre toca el borde (la franja que lo despliega está ahí);
/// el hueco del modo flotante lo pone entonces el frontend.
pub fn window_rect(mon: &MonitorInfo, base_w: i32, base_h: i32, attach: Attach, hide_when_idle: bool) -> Rect {
    let w = (base_w as f64 * mon.scale).round() as i32;
    let h = (base_h as f64 * mon.scale).round() as i32;
    let gap = match attach {
        Attach::Joined => 0,
        Attach::Floating if hide_when_idle => 0,
        Attach::Floating => (FLOATING_GAP * mon.scale).round() as i32,
    };
    Rect { x: mon.rect.x + (mon.rect.w - w) / 2, y: mon.rect.y + gap, w, h }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Attach;

    fn mon(id: &str, x: i32, w: i32, scale: f64, primary: bool) -> MonitorInfo {
        MonitorInfo { id: id.into(), rect: Rect { x, y: 0, w, h: 1080 }, scale, primary }
    }

    #[test]
    fn picks_wanted() {
        let m = [mon("A", 0, 1920, 1.0, true), mon("B", 1920, 2560, 1.5, false)];
        assert_eq!(pick_monitor(&m, Some("B")).unwrap().id, "B");
    }

    #[test]
    fn missing_monitor_falls_back_to_primary() {
        let m = [mon("A", 0, 1920, 1.0, false), mon("B", 1920, 1920, 1.0, true)];
        assert_eq!(pick_monitor(&m, Some("Z")).unwrap().id, "B");
    }

    #[test]
    fn no_monitors_none() {
        assert!(pick_monitor(&[], None).is_none());
    }

    #[test]
    fn centered_top_scaled() {
        let m = mon("B", 1920, 2560, 1.5, true);
        let r = window_rect(&m, 640, 300, Attach::Joined, false);
        assert_eq!(r, Rect { x: 1920 + (2560 - 960) / 2, y: 0, w: 960, h: 450 });
    }

    #[test]
    fn hidden_floating_notch_touches_the_top_edge() {
        let m = mon("A", 0, 1920, 1.5, true);
        assert_eq!(window_rect(&m, 640, 300, Attach::Floating, true).y, 0);
        assert_eq!(window_rect(&m, 640, 300, Attach::Floating, false).y, 12);
    }

    #[test]
    fn floating_offset() {
        let m = mon("A", 0, 1920, 1.0, true);
        assert_eq!(window_rect(&m, 640, 300, Attach::Floating, false).y, 8);
    }

    #[test]
    fn monitors_changed_on_scale_or_resolution() {
        let a = MonitorInfo { id: "m".into(), rect: Rect { x: 0, y: 0, w: 1920, h: 1080 }, scale: 1.25, primary: true };
        let mut dpi = a.clone();
        dpi.scale = 1.5;
        let mut res = a.clone();
        res.rect.w = 2560;
        assert!(!monitors_changed(&[a.clone()], &[a.clone()]));
        assert!(monitors_changed(&[a.clone()], &[dpi]));
        assert!(monitors_changed(&[a], &[res]));
    }
}

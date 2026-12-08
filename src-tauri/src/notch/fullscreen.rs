//! Decide si la app en primer plano está a pantalla completa.

use super::geometry::Rect;

/// Clases de ventana del escritorio y la barra de tareas: nunca cuentan como pantalla completa.
const SHELL_CLASSES: [&str; 3] = ["Progman", "WorkerW", "Shell_TrayWnd"];

/// Verdadero si la ventana en primer plano cubre todo el monitor y no es el escritorio.
pub fn is_fullscreen(fg: Option<&Rect>, fg_class: &str, monitor: &Rect) -> bool {
    let Some(r) = fg else { return false };
    if SHELL_CLASSES.contains(&fg_class) {
        return false;
    }
    r.x <= monitor.x
        && r.y <= monitor.y
        && r.x + r.w >= monitor.x + monitor.w
        && r.y + r.h >= monitor.y + monitor.h
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::notch::geometry::Rect;

    #[test]
    fn video_fullscreen() {
        let m = Rect { x: 0, y: 0, w: 1920, h: 1080 };
        assert!(is_fullscreen(Some(&m), "Chrome_WidgetWin_1", &m));
    }

    #[test]
    fn desktop_is_not_fullscreen() {
        let m = Rect { x: 0, y: 0, w: 1920, h: 1080 };
        assert!(!is_fullscreen(Some(&m), "WorkerW", &m));
        assert!(!is_fullscreen(Some(&m), "Progman", &m));
    }

    #[test]
    fn maximized_window_is_not_fullscreen() {
        let m = Rect { x: 0, y: 0, w: 1920, h: 1080 };
        let r = Rect { x: 0, y: 0, w: 1920, h: 1032 };
        assert!(!is_fullscreen(Some(&r), "Notepad", &m));
    }

    #[test]
    fn none_foreground() {
        assert!(!is_fullscreen(None, "", &Rect { x: 0, y: 0, w: 1, h: 1 }));
    }
}

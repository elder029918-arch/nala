//! OCR con Ctrl+Alt+T: eliges un área de la pantalla y su texto se copia (Windows.Media.Ocr).
#[cfg(windows)]
pub mod capture;
#[cfg(windows)]
mod engine;
pub mod geom;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindowBuilder};

const LABEL: &str = "ocr";
pub const SHORTCUT: &str = "ctrl+alt+t";

#[derive(Deserialize, Clone, Copy, Debug)]
pub struct RectPx {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

#[derive(Serialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct OcrPayload {
    pub text: Option<String>,
    /// "noLanguage" | "noText" | "failed"
    pub error: Option<&'static str>,
}

fn cursor() -> (f64, f64) {
    #[cfg(windows)]
    {
        let (x, y) = crate::notch::cursor_physical();
        (x as f64, y as f64)
    }
    #[cfg(not(windows))]
    (0.0, 0.0)
}

/// Abre la superposición de selección en el monitor del cursor (si no está ya abierta).
pub fn start(app: &AppHandle) {
    if let Some(w) = app.get_webview_window(LABEL) {
        let _ = w.set_focus();
        return;
    }
    let (cx, cy) = cursor();
    let monitor = app
        .monitor_from_point(cx, cy)
        .ok()
        .flatten()
        .or_else(|| app.primary_monitor().ok().flatten());
    let Some(m) = monitor else { return };
    let (pos, size, scale) = (*m.position(), *m.size(), m.scale_factor());
    let url = format!("ocr.html?x={}&y={}&s={}", pos.x, pos.y, scale);
    let built = WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App(url.into()))
        .title("Nala OCR")
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .resizable(false)
        .visible(false)
        .build();
    if let Ok(w) = built {
        let _ = w.set_position(PhysicalPosition::new(pos.x, pos.y));
        let _ = w.set_size(PhysicalSize::new(size.width, size.height));
        // Se muestra cuando la página avisa (`ocr_ready`); si no carga, nunca debe quedar una
        // ventana invisible encima tragándose los clics.
        let app = app.clone();
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_secs(4));
            if let Some(w) = app.get_webview_window(LABEL) {
                if !w.is_visible().unwrap_or(false) {
                    let _ = w.destroy();
                }
            }
        });
    }
}

/// La superposición ya está pintada: mostrarla y darle el foco (para que Esc funcione).
#[tauri::command]
pub async fn ocr_ready(app: AppHandle) {
    if let Some(w) = app.get_webview_window(LABEL) {
        let _ = w.show();
        let _ = w.set_focus();
    }
}

#[tauri::command]
pub async fn ocr_start(app: AppHandle) {
    start(&app);
}

/// Cierra la superposición; con un área, la captura, reconoce el texto, lo copia y avisa al notch.
#[tauri::command]
pub async fn ocr_finish(app: AppHandle, rect: Option<RectPx>) {
    if let Some(w) = app.get_webview_window(LABEL) {
        let _ = w.destroy();
    }
    let Some(rect) = rect else { return };
    if rect.w < 8 || rect.h < 8 {
        return;
    }
    std::thread::spawn(move || {
        // Deja que Windows repinte lo que había bajo la superposición.
        std::thread::sleep(std::time::Duration::from_millis(150));
        let payload = run(rect);
        let _ = app.emit("nala://ocr", payload);
    });
}

#[cfg(windows)]
fn run(r: RectPx) -> OcrPayload {
    crate::media::init_com_thread();
    let Some(px) = capture::capture(r.x, r.y, r.w, r.h) else {
        return OcrPayload { text: None, error: Some("failed") };
    };
    match engine::recognize(&px, r.w as u32, r.h as u32) {
        Ok(text) if text.is_empty() => OcrPayload { text: None, error: Some("noText") },
        Ok(text) => {
            crate::clipboard::win::write_text(&text);
            OcrPayload { text: Some(text), error: None }
        }
        Err(engine::OcrError::NoLanguage) => OcrPayload { text: None, error: Some("noLanguage") },
        Err(engine::OcrError::Failed) => OcrPayload { text: None, error: Some("failed") },
    }
}

#[cfg(not(windows))]
fn run(_: RectPx) -> OcrPayload {
    OcrPayload { text: None, error: Some("failed") }
}

#[tauri::command]
pub fn ocr_languages() -> Vec<String> {
    #[cfg(windows)]
    {
        crate::media::init_com_thread();
        return engine::languages();
    }
    #[cfg(not(windows))]
    vec![]
}

/// Registra Ctrl+Alt+T. Si otra app ya lo usa, Nala sigue sin el atajo.
pub fn register_shortcut(app: &AppHandle) {
    use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};
    let _ = app.global_shortcut().on_shortcut(SHORTCUT, |app, _sc, ev| {
        if ev.state == ShortcutState::Pressed {
            start(app);
        }
    });
}

#[cfg(all(test, windows))]
mod probe {
    /// Captura 400×200 arriba a la izquierda y la reconoce; imprime solo cuántos caracteres.
    #[test]
    #[ignore]
    fn probe_ocr() {
        crate::media::init_com_thread();
        println!("idiomas={:?}", super::engine::languages());
        let px = super::capture::capture(0, 0, 400, 200).expect("captura");
        let r = super::engine::recognize(&px, 400, 200);
        println!("resultado={:?}", r.map(|t| t.chars().count()));
    }
}

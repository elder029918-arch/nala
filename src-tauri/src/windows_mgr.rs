//! Ventana de ajustes: se crea al abrirla y se destruye al cerrarla.

use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

pub const SETTINGS_LABEL: &str = "settings";

/// Abre (o enfoca) Ajustes. Se puede llamar desde cualquier hilo: en Windows, crear una
/// webview desde el hilo principal (bandeja, instancia única) bloquea la app, así que la
/// ventana se crea siempre en un hilo aparte.
pub fn open_settings(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || {
        if let Some(win) = app.get_webview_window(SETTINGS_LABEL) {
            let _ = win.unminimize();
            let _ = win.show();
            let _ = win.set_focus();
            return;
        }
        let _ = WebviewWindowBuilder::new(&app, SETTINGS_LABEL, WebviewUrl::App("settings.html".into()))
            .title("Nala · Ajustes")
            .inner_size(720.0, 560.0)
            .min_inner_size(560.0, 420.0)
            .center()
            .build();
    });
}

#[tauri::command]
pub fn open_settings_cmd(app: AppHandle) {
    open_settings(&app);
}

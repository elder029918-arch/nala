//! Ventana de ajustes: se crea al abrirla y se destruye al cerrarla.

use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder};

pub const SETTINGS_LABEL: &str = "settings";

/// Abre (o enfoca) Ajustes. Se puede llamar desde cualquier hilo: en Windows, crear una
/// webview desde el hilo principal (bandeja, instancia única) bloquea la app, así que la
/// ventana se crea siempre en un hilo aparte.
pub fn open_settings(app: &AppHandle) {
    open_settings_at(app, None);
}

/// Abre los ajustes; con `section`, en esa sección (p. ej. "weather").
pub fn open_settings_at(app: &AppHandle, section: Option<String>) {
    let app = app.clone();
    let section = section.filter(|s| !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric()));
    std::thread::spawn(move || {
        if let Some(win) = app.get_webview_window(SETTINGS_LABEL) {
            let _ = win.unminimize();
            let _ = win.show();
            let _ = win.set_focus();
            if let Some(sec) = section {
                let _ = win.emit("nala://settings-section", sec);
            }
            return;
        }
        let url = match &section {
            Some(sec) => format!("settings.html#{sec}"),
            None => "settings.html".into(),
        };
        let base = || {
            WebviewWindowBuilder::new(&app, SETTINGS_LABEL, WebviewUrl::App(url.clone().into()))
                .title("Nala · Ajustes")
                .inner_size(720.0, 560.0)
                .min_inner_size(560.0, 420.0)
                .center()
        };
        // La cachorrita en la barra de título y en la barra de tareas.
        let builder = match app.default_window_icon().cloned() {
            Some(icon) => base().icon(icon).unwrap_or_else(|_| base()),
            None => base(),
        };
        let _ = builder.build();
    });
}

#[tauri::command]
pub fn open_settings_cmd(app: AppHandle, section: Option<String>) {
    open_settings_at(&app, section);
}

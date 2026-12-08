//! Notificaciones de Windows en el notch (necesita identidad de paquete; ver scripts/notify-setup.ps1).
//! El contenido solo vive en memoria: nunca se escribe en disco ni en logs.
pub mod model;
#[cfg(windows)]
mod win;

use std::collections::HashSet;
use std::time::Duration;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

use crate::settings::SettingsState;
use model::{for_frontend, new_items, valid_aumid};

#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Status {
    /// Falta registrar el paquete (scripts/notify-setup.ps1).
    NoIdentity,
    /// Windows aún no ha preguntado o no se ha respondido.
    Pending,
    Denied,
    Ok,
    Unsupported,
}

#[cfg(windows)]
fn status() -> Status {
    win::status()
}
#[cfg(not(windows))]
fn status() -> Status {
    Status::Unsupported
}

#[tauri::command]
pub fn notify_status() -> Status {
    status()
}

/// Vuelve a pedir el permiso de Windows (botón en Ajustes).
#[tauri::command]
pub fn notify_request(app: AppHandle) {
    #[cfg(windows)]
    let _ = app.run_on_main_thread(win::request_access);
    #[cfg(not(windows))]
    let _ = app;
}

/// Abre la app que envió la notificación.
#[tauri::command]
pub fn notify_open(aumid: String) -> Result<(), String> {
    if !valid_aumid(&aumid) {
        return Err("No sé abrir esa app".into());
    }
    std::process::Command::new("explorer.exe")
        .arg(format!("shell:AppsFolder\\{aumid}"))
        .spawn()
        .map(|_| ())
        .map_err(|_| "No pude abrir la app".into())
}

/// Sondea cada 2 s y emite `nala://notification` con las nuevas. Sin identidad no hace nada.
pub fn spawn(app: AppHandle) {
    #[cfg(windows)]
    std::thread::spawn(move || {
        if !win::has_identity() {
            return;
        }
        if win::status() == Status::Pending {
            let _ = app.run_on_main_thread(win::request_access);
        }
        let mut seen: Option<HashSet<u32>> = None;
        loop {
            let cfg = app.state::<SettingsState>().0.lock().unwrap().notifications.clone();
            if !cfg.enabled || win::status() != Status::Ok {
                seen = None;
                std::thread::sleep(Duration::from_secs(10));
                continue;
            }
            let current = win::read_toasts();
            let ids: HashSet<u32> = current.iter().map(|n| n.id).collect();
            // La primera lectura solo marca las que ya había: no se repasan notificaciones viejas.
            if let Some(prev) = &seen {
                for n in new_items(prev, current) {
                    let _ = app.emit("nala://notification", for_frontend(n, cfg.preview));
                }
            }
            seen = Some(ids);
            std::thread::sleep(Duration::from_secs(2));
        }
    });
    #[cfg(not(windows))]
    let _ = app;
}

//! Historial de portapapeles y acciones de la estantería.
pub mod history;
#[cfg(windows)]
pub mod win;

use std::sync::Mutex;
use std::time::Duration;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

use crate::settings::{data_dir, SettingsState};
use crate::store;
use history::ClipItem;

const STORE: &str = "clipboard";

#[derive(Default)]
pub struct ClipboardState(pub Mutex<Vec<ClipItem>>);

fn store_dir() -> std::path::PathBuf {
    data_dir().join("data")
}

fn persist_to(dir: &std::path::Path, items: &[ClipItem]) -> std::io::Result<()> {
    store::save(dir, STORE, &serde_json::to_value(items).unwrap_or_default())
}

fn load_saved(dir: &std::path::Path) -> Vec<ClipItem> {
    store::load(dir, STORE)
        .ok()
        .and_then(|v| serde_json::from_value::<Vec<ClipItem>>(v).ok())
        .map(|v| v.into_iter().take(history::MAX_ITEMS).collect())
        .unwrap_or_default()
}

fn forget_in(dir: &std::path::Path) {
    let _ = std::fs::remove_file(dir.join(format!("{STORE}.json")));
}

fn persist(items: &[ClipItem]) {
    let _ = persist_to(&store_dir(), items);
}

fn forget() {
    forget_in(&store_dir());
}

fn now_ms() -> i64 {
    chrono::Utc::now().timestamp_millis()
}

#[tauri::command]
pub fn clipboard_history(state: tauri::State<'_, ClipboardState>) -> Vec<ClipItem> {
    state.0.lock().unwrap().clone()
}

/// Vuelve a poner un texto del historial en el portapapeles (el vigilante lo subirá arriba).
#[tauri::command]
pub fn clipboard_copy(text: String) -> bool {
    #[cfg(windows)]
    return win::write_text(&text);
    #[cfg(not(windows))]
    return { let _ = text; false };
}

#[tauri::command]
pub fn clipboard_clear(app: AppHandle) {
    let state = app.state::<ClipboardState>();
    state.0.lock().unwrap().clear();
    forget();
    let _ = app.emit("nala://clipboard", Vec::<ClipItem>::new());
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PathInfo {
    exists: bool,
    is_dir: bool,
}

/// Async: `metadata` de una unidad de red o USB desconectada puede tardar segundos.
#[tauri::command]
pub async fn path_info(paths: Vec<String>) -> Vec<PathInfo> {
    paths
        .iter()
        .map(|p| {
            let m = std::fs::metadata(p);
            PathInfo { exists: m.is_ok(), is_dir: m.map(|m| m.is_dir()).unwrap_or(false) }
        })
        .collect()
}

/// Async: ShellExecute puede mostrar el diálogo "Abrir con" y no debe bloquear la interfaz.
#[tauri::command]
pub async fn shelf_open(path: String) -> bool {
    #[cfg(windows)]
    return tauri::async_runtime::spawn_blocking(move || {
        crate::media::init_com_thread();
        win::open(&path)
    })
    .await
    .unwrap_or(false);
    #[cfg(not(windows))]
    return { let _ = path; false };
}

#[tauri::command]
pub fn shelf_copy(paths: Vec<String>) -> bool {
    #[cfg(windows)]
    return win::write_files(&paths);
    #[cfg(not(windows))]
    return { let _ = paths; false };
}

/// Arrastra un archivo de la estantería a otra app. Async para que `run_on_main_thread` lo encole
/// en el bucle de eventos en vez de correr el arrastre modal dentro del callback de WebView2.
#[tauri::command]
pub async fn shelf_drag_out(app: AppHandle, path: String) {
    #[cfg(windows)]
    let _ = app.run_on_main_thread(move || {
        win::drag_out(&path);
    });
    #[cfg(not(windows))]
    let _ = (app, path);
}

/// Carga el historial guardado (solo si "recordar" está activo) y vigila el portapapeles.
pub fn spawn(app: AppHandle) {
    let remember = app.state::<SettingsState>().0.lock().unwrap().clipboard.remember;
    if remember {
        *app.state::<ClipboardState>().0.lock().unwrap() = load_saved(&store_dir());
    } else {
        forget();
    }
    #[cfg(windows)]
    std::thread::spawn(move || {
        let mut last_seq = win::sequence();
        let mut was_remember = remember;
        loop {
            std::thread::sleep(Duration::from_millis(500));
            let cfg = app.state::<SettingsState>().0.lock().unwrap().clipboard.clone();
            let state = app.state::<ClipboardState>();
            if cfg.remember != was_remember {
                if cfg.remember { persist(&state.0.lock().unwrap()) } else { forget() }
                was_remember = cfg.remember;
            }
            let seq = win::sequence();
            if seq == last_seq {
                continue;
            }
            if !cfg.enabled {
                last_seq = seq;
                continue;
            }
            let Ok(text) = win::read_text() else { continue }; // ocupado: reintenta en el próximo tick
            last_seq = seq;
            let Some(text) = text else { continue };
            let mut items = state.0.lock().unwrap();
            if history::push(&mut items, &text, now_ms()) {
                if cfg.remember {
                    persist(&items);
                }
                let _ = app.emit("nala://clipboard", items.clone());
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn remembered_history_survives_restart_and_forget_deletes_it() {
        let d = tempdir().unwrap();
        let items = vec![ClipItem { text: "uno".into(), at: 1 }];
        persist_to(d.path(), &items).unwrap();
        assert_eq!(load_saved(d.path()), items);
        forget_in(d.path());
        assert!(load_saved(d.path()).is_empty());
        assert!(!d.path().join("clipboard.json").exists());
    }
}

#[cfg(all(test, windows))]
mod probe {
    /// Lee la secuencia y la longitud del texto actual, sin imprimir el contenido.
    #[test]
    #[ignore]
    fn probe_clipboard() {
        let seq = super::win::sequence();
        let text = super::win::read_text();
        println!("seq={seq} len={:?}", text.map(|t| t.map(|s| s.chars().count())));
    }
}

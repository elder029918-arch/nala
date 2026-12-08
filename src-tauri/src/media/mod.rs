//! Música: lo que suena en las apps compatibles con los controles multimedia de Windows.

pub mod model;
#[cfg(windows)]
mod win;

use model::{MediaState, changed};
use std::sync::Mutex;
use std::thread;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};

/// Inicializa COM/WinRT (multihilo) en el hilo actual.
pub fn init_com_thread() {
    #[cfg(windows)]
    win::init_thread();
}

/// Último estado leído (para `get_media` al cargar la ventana).
#[derive(Default)]
pub struct MediaHolder(pub Mutex<Option<MediaState>>);

#[tauri::command]
pub fn get_media(state: tauri::State<'_, MediaHolder>) -> Option<MediaState> {
    state.0.lock().unwrap().clone()
}

/// `"playPause" | "next" | "previous"`. Se ejecuta en un hilo aparte (WinRT bloqueante).
#[tauri::command]
pub fn media_control(action: String) {
    #[cfg(windows)]
    thread::spawn(move || {
        win::init_thread();
        if let Err(e) = win::control(&action) {
            eprintln!("[nala] media_control {action}: {e}");
        }
    });
    #[cfg(not(windows))]
    let _ = action;
}

/// Cada segundo lee lo que suena y emite `nala://media` cuando cambia.
pub fn spawn(app: AppHandle) {
    #[cfg(windows)]
    thread::spawn(move || {
        win::init_thread();
        let mut mgr = None;
        loop {
            if mgr.is_none() {
                mgr = win::manager().ok();
            }
            let cur = mgr.as_ref().and_then(|m| {
                let prev = app.state::<MediaHolder>().0.lock().unwrap().clone();
                win::read(m, prev.as_ref())
            });
            let holder = app.state::<MediaHolder>();
            let mut last = holder.0.lock().unwrap();
            let notify = changed(last.as_ref(), cur.as_ref());
            *last = cur.clone();
            drop(last);
            if notify {
                #[cfg(debug_assertions)]
                eprintln!(
                    "[nala] media: {:?}",
                    cur.as_ref().map(|m| (&m.app, &m.title, &m.artist, m.playing, m.duration_ms, m.art.as_ref().map(|a| a.len())))
                );
                let _ = app.emit("nala://media", cur);
            }
            thread::sleep(Duration::from_secs(1));
        }
    });
    #[cfg(not(windows))]
    let _ = app;
}

/// Lectura única (para la sonda manual de `hud`).
#[cfg(all(test, windows))]
pub fn probe_read() -> Option<(String, String, bool, u64, Option<usize>)> {
    let m = win::manager().ok()?;
    win::read(&m, None).map(|s| (s.app, s.title, s.playing, s.duration_ms, s.art.map(|a| a.len())))
}

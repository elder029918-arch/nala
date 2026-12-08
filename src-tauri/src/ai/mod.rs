//! "Pregúntale a Nala": proveedor de IA, clave cifrada y streaming al notch.
pub mod groq;
pub mod key;
pub mod mock;
pub mod provider;
pub mod sse;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

use crate::settings::{data_dir, AiProviderKind, SettingsState};
use provider::{AiError, AiProvider, ChatMsg};

pub const SHORTCUT: &str = "ctrl+alt+space";

/// Petición en curso: id y bandera de cancelación.
#[derive(Default)]
pub struct AiState(Mutex<Option<(u64, Arc<AtomicBool>)>>);

#[derive(Serialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct AiEvent {
    pub id: u64,
    pub delta: Option<String>,
    pub done: bool,
    pub error: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AiStatus {
    provider: AiProviderKind,
    model: String,
    has_key: bool,
    ready: bool,
}

fn provider_for(kind: AiProviderKind) -> Result<Box<dyn AiProvider>, AiError> {
    match kind {
        AiProviderKind::Mock => Ok(Box::new(mock::MockProvider::default())),
        AiProviderKind::Groq => key::load(&data_dir()).map(|k| Box::new(groq::GroqProvider { key: k }) as Box<dyn AiProvider>).ok_or(AiError::NoKey),
    }
}

#[tauri::command]
pub fn ai_status(app: AppHandle) -> AiStatus {
    let s = app.state::<SettingsState>().0.lock().unwrap().ai.clone();
    let has_key = key::path(&data_dir()).exists();
    AiStatus { provider: s.provider, model: s.model, has_key, ready: s.provider == AiProviderKind::Mock || has_key }
}

/// Guarda la clave cifrada y la comprueba. Devuelve el texto para Ajustes.
#[tauri::command]
pub async fn ai_set_key(key: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let dir = data_dir();
        key::save(&dir, &key)?;
        let clean = key::clean(&key).unwrap_or_default();
        match (groq::GroqProvider { key: clean }).validate_key() {
            Ok(()) => Ok("Clave guardada y comprobada".to_string()),
            Err(AiError::NotImplemented) => Ok("Clave guardada. Se comprobará cuando completes groq.rs".to_string()),
            Err(AiError::InvalidKey) => {
                key::clear(&dir);
                Err(AiError::InvalidKey.message().to_string())
            }
            Err(e) => Ok(format!("Clave guardada; no se pudo comprobar: {}", e.message())),
        }
    })
    .await
    .map_err(|_| AiError::Other.message().to_string())?
}

#[tauri::command]
pub fn ai_clear_key() {
    key::clear(&data_dir());
}

fn cancel_current(state: &AiState) {
    if let Some((_, flag)) = state.0.lock().unwrap().take() {
        flag.store(true, Ordering::Relaxed);
    }
}

#[tauri::command]
pub fn ai_cancel(app: AppHandle, id: u64) {
    let state = app.state::<AiState>();
    let mut cur = state.0.lock().unwrap();
    if cur.as_ref().is_some_and(|(c, _)| *c == id) {
        if let Some((_, flag)) = cur.take() {
            flag.store(true, Ordering::Relaxed);
        }
    }
}

/// Lanza una petición; cancela la anterior. Los trozos llegan por `nala://ai` con su id.
#[tauri::command]
pub fn ai_chat(app: AppHandle, id: u64, messages: Vec<ChatMsg>) {
    let state = app.state::<AiState>();
    cancel_current(&state);
    let cancelled = Arc::new(AtomicBool::new(false));
    *state.0.lock().unwrap() = Some((id, cancelled.clone()));
    let cfg = app.state::<SettingsState>().0.lock().unwrap().ai.clone();
    std::thread::spawn(move || {
        let emit = |ev: AiEvent| {
            let _ = app.emit("nala://ai", ev);
        };
        let result = provider_for(cfg.provider).and_then(|p| {
            p.stream(&messages, &cfg.model, &mut |delta| {
                if cancelled.load(Ordering::Relaxed) {
                    return false;
                }
                emit(AiEvent { id, delta: Some(delta.to_string()), ..Default::default() });
                true
            })
        });
        if cancelled.load(Ordering::Relaxed) {
            return;
        }
        match result {
            Ok(()) => emit(AiEvent { id, done: true, ..Default::default() }),
            Err(e) => emit(AiEvent { id, done: true, error: Some(e.message().to_string()), ..Default::default() }),
        }
        let state = app.state::<AiState>();
        let mut cur = state.0.lock().unwrap();
        if cur.as_ref().is_some_and(|(c, _)| *c == id) {
            *cur = None;
        }
    });
}

/// Ctrl+Alt+Space: muestra el notch (aunque estuviera oculto) y abre el chat.
pub fn register_shortcut(app: &AppHandle) {
    use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};
    let _ = app.global_shortcut().on_shortcut(SHORTCUT, |app, _sc, ev| {
        if ev.state == ShortcutState::Pressed {
            if let Some(w) = app.get_webview_window("notch") {
                let _ = w.show();
            }
            let _ = app.emit("nala://chat-open", ());
        }
    });
}

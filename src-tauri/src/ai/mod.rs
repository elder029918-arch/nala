//! "Pregúntale a Nala": proveedor de IA, clave cifrada y streaming al notch.
pub mod groq;
pub mod key;
pub mod mock;
pub mod provider;
pub mod sse;

use std::sync::atomic::{AtomicBool, Ordering};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

use crate::settings::{data_dir, AiProviderKind, SettingsState};
use provider::{AiError, AiProvider, ChatMsg};

pub const SHORTCUT: &str = "ctrl+alt+space";

/// Peticiones en curso por canal ("chat", "translate"): id y bandera de cancelación.
#[derive(Default)]
pub struct AiState(Mutex<HashMap<String, (u64, Arc<AtomicBool>)>>);

/// Registra una petición nueva en su canal y cancela solo la anterior de ese canal.
fn begin(state: &AiState, channel: &str, id: u64) -> Arc<AtomicBool> {
    let flag = Arc::new(AtomicBool::new(false));
    if let Some((_, old)) = state.0.lock().unwrap().insert(channel.to_string(), (id, flag.clone())) {
        old.store(true, Ordering::Relaxed);
    }
    flag
}

/// Cancela la petición con ese id, esté en el canal que esté.
fn cancel_id(state: &AiState, id: u64) {
    state.0.lock().unwrap().retain(|_, (c, flag)| {
        if *c == id {
            flag.store(true, Ordering::Relaxed);
        }
        *c != id
    });
}

/// Libera el canal si sigue ocupado por esta petición.
fn finish(state: &AiState, channel: &str, id: u64) {
    let mut map = state.0.lock().unwrap();
    if map.get(channel).is_some_and(|(c, _)| *c == id) {
        map.remove(channel);
    }
}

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

#[tauri::command]
pub fn ai_cancel(app: AppHandle, id: u64) {
    cancel_id(&app.state::<AiState>(), id);
}

/// Lanza una petición; cancela la anterior del mismo canal. Los trozos llegan por `nala://ai` con su id.
#[tauri::command]
pub fn ai_chat(app: AppHandle, channel: String, id: u64, messages: Vec<ChatMsg>) {
    let cancelled = begin(&app.state::<AiState>(), &channel, id);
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
        finish(&app.state::<AiState>(), &channel, id);
    });
}

/// Ctrl+Alt+Space: muestra el notch (aunque estuviera oculto) y abre el chat.
pub fn register_shortcut(app: &AppHandle) {
    use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};
    let _ = app.global_shortcut().on_shortcut(SHORTCUT, |app, _sc, ev| {
        if ev.state == ShortcutState::Pressed {
            crate::notch::show_requested(app);
            let _ = app.emit("nala://chat-open", ());
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chat_and_translation_do_not_cancel_each_other() {
        let state = AiState::default();
        let chat = begin(&state, "chat", 1);
        let tr = begin(&state, "translate", 2);
        assert!(!chat.load(Ordering::Relaxed) && !tr.load(Ordering::Relaxed));
        let chat2 = begin(&state, "chat", 3);
        assert!(chat.load(Ordering::Relaxed), "la pregunta nueva cancela la anterior del chat");
        assert!(!tr.load(Ordering::Relaxed), "pero no la traducción");
        assert!(!chat2.load(Ordering::Relaxed));
        cancel_id(&state, 2);
        assert!(tr.load(Ordering::Relaxed));
    }
}

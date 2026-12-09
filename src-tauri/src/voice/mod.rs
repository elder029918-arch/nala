//! Voz: Ctrl+Espacio (mantener) u "oye Nala", Groq Whisper con internet y Windows sin él.
//! El audio y lo transcrito solo viven en memoria: nunca se escriben a disco ni a logs.
pub mod audio;
pub mod capture;
pub mod dialect;
pub mod speak;
pub mod offline;
pub mod stt;

use serde::Serialize;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};

/// Grabaciones más cortas se descartan sin enviarlas (pulsación accidental).
pub const MIN_MS: u64 = 300;
/// Tope de una grabación.
pub const MAX_SECS: u64 = 15;

/// ¿Dura lo suficiente una grabación de `samples` muestras a 16 kHz?
pub fn long_enough(samples: usize) -> bool {
    (samples as u64) * 1000 >= MIN_MS * audio::RATE as u64
}

/// Evento `nala://voice` para el notch.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct VoiceEvent {
    pub state: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub level: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
}

impl VoiceEvent {
    pub fn listening(level: f32) -> Self {
        Self { state: "listening", level: Some(level), text: None, result: None }
    }
    pub fn thinking(text: Option<String>) -> Self {
        Self { state: "thinking", level: None, text, result: None }
    }
    pub fn done(text: String, result: String) -> Self {
        Self { state: "done", level: None, text: Some(text), result: Some(result) }
    }
    pub fn error(result: &str) -> Self {
        Self { state: "error", level: None, text: None, result: Some(result.into()) }
    }
    /// Grabación descartada (demasiado corta): el notch vuelve a su estado.
    pub fn idle() -> Self {
        Self { state: "idle", level: None, text: None, result: None }
    }
}

/// ¿Hay una grabación en curso? (también pausa la escucha de "oye Nala").
static BUSY: AtomicBool = AtomicBool::new(false);
/// Señal de parada de la grabación actual.
static STOP: Mutex<Option<Arc<AtomicBool>>> = Mutex::new(None);
/// Atajo registrado ahora mismo (para quitarlo al cambiar el ajuste).
static CURRENT: Mutex<Option<String>> = Mutex::new(None);

pub fn busy() -> bool {
    BUSY.load(Ordering::Relaxed)
}

fn emit(app: &AppHandle, ev: VoiceEvent) {
    let _ = app.emit("nala://voice", ev);
}

/// Empieza a grabar (si no hay otra grabación). `end_on_silence`: para "oye Nala",
/// que no tiene tecla que soltar.
pub fn begin(app: &AppHandle, end_on_silence: bool) {
    speak::hush(); // Si estaba hablando, se calla para escucharte.
    exclusive(app, move |app, stop| session(app, stop, end_on_silence));
}

/// Sesión de voz en curso. Al soltarse (también si el hilo entra en pánico) libera la voz,
/// y tras un pánico avisa al notch para que no se quede en "Escuchando…".
struct Session {
    stop: Arc<AtomicBool>,
    app: Option<AppHandle>,
}

impl Session {
    fn claim(app: Option<AppHandle>) -> Option<Session> {
        if BUSY.swap(true, Ordering::SeqCst) {
            return None;
        }
        let stop = Arc::new(AtomicBool::new(false));
        *STOP.lock().unwrap_or_else(|e| e.into_inner()) = Some(stop.clone());
        Some(Session { stop, app })
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        if std::thread::panicking() {
            if let Some(app) = &self.app {
                emit(app, VoiceEvent::error("Algo salió mal; inténtalo de nuevo"));
            }
        }
        *STOP.lock().unwrap_or_else(|e| e.into_inner()) = None;
        BUSY.store(false, Ordering::SeqCst);
    }
}

/// Corre `f` en su hilo si no hay otra sesión de voz.
fn exclusive(app: &AppHandle, f: impl FnOnce(&AppHandle, &AtomicBool) + Send + 'static) {
    let Some(session) = Session::claim(Some(app.clone())) else { return };
    let app = app.clone();
    std::thread::spawn(move || {
        f(&app, &session.stop);
        drop(session);
    });
}

/// La escucha local oyó llamar a Nala (sola o con una orden de una tirada).
pub fn on_wake(app: &AppHandle, action: offline::WakeAction) {
    if busy() {
        return;
    }
    match action {
        offline::WakeAction::Listen => begin(app, true),
        offline::WakeAction::Run(rest) => exclusive(app, move |app, _| {
            act(app, rest);
        }),
    }
}

/// Momento del último "sin conexión" de Groq: durante 2 min se usa el reconocimiento local.
static OFFLINE_AT: Mutex<Option<std::time::Instant>> = Mutex::new(None);
const OFFLINE_FOR: Duration = Duration::from_secs(120);

fn offline_recently() -> bool {
    OFFLINE_AT.lock().unwrap().is_some_and(|t| t.elapsed() < OFFLINE_FOR)
}

/// Se soltó la tecla: termina la grabación en curso.
pub fn end() {
    if let Some(stop) = STOP.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
        stop.store(true, Ordering::Relaxed);
    }
}

fn session(app: &AppHandle, stop: &AtomicBool, end_on_silence: bool) {
    let key = crate::ai::key::load(&crate::settings::data_dir());
    let Some(key) = key.filter(|_| !offline_recently()) else {
        return offline_session(app, key_missing());
    };
    emit(app, VoiceEvent::listening(0.0));
    let rec = capture::record(stop, end_on_silence, Duration::from_secs(MAX_SECS), |lv| {
        emit(app, VoiceEvent::listening(lv))
    });
    let pcm = match rec {
        Ok(p) => p,
        Err(msg) => return emit(app, VoiceEvent::error(msg)),
    };
    if !long_enough(pcm.len()) {
        return emit(app, VoiceEvent::idle());
    }
    emit(app, VoiceEvent::thinking(None));
    let wav = audio::wav_bytes(&audio::for_whisper(&pcm), audio::RATE);
    drop(pcm);
    let (prompt, fixes) = hints(app);
    match stt::transcribe(crate::ai::groq::BASE, &key, wav, &prompt) {
        Ok(text) if text.trim().is_empty() => emit(app, VoiceEvent::error("No te entendí")),
        Ok(text) => {
            act(app, dialect::apply_fixes(&text, &fixes));
        }
        Err(crate::ai::provider::AiError::Offline) => {
            *OFFLINE_AT.lock().unwrap() = Some(std::time::Instant::now());
            emit(app, VoiceEvent::error("Sin conexión: dilo otra vez y lo entiendo sin internet"))
        }
        Err(e) => emit(app, VoiceEvent::error(e.message())),
    }
}

/// Pistas para Whisper (acento, «Mis palabras», correcciones y apps) y las correcciones guardadas.
fn hints(app: &AppHandle) -> (String, Vec<crate::settings::VoiceFix>) {
    let v = app.state::<crate::settings::SettingsState>().0.lock().unwrap().voice.clone();
    let names: Vec<String> = crate::assistant::actions::apps_index(false).into_iter().map(|a| a.name).collect();
    let apps = crate::remote::favorite_apps(&names, 30);
    (dialect::whisper_prompt(&v.words, &v.fixes, &apps), v.fixes)
}

/// Entrenar a Nala (Ajustes → Voz): graba una frase hasta el silencio y devuelve lo que
/// Whisper oyó, sin correcciones y sin ejecutar nada. El audio no se guarda.
#[tauri::command]
pub async fn voice_train_listen(app: AppHandle) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || train_listen(&app))
        .await
        .unwrap_or_else(|_| Err("Algo salió mal; inténtalo de nuevo".into()))
}

fn train_listen(app: &AppHandle) -> Result<String, String> {
    let key = crate::ai::key::load(&crate::settings::data_dir())
        .ok_or("Para entrenar necesito tu clave de Groq e internet (pégala en «Pregúntale a Nala»)")?;
    let session = Session::claim(None).ok_or("Ya estoy escuchando; espera un momento")?;
    let pcm = capture::record(&session.stop, true, Duration::from_secs(TRAIN_SECS), |_| {})?;
    drop(session);
    if !long_enough(pcm.len()) {
        return Err("No te oí; acércate al micrófono".into());
    }
    let wav = audio::wav_bytes(&audio::for_whisper(&pcm), audio::RATE);
    drop(pcm);
    let (prompt, _) = hints(app);
    let text = stt::transcribe(crate::ai::groq::BASE, &key, wav, &prompt).map_err(|e| e.message().to_string())?;
    if text.trim().is_empty() {
        return Err("No te entendí; repítelo".into());
    }
    Ok(text)
}

/// Tope de una frase de entrenamiento.
const TRAIN_SECS: u64 = 8;

fn key_missing() -> bool {
    crate::ai::key::load(&crate::settings::data_dir()).is_none()
}

/// Sin clave o sin internet: reconocimiento de Windows con la lista cerrada de órdenes.
fn offline_session(app: &AppHandle, no_key: bool) {
    if offline::spanish().is_none() {
        let msg = if no_key {
            "Pega tu clave de Groq o instala el paquete de voz en español (Ajustes → Voz)"
        } else {
            "Sin internet necesito el paquete de voz en español (Ajustes → Voz)"
        };
        return emit(app, VoiceEvent::error(msg));
    }
    emit(app, VoiceEvent::listening(0.0));
    match offline::recognize_once() {
        Some(text) => {
            act(app, text);
        }
        None => emit(app, VoiceEvent::error("No te entendí")),
    }
}

/// Ejecuta lo entendido y lo cuenta en el notch.
pub fn act(app: &AppHandle, text: String) -> crate::assistant::actions::Outcome {
    emit(app, VoiceEvent::thinking(Some(text.clone())));
    let chat = matches!(crate::assistant::intent::parse_intent(&text), crate::assistant::intent::Intent::Chat(_));
    let out = crate::assistant::actions::run_text(app, &text);
    // Las preguntas se leen cuando la IA termina de contestar (desde el chat).
    if !chat && speak_on(app) {
        speak::say(&out.text);
    }
    let ev = if out.ok {
        VoiceEvent::done(text, out.text.clone())
    } else {
        VoiceEvent { state: "error", level: None, text: Some(text), result: Some(out.text.clone()) }
    };
    emit(app, ev);
    out
}

/// Estado para Ajustes → Voz: reconocimiento local y si hay clave de Groq.
#[derive(Serialize, Debug)]
pub struct VoiceStatus {
    pub speech: offline::SpeechStatus,
    pub groq: bool,
    pub wake: offline::WakeInfo,
}

#[tauri::command]
pub fn voice_status() -> VoiceStatus {
    VoiceStatus { speech: offline::speech_status(), groq: !key_missing(), wake: offline::wake_info() }
}

fn speak_on(app: &AppHandle) -> bool {
    let s = app.state::<crate::settings::SettingsState>().0.lock().unwrap().voice.clone();
    s.enabled && s.speak
}

/// El chat lee en voz alta la respuesta a una pregunta hecha por voz.
#[tauri::command]
pub fn voice_speak(app: AppHandle, text: String) {
    if speak_on(&app) {
        speak::say(&text);
    }
}

/// Abre Configuración → Voz de Windows (para instalar el paquete de voz en español).
/// Solo esta dirección fija: el frontend no elige qué se abre.
#[tauri::command]
pub fn voice_open_speech_settings() {
    crate::assistant::actions::shell_open(std::ffi::OsStr::new("ms-settings:speech"));
}

/// Registra (o cambia, o quita) el atajo de mantener para hablar según los ajustes.
pub fn apply(app: &AppHandle) {
    use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};
    let v = app.state::<crate::settings::SettingsState>().0.lock().unwrap().voice.clone();
    let wanted = v.enabled.then(|| v.shortcut.clone());
    let mut current = CURRENT.lock().unwrap();
    if *current == wanted {
        return;
    }
    if let Some(old) = current.take() {
        let _ = app.global_shortcut().unregister(old.as_str());
    }
    if let Some(sc) = wanted {
        let ok = app.global_shortcut().on_shortcut(sc.as_str(), |app, _sc, ev| match ev.state {
            ShortcutState::Pressed => begin(app, false),
            ShortcutState::Released => end(),
        });
        if ok.is_ok() {
            *current = Some(sc);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn voice_status_json_shape() {
        let wake = offline::WakeInfo { state: "listening", lang: Some("es-ES".into()), heard: Some("oye nala".into()), accepted: true };
        let v = serde_json::to_value(VoiceStatus { speech: offline::SpeechStatus::NoSpanish, groq: true, wake }).unwrap();
        assert_eq!(
            v,
            serde_json::json!({ "speech": "noSpanish", "groq": true,
                "wake": { "state": "listening", "lang": "es-ES", "heard": "oye nala", "accepted": true } })
        );
    }

    #[test]
    fn a_panicking_session_frees_the_voice() {
        let guard = Session::claim(None).expect("libre");
        assert!(busy());
        assert!(Session::claim(None).is_none(), "solo una sesión a la vez");
        let r = std::thread::spawn(move || {
            let _g = guard;
            panic!("fallo dentro de la sesión");
        })
        .join();
        assert!(r.is_err());
        assert!(!busy(), "tras un pánico se puede volver a hablar");
    }

    #[test]
    fn under_300_ms_is_discarded() {
        assert!(!long_enough(4_799));
        assert!(long_enough(4_800));
    }

    #[test]
    fn listening_event_carries_only_state_and_level() {
        let v = serde_json::to_value(VoiceEvent::listening(0.5)).unwrap();
        assert_eq!(v, serde_json::json!({ "state": "listening", "level": 0.5 }));
    }

    #[test]
    fn done_event_has_text_and_result() {
        let v = serde_json::to_value(VoiceEvent::done("abre spotify".into(), "Abriendo Spotify".into())).unwrap();
        assert_eq!(v["state"], "done");
        assert_eq!(v["text"], "abre spotify");
        assert_eq!(v["result"], "Abriendo Spotify");
        assert!(v.get("level").is_none());
    }
}

//! Sin conexión: reconocimiento de Windows local con una lista cerrada de órdenes,
//! y la escucha de "oye Nala". Nada sale del equipo.

/// Órdenes que entiende el reconocimiento sin conexión (más "abre <app>").
pub fn offline_phrases(apps: &[String]) -> Vec<String> {
    // "apaga el pc" no está a propósito: sin internet, una falsa detección no debe apagar el equipo.
    const FIXED: [&str; 24] = [
        "pausa",
        "para la música",
        "reanuda",
        "play",
        "siguiente",
        "anterior",
        "sube el volumen",
        "baja el volumen",
        "silencio",
        "volumen al 20",
        "volumen al 50",
        "volumen al 80",
        "bloquea el pc",
        "muestra el escritorio",
        "haz una captura de pantalla",
        "cierra la ventana",
        "cancela el apagado",
        "abre descargas",
        "abre documentos",
        "abre configuración",
        "abre el explorador",
        "abre el administrador de tareas",
        "abre youtube",
        "abre google",
    ];
    let mut out: Vec<String> = FIXED.iter().map(|s| s.to_string()).collect();
    let mut opened = 0;
    // Las apps conocidas primero: con muchas apps, el tope no debe dejar fuera a Spotify o WhatsApp.
    for app in &crate::remote::favorite_apps(apps, apps.len()) {
        if opened == MAX_APPS {
            break;
        }
        let phrase = format!("abre {}", app.trim().to_lowercase());
        if !out.contains(&phrase) {
            out.push(phrase);
            opened += 1;
        }
    }
    out
}

/// Tope de apps en la lista (más nombres empeoran la precisión del reconocedor).
pub const MAX_APPS: usize = 60;

/// Frases de la escucha continua: "oye nala" sola o seguida de una orden de una tirada.
pub fn wake_phrases(phrases: &[String]) -> Vec<String> {
    let mut out = vec![WAKE.to_string()];
    out.extend(phrases.iter().map(|p| format!("{WAKE} {p}")));
    out
}

pub const WAKE: &str = "oye nala";

/// Español instalado para el reconocimiento (etiquetas BCP-47): el de Colombia o el latino
/// antes que el de España, que entiende peor el acento costeño.
pub fn pick_spanish(tags: &[String]) -> Option<String> {
    const ORDER: [&str; 4] = ["es-co", "es-419", "es-us", "es-mx"];
    let lower = |t: &String| t.to_lowercase();
    ORDER
        .iter()
        .find_map(|want| tags.iter().find(|t| lower(t) == *want))
        .or_else(|| tags.iter().find(|t| lower(t).starts_with("es") && lower(t) != "es-es"))
        .or_else(|| tags.iter().find(|t| lower(t).starts_with("es")))
        .cloned()
}

/// Confianza del reconocedor de Windows (sin depender de WinRT en los tests).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Confidence {
    Rejected,
    Low,
    Medium,
    High,
}

/// ¿Se acepta un resultado? La escucha continua ("oye Nala") exige confianza alta:
/// un falso positivo grabaría la sala. Con la tecla pulsada basta confianza media.
pub fn confident_enough(wake: bool, c: Confidence) -> bool {
    match c {
        Confidence::High => true,
        Confidence::Medium => !wake,
        _ => false,
    }
}

/// Estado del reconocimiento de Windows para Ajustes → Voz.
#[derive(serde::Serialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum SpeechStatus {
    Ok,
    NoSpanish,
    NoMic,
}

pub fn speech_status() -> SpeechStatus {
    use cpal::traits::HostTrait;
    if cpal::default_host().default_input_device().is_none() {
        return SpeechStatus::NoMic;
    }
    if spanish().is_none() {
        return SpeechStatus::NoSpanish;
    }
    SpeechStatus::Ok
}

/// Nombres de las apps del menú Inicio (para "abre <app>").
fn app_names() -> Vec<String> {
    crate::assistant::actions::apps_index(false).into_iter().map(|a| a.name).collect()
}

/// Idioma español instalado para el reconocimiento local, si lo hay.
pub fn spanish() -> Option<String> {
    #[cfg(windows)]
    {
        win::spanish()
    }
    #[cfg(not(windows))]
    {
        None
    }
}

/// Escucha una orden de la lista cerrada (sin internet). Termina sola con el silencio.
pub fn recognize_once() -> Option<String> {
    #[cfg(windows)]
    {
        let tag = spanish()?;
        win::recognize_once(&tag, offline_phrases(&app_names()))
    }
    #[cfg(not(windows))]
    {
        None
    }
}

/// Hilo de la escucha continua de "oye Nala". Solo corre con `voice.enabled` y
/// `voice.wakeWord`, y se pausa mientras hay una grabación.
pub fn spawn_wake(app: tauri::AppHandle) {
    #[cfg(windows)]
    std::thread::spawn(move || win::wake_loop(app));
    #[cfg(not(windows))]
    let _ = app;
}

#[cfg(windows)]
mod win {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;
    use std::time::Duration;
    use tauri::Manager;
    use windows::core::{Interface, HSTRING};
    use windows::Foundation::{TimeSpan, TypedEventHandler};
    use windows::Globalization::Language;
    use windows::Media::SpeechRecognition::*;
    use windows_collections::IIterable;

    const SECOND: i64 = 10_000_000; // TimeSpan va en unidades de 100 ns.

    pub fn spanish() -> Option<String> {
        let langs = SpeechRecognizer::SupportedGrammarLanguages().ok()?;
        let mut tags = Vec::new();
        for i in 0..langs.Size().ok()? {
            if let Ok(tag) = langs.GetAt(i).and_then(|l| l.LanguageTag()) {
                tags.push(tag.to_string());
            }
        }
        pick_spanish(&tags)
    }

    fn recognizer(tag: &str, phrases: Vec<String>) -> windows::core::Result<SpeechRecognizer> {
        let lang = Language::CreateLanguage(&HSTRING::from(tag))?;
        let r = SpeechRecognizer::Create(&lang)?;
        let list: Vec<HSTRING> = phrases.iter().map(HSTRING::from).collect();
        let list: IIterable<HSTRING> = list.into();
        let c = SpeechRecognitionListConstraint::Create(&list)?;
        r.Constraints()?.Append(&c.cast::<ISpeechRecognitionConstraint>()?)?;
        let compiled = r.CompileConstraintsAsync()?.join()?;
        if compiled.Status()? != SpeechRecognitionResultStatus::Success {
            return Err(windows::core::Error::from_hresult(windows::Win32::Foundation::E_FAIL));
        }
        Ok(r)
    }

    /// Texto reconocido con confianza suficiente.
    fn accepted(res: &SpeechRecognitionResult, wake: bool) -> Option<String> {
        if res.Status().ok()? != SpeechRecognitionResultStatus::Success {
            return None;
        }
        let conf = match res.Confidence().ok()? {
            SpeechRecognitionConfidence::High => Confidence::High,
            SpeechRecognitionConfidence::Medium => Confidence::Medium,
            SpeechRecognitionConfidence::Low => Confidence::Low,
            _ => Confidence::Rejected,
        };
        if !confident_enough(wake, conf) {
            return None;
        }
        let text = res.Text().ok()?.to_string();
        (!text.trim().is_empty()).then_some(text)
    }

    pub fn recognize_once(tag: &str, phrases: Vec<String>) -> Option<String> {
        let r = recognizer(tag, phrases).ok()?;
        if let Ok(t) = r.Timeouts() {
            let _ = t.SetInitialSilenceTimeout(TimeSpan { Duration: 5 * SECOND });
            let _ = t.SetEndSilenceTimeout(TimeSpan { Duration: 12 * SECOND / 10 });
        }
        let res = r.RecognizeAsync().ok()?.join().ok()?;
        accepted(&res, false)
    }

    struct Listening {
        rec: SpeechRecognizer,
        ended: Arc<AtomicBool>,
    }

    fn start(app: &tauri::AppHandle, tag: &str) -> windows::core::Result<Listening> {
        let rec = recognizer(tag, wake_phrases(&offline_phrases(&app_names())))?;
        let session = rec.ContinuousRecognitionSession()?;
        // Por defecto se para tras 20 s de silencio: aquí debe escuchar sin fin.
        session.SetAutoStopSilenceTimeout(TimeSpan { Duration: 24 * 3600 * SECOND })?;
        let ended = Arc::new(AtomicBool::new(false));
        let flag = ended.clone();
        session.Completed(&TypedEventHandler::new(move |_, _| {
            flag.store(true, Ordering::Relaxed);
            Ok(())
        }))?;
        let handle = app.clone();
        session.ResultGenerated(&TypedEventHandler::<
            SpeechContinuousRecognitionSession,
            SpeechContinuousRecognitionResultGeneratedEventArgs,
        >::new(move |_, args| {
            if let Some(text) = args.as_ref().and_then(|a| a.Result().ok()).and_then(|r| accepted(&r, true)) {
                crate::voice::on_wake(&handle, &text);
            }
            Ok(())
        }))?;
        session.StartAsync()?.join()?;
        Ok(Listening { rec, ended })
    }

    fn stop(l: Listening) {
        if let Ok(s) = l.rec.ContinuousRecognitionSession() {
            let _ = s.StopAsync().and_then(|op| op.join());
        }
    }

    pub fn wake_loop(app: tauri::AppHandle) {
        unsafe {
            let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_MULTITHREADED);
        }
        let mut current: Option<Listening> = None;
        loop {
            std::thread::sleep(Duration::from_secs(1));
            let v = app.state::<crate::settings::SettingsState>().0.lock().unwrap().voice.clone();
            let want = v.enabled && v.wake_word && !crate::voice::busy();
            if current.as_ref().is_some_and(|l| l.ended.load(Ordering::Relaxed)) {
                current = None; // Windows la cerró (micrófono quitado, etc.): se reintenta.
            }
            match (want, current.is_some()) {
                (true, false) => match spanish() {
                    Some(tag) => match start(&app, &tag) {
                        Ok(l) => current = Some(l),
                        // Sin permiso de micrófono o sin micrófono: sin errores en bucle.
                        Err(_) => std::thread::sleep(Duration::from_secs(30)),
                    },
                    None => std::thread::sleep(Duration::from_secs(30)),
                },
                (false, true) => {
                    if let Some(l) = current.take() {
                        stop(l);
                    }
                }
                _ => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wake_phrases_include_bare_wake_and_one_breath_orders() {
        let w = wake_phrases(&["pausa".into(), "abre spotify".into()]);
        assert!(w.contains(&"oye nala".to_string()));
        assert!(w.contains(&"oye nala abre spotify".to_string()));
        assert!(w.contains(&"oye nala pausa".to_string()));
        assert!(!w.contains(&"pausa".to_string()), "una orden sin la frase no despierta a Nala");
    }

    #[test]
    #[ignore = "consulta los idiomas de voz reales de Windows"]
    fn real_speech_status_does_not_panic() {
        println!("status = {:?}, es = {:?}", speech_status(), spanish());
    }

    #[test]
    fn picks_first_spanish_language() {
        let tags = vec!["en-US".to_string(), "es-MX".to_string(), "es-ES".to_string()];
        assert_eq!(pick_spanish(&tags).as_deref(), Some("es-MX"));
        assert_eq!(pick_spanish(&["en-US".to_string()]), None);
    }

    #[test]
    fn prefers_latin_american_spanish() {
        let t = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(pick_spanish(&t(&["es-ES", "es-MX"])).as_deref(), Some("es-MX"));
        assert_eq!(pick_spanish(&t(&["es-ES", "es-MX", "es-CO"])).as_deref(), Some("es-CO"));
        assert_eq!(pick_spanish(&t(&["es-ES", "es-US"])).as_deref(), Some("es-US"));
        assert_eq!(pick_spanish(&t(&["es-ES"])).as_deref(), Some("es-ES"));
    }

    #[test]
    fn has_fixed_commands_and_open_app() {
        let p = offline_phrases(&["Spotify".to_string()]);
        for want in ["abre spotify", "pausa", "siguiente", "sube el volumen", "bloquea el pc", "abre descargas"] {
            assert!(p.iter().any(|x| x == want), "falta {want}");
        }
        assert!(!p.iter().any(|x| x.starts_with("apaga")), "sin internet no se apaga el equipo por voz");
    }

    #[test]
    fn no_duplicates() {
        let p = offline_phrases(&["Spotify".into(), "spotify".into(), "Spotify ".into()]);
        let mut sorted = p.clone();
        sorted.sort();
        sorted.dedup();
        assert_eq!(sorted.len(), p.len());
    }

    #[test]
    fn wake_needs_high_confidence_but_shortcut_accepts_medium() {
        assert!(!confident_enough(true, Confidence::Medium));
        assert!(confident_enough(true, Confidence::High));
        assert!(confident_enough(false, Confidence::Medium));
        assert!(!confident_enough(false, Confidence::Low));
        assert!(!confident_enough(false, Confidence::Rejected));
    }

    #[test]
    fn popular_apps_make_the_cut_even_late_in_the_alphabet() {
        let mut apps: Vec<String> = (0..100).map(|i| format!("App {i:03}")).collect();
        apps.push("WhatsApp".into());
        apps.push("Spotify".into());
        let p = offline_phrases(&apps);
        assert!(p.contains(&"abre spotify".to_string()));
        assert!(p.contains(&"abre whatsapp".to_string()));
    }

    #[test]
    fn at_most_60_apps() {
        let apps: Vec<String> = (0..100).map(|i| format!("App {i}")).collect();
        let p = offline_phrases(&apps);
        assert_eq!(p.iter().filter(|x| x.starts_with("abre app ")).count(), 60);
    }
}

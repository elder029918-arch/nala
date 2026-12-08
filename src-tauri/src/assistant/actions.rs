//! Ejecuta lo que pide el intérprete. `plan` decide (puro, probado); `run` lo hace.
use std::path::PathBuf;

use serde::Serialize;

use super::apps::{find_app, AppEntry};
use super::intent::{Intent, MediaAction, VolumeAction};

/// Lo que se va a hacer, ya resuelto.
#[derive(Debug, Clone, PartialEq)]
pub enum Step {
    Open { name: String, path: PathBuf },
    Media(&'static str),
    Volume(VolumeAction),
    OpenUri { uri: String, label: String },
    Chat(String),
    Fail(String),
}

/// Respuesta para el notch o el móvil.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Outcome {
    pub ok: bool,
    pub text: String,
}

/// Dónde buscar música: Spotify si está instalado; si no, YouTube Music en el navegador.
pub fn music_target(query: &str, spotify_installed: bool) -> String {
    let q = encode(query.trim());
    if spotify_installed {
        format!("spotify:search:{q}")
    } else {
        format!("https://music.youtube.com/search?q={q}")
    }
}

/// Codificación de URL (todo menos letras, cifras y `-_.~`).
fn encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

pub fn plan(intent: Intent, apps: &[AppEntry]) -> Step {
    match intent {
        Intent::OpenApp(q) => match find_app(apps, &q) {
            Some(a) => Step::Open { name: a.name.clone(), path: a.path.clone() },
            None => Step::Fail(format!("No encontré «{q}» en el menú Inicio")),
        },
        Intent::Media(m) => Step::Media(match m {
            MediaAction::Toggle => "playPause",
            MediaAction::Play => "play",
            MediaAction::Pause => "pause",
            MediaAction::Next => "next",
            MediaAction::Prev => "previous",
        }),
        Intent::Volume(v) => Step::Volume(v),
        Intent::PlayMusic(q) => {
            let spotify = find_app(apps, "spotify").is_some();
            Step::OpenUri { uri: music_target(&q, spotify), label: q }
        }
        Intent::Chat(t) => Step::Chat(t),
    }
}

/// Índice del menú Inicio, cargado la primera vez que se necesita.
pub fn apps_index(refresh: bool) -> Vec<AppEntry> {
    use std::sync::{Mutex, OnceLock};
    static INDEX: OnceLock<Mutex<Vec<AppEntry>>> = OnceLock::new();
    let m = INDEX.get_or_init(|| Mutex::new(Vec::new()));
    let mut g = m.lock().unwrap();
    if refresh || g.is_empty() {
        *g = super::apps::merge_apps(super::apps::scan_start_menu(), super::apps::scan_packaged());
    }
    g.clone()
}

/// Entiende y ejecuta una orden (voz, chat o móvil).
pub fn run_text(app: &tauri::AppHandle, text: &str) -> Outcome {
    let intent = super::intent::parse_intent(text);
    let mut step = plan(intent.clone(), &apps_index(false));
    if matches!(step, Step::Fail(_)) {
        // Puede que se haya instalado algo nuevo: se vuelve a leer el menú Inicio una vez.
        step = plan(intent, &apps_index(true));
    }
    run(app, step)
}

pub fn run(app: &tauri::AppHandle, step: Step) -> Outcome {
    use tauri::Emitter;
    let ok = |t: String| Outcome { ok: true, text: t };
    match step {
        Step::Open { name, path } => match shell_open(path.as_os_str()) {
            true => ok(format!("Abriendo {name}")),
            false => Outcome { ok: false, text: format!("No pude abrir {name}") },
        },
        Step::Media(action) => {
            crate::media::media_control(action.to_string());
            ok(match action {
                "pause" => "Pausado".into(),
                "play" => "Reanudando".into(),
                "next" => "Siguiente".into(),
                "previous" => "Anterior".into(),
                _ => "Hecho".into(),
            })
        }
        Step::Volume(v) => {
            crate::hud::set_volume(&v);
            ok(match v {
                VolumeAction::Up => "Subiendo el volumen".into(),
                VolumeAction::Down => "Bajando el volumen".into(),
                VolumeAction::Set(n) => format!("Volumen al {n} %"),
                VolumeAction::Mute => "Silencio".into(),
            })
        }
        Step::OpenUri { uri, label } => match shell_open(std::ffi::OsStr::new(&uri)) {
            true => ok(format!("Buscando «{label}»")),
            false => Outcome { ok: false, text: "No pude abrir la música".into() },
        },
        Step::Chat(t) => {
            crate::notch::show_requested(app);
            let _ = app.emit("nala://chat-ask", t);
            ok("Preguntando a Nala…".into())
        }
        Step::Fail(t) => Outcome { ok: false, text: t },
    }
}

/// Abre un acceso directo o una URI con el programa que Windows tenga asociado.
#[cfg(windows)]
pub(crate) fn shell_open(target: &std::ffi::OsStr) -> bool {
    use std::os::windows::ffi::OsStrExt;
    use windows::core::PCWSTR;
    use windows::Win32::UI::Shell::ShellExecuteW;
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
    let wide: Vec<u16> = target.encode_wide().chain(Some(0)).collect();
    let verb: Vec<u16> = "open\0".encode_utf16().collect();
    let r = unsafe { ShellExecuteW(None, PCWSTR(verb.as_ptr()), PCWSTR(wide.as_ptr()), PCWSTR::null(), PCWSTR::null(), SW_SHOWNORMAL) };
    r.0 as isize > 32
}

#[cfg(not(windows))]
pub(crate) fn shell_open(_target: &std::ffi::OsStr) -> bool {
    false
}

#[tauri::command]
pub async fn assistant_run(app: tauri::AppHandle, text: String) -> Outcome {
    tauri::async_runtime::spawn_blocking(move || run_text(&app, &text)).await.unwrap_or(Outcome { ok: false, text: "Algo salió mal".into() })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn apps(names: &[&str]) -> Vec<AppEntry> {
        names.iter().map(|n| AppEntry { name: n.to_string(), path: PathBuf::from(format!("{n}.lnk")) }).collect()
    }

    #[test]
    fn music_targets() {
        assert_eq!(music_target("bad bunny", true), "spotify:search:bad%20bunny");
        assert_eq!(music_target("café", false), "https://music.youtube.com/search?q=caf%C3%A9");
    }

    #[test]
    fn plans() {
        let a = apps(&["Spotify", "Discord"]);
        assert_eq!(plan(Intent::OpenApp("discord".into()), &a), Step::Open { name: "Discord".into(), path: "Discord.lnk".into() });
        assert!(matches!(plan(Intent::OpenApp("xyz".into()), &a), Step::Fail(t) if t.starts_with("No encontré")));
        assert_eq!(plan(Intent::Media(MediaAction::Next), &a), Step::Media("next"));
        assert_eq!(plan(Intent::Media(MediaAction::Pause), &a), Step::Media("pause"));
        assert!(matches!(plan(Intent::PlayMusic("jazz".into()), &a), Step::OpenUri { uri, .. } if uri == "spotify:search:jazz"));
        assert!(matches!(plan(Intent::PlayMusic("jazz".into()), &apps(&[])), Step::OpenUri { uri, .. } if uri.starts_with("https://music.youtube.com")));
        assert_eq!(plan(Intent::Chat("hola".into()), &a), Step::Chat("hola".into()));
    }
}

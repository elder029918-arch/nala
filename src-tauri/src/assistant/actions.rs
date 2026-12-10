//! Ejecuta lo que pide el intérprete. `plan` decide (puro, probado); `run` lo hace.
use std::path::PathBuf;

use serde::Serialize;

use super::apps::{find_app, AppEntry};
use super::intent::{normalize, Intent, MediaAction, Site, SystemAction, VolumeAction};
use super::targets;

/// Lo que se va a hacer, ya resuelto.
#[derive(Debug, Clone, PartialEq)]
pub enum Step {
    Open { name: String, path: PathBuf },
    /// Cerrar las ventanas de la app que se llame así.
    Close(String),
    Media(&'static str),
    Volume(VolumeAction),
    OpenUri { uri: String, label: String },
    /// Música en YouTube Music: en su app (acceso directo del navegador) si está instalada; si no, la web.
    Music { url: String, app: Option<PathBuf>, label: String },
    /// Carpeta, Configuración, herramienta de Windows o web.
    OpenTarget { target: String, label: String },
    System(SystemAction),
    Type(String),
    Chat(String),
    Fail(String),
}

/// Respuesta para el notch o el móvil.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Outcome {
    pub ok: bool,
    pub text: String,
}

/// Búsqueda de música: siempre YouTube Music.
pub fn music_target(query: &str) -> String {
    format!("https://music.youtube.com/search?q={}", encode(query.trim()))
}

/// Argumentos para abrir una app web instalada (Brave, Chrome, Edge) directamente en `url`,
/// a partir de los argumentos de su acceso directo (`--profile-directory=… --app-id=…`).
pub fn web_app_args(shortcut_args: &str, url: &str) -> Option<Vec<String>> {
    let parts: Vec<&str> = shortcut_args.split_whitespace().collect();
    if !parts.iter().any(|p| p.starts_with("--app-id=")) {
        return None;
    }
    let mut out: Vec<String> =
        parts.iter().filter(|p| p.starts_with("--profile-directory=") || p.starts_with("--app-id=")).map(|p| p.to_string()).collect();
    out.push(format!("--app-launch-url-for-shortcuts-menu-item={url}"));
    Some(out)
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

/// Qué abrir para "abre X": app con ese nombre exacto, carpeta/Configuración/herramienta,
/// web conocida, app que lo contenga, dominio y, por último, archivos del usuario.
fn resolve_open(q: &str, apps: &[AppEntry], files: &[AppEntry]) -> Step {
    let open = |a: &AppEntry| Step::Open { name: a.name.clone(), path: a.path.clone() };
    let target = |t: targets::Target| Step::OpenTarget { target: t.target, label: t.label };
    let nq = normalize(q);
    if let Some(a) = apps.iter().find(|a| normalize(&a.name) == nq) {
        return open(a);
    }
    if let Some(t) = targets::builtin(q) {
        return target(t);
    }
    // Una web conocida gana a una app que solo contiene el nombre ("youtube" ≠ "YouTube Music").
    if let Some(t) = targets::site(q) {
        return target(t);
    }
    if let Some(a) = find_app(apps, q) {
        return open(a);
    }
    if let Some(t) = targets::domain(q) {
        return target(t);
    }
    if let Some(f) = targets::find_file(files, q) {
        return open(f);
    }
    Step::Fail(format!("No encontré «{q}» (ni app, ni carpeta, ni web, ni archivo reciente)"))
}

pub fn search_url(query: &str, site: Site) -> String {
    let q = encode(query.trim());
    match site {
        Site::Google => format!("https://www.google.com/search?q={q}"),
        Site::YouTube => format!("https://www.youtube.com/results?search_query={q}"),
        Site::YouTubeMusic => format!("https://music.youtube.com/search?q={q}"),
    }
}

pub fn plan(intent: Intent, apps: &[AppEntry], files: &[AppEntry]) -> Step {
    match intent {
        Intent::OpenApp(q) => resolve_open(&q, apps, files),
        Intent::CloseApp(q) => Step::Close(q),
        Intent::Search { query, site } => Step::OpenUri { uri: search_url(&query, site), label: query },
        Intent::System(a) => Step::System(a),
        Intent::Type(t) => Step::Type(t),
        Intent::Media(m) => Step::Media(match m {
            MediaAction::Toggle => "playPause",
            MediaAction::Play => "play",
            MediaAction::Pause => "pause",
            MediaAction::Next => "next",
            MediaAction::Prev => "previous",
        }),
        Intent::Volume(v) => Step::Volume(v),
        Intent::PlayMusic(q) => {
            let app = apps.iter().find(|a| normalize(&a.name) == "youtube music").map(|a| a.path.clone());
            Step::Music { url: music_target(&q), app, label: q }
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
    let mut step = plan(intent.clone(), &apps_index(false), &[]);
    if matches!(step, Step::Fail(_)) {
        // Puede que se haya instalado algo nuevo: se vuelve a leer el menú Inicio, y se buscan archivos.
        step = plan(intent, &apps_index(true), &targets::scan_files());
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
        Step::Close(q) => {
            let c = super::close::close(&q);
            match (c.asked, c.refused) {
                (0, _) => Outcome { ok: false, text: format!("No encontré «{}» abierto", c.label) },
                (n, r) if r == n => Outcome { ok: false, text: format!("Windows no me dejó cerrar {}", c.label) },
                _ if c.asking => ok(format!("{} te está preguntando algo antes de cerrarse", c.label)),
                _ => ok(format!("Cerré {}", c.label)),
            }
        }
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
        Step::Music { url, app, label } => {
            let in_app = app.as_deref().and_then(super::apps::read_shortcut).and_then(|(exe, args)| {
                let args = web_app_args(&args, &url)?;
                std::process::Command::new(exe).args(args).spawn().ok()
            });
            if in_app.is_some() || shell_open(std::ffi::OsStr::new(&url)) {
                ok(format!("Buscando «{label}» en YouTube Music"))
            } else {
                Outcome { ok: false, text: "No pude abrir YouTube Music".into() }
            }
        }
        Step::OpenTarget { target, label } => match shell_open(std::ffi::OsStr::new(&target)) {
            true => ok(format!("Abriendo {label}")),
            false => Outcome { ok: false, text: format!("No pude abrir {label}") },
        },
        Step::System(a) => match system(a) {
            true => ok(match a {
                SystemAction::Lock => "Bloqueando el equipo".into(),
                SystemAction::Shutdown => "El equipo se apagará en 60 s. Di «cancela el apagado» para evitarlo".into(),
                SystemAction::Restart => "El equipo se reiniciará en 60 s. Di «cancela el apagado» para evitarlo".into(),
                SystemAction::CancelShutdown => "Apagado cancelado".into(),
                SystemAction::Screenshot => "Captura guardada en Imágenes › Capturas de pantalla".into(),
                SystemAction::ShowDesktop => "Escritorio".into(),
                SystemAction::CloseWindow => "Ventana cerrada".into(),
            }),
            false => Outcome { ok: false, text: "Windows no me dejó hacerlo".into() },
        },
        Step::Type(t) => match crate::input::send(&crate::input::InputEvent::Text(t)) {
            true => ok("Escrito".into()),
            false => Outcome { ok: false, text: "No pude escribir en esa ventana".into() },
        },
        Step::Chat(t) => {
            crate::notch::show_requested(app);
            let _ = app.emit("nala://chat-ask", t);
            ok("Preguntando a Nala…".into())
        }
        Step::Fail(t) => Outcome { ok: false, text: t },
    }
}

/// Bloquear, apagar/reiniciar (con 60 s de margen), captura, escritorio y cerrar ventana.
fn system(a: SystemAction) -> bool {
    use crate::input::{key_combo, send, InputEvent};
    let keys = |name: &str| key_combo(name).is_some_and(|k| send(&InputEvent::Key(k)));
    match a {
        SystemAction::Lock => lock(),
        SystemAction::Shutdown => shutdown(&["/s", "/t", "60"]),
        SystemAction::Restart => shutdown(&["/r", "/t", "60"]),
        SystemAction::CancelShutdown => shutdown(&["/a"]),
        SystemAction::Screenshot => keys("screenshot"),
        SystemAction::ShowDesktop => keys("desktop"),
        SystemAction::CloseWindow => keys("altf4"),
    }
}

#[cfg(windows)]
fn lock() -> bool {
    unsafe { windows::Win32::System::Shutdown::LockWorkStation() }.is_ok()
}

#[cfg(windows)]
fn shutdown(args: &[&str]) -> bool {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    std::process::Command::new("shutdown").args(args).creation_flags(CREATE_NO_WINDOW).status().is_ok_and(|s| s.success())
}

#[cfg(not(windows))]
fn lock() -> bool {
    false
}

#[cfg(not(windows))]
fn shutdown(_args: &[&str]) -> bool {
    false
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

/// Chat escrito: si el texto es una orden ("cierra Chrome", "pon vallenato"), la hace y
/// devuelve lo que pasó; si es una pregunta, devuelve `None` y el chat se la pasa a la IA.
#[tauri::command]
pub async fn assistant_try(app: tauri::AppHandle, text: String) -> Option<Outcome> {
    if matches!(super::intent::parse_intent(&text), Intent::Chat(_)) {
        return None;
    }
    tauri::async_runtime::spawn_blocking(move || run_text(&app, &text)).await.ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn apps(names: &[&str]) -> Vec<AppEntry> {
        names.iter().map(|n| AppEntry { name: n.to_string(), path: PathBuf::from(format!("{n}.lnk")) }).collect()
    }

    #[test]
    fn music_targets() {
        assert_eq!(music_target("café"), "https://music.youtube.com/search?q=caf%C3%A9");
    }

    #[test]
    fn web_app_opens_on_the_search() {
        let args = " --profile-directory=Default --app-id=cinhimbnkkaeohfgghhklpknlkffjgod";
        assert_eq!(
            web_app_args(args, "https://music.youtube.com/search?q=x"),
            Some(vec![
                "--profile-directory=Default".to_string(),
                "--app-id=cinhimbnkkaeohfgghhklpknlkffjgod".to_string(),
                "--app-launch-url-for-shortcuts-menu-item=https://music.youtube.com/search?q=x".to_string(),
            ])
        );
        assert_eq!(web_app_args("--app-id=abc", "u"), Some(vec!["--app-id=abc".to_string(), "--app-launch-url-for-shortcuts-menu-item=u".to_string()]));
        assert_eq!(web_app_args("--new-window", "u"), None, "sin app-id no es una app web");
    }

    #[test]
    fn plans() {
        let a = apps(&["Spotify", "Discord"]);
        assert_eq!(plan(Intent::OpenApp("discord".into()), &a, &[]), Step::Open { name: "Discord".into(), path: "Discord.lnk".into() });
        assert!(matches!(plan(Intent::OpenApp("xyz".into()), &a, &[]), Step::Fail(t) if t.starts_with("No encontré")));
        assert_eq!(plan(Intent::Media(MediaAction::Next), &a, &[]), Step::Media("next"));
        assert_eq!(plan(Intent::Media(MediaAction::Pause), &a, &[]), Step::Media("pause"));
        let ytm = "https://music.youtube.com/search?q=jazz".to_string();
        assert_eq!(plan(Intent::PlayMusic("jazz".into()), &a, &[]), Step::Music { url: ytm.clone(), app: None, label: "jazz".into() }, "Spotify ya no se usa");
        let with_app = apps(&["Spotify", "YouTube Music"]);
        assert_eq!(
            plan(Intent::PlayMusic("jazz".into()), &with_app, &[]),
            Step::Music { url: ytm, app: Some("YouTube Music.lnk".into()), label: "jazz".into() }
        );
        assert_eq!(plan(Intent::Chat("hola".into()), &a, &[]), Step::Chat("hola".into()));
    }

    #[test]
    fn open_resolves_beyond_the_start_menu() {
        let a = apps(&["Spotify", "Configuración", "YouTube Music"]);
        let target = |q: &str, files: &[AppEntry]| plan(Intent::OpenApp(q.into()), &a, files);
        // Una app con el nombre exacto gana a todo.
        assert_eq!(target("configuracion", &[]), Step::Open { name: "Configuración".into(), path: "Configuración.lnk".into() });
        assert!(matches!(target("descargas", &[]), Step::OpenTarget { target, .. } if target == "shell:Downloads"));
        assert!(matches!(target("bluetooth", &[]), Step::OpenTarget { target, .. } if target == "ms-settings:bluetooth"));
        assert!(matches!(target("youtube", &[]), Step::OpenTarget { target, .. } if target == "https://www.youtube.com"));
        assert!(matches!(target("github punto com", &[]), Step::OpenTarget { target, .. } if target == "https://github.com"));
        let files = vec![AppEntry { name: "Presupuesto 2026".into(), path: "C:/d/Presupuesto 2026.xlsx".into() }];
        assert!(matches!(target("presupuesto", &files), Step::Open { name, .. } if name == "Presupuesto 2026"));
    }

    #[test]
    fn searches_and_system_steps() {
        let a = apps(&[]);
        assert_eq!(
            plan(Intent::Search { query: "gatos".into(), site: Site::YouTube }, &a, &[]),
            Step::OpenUri { uri: "https://www.youtube.com/results?search_query=gatos".into(), label: "gatos".into() }
        );
        assert_eq!(search_url("clima hoy", Site::Google), "https://www.google.com/search?q=clima%20hoy");
        assert_eq!(search_url("la gota fria", Site::YouTubeMusic), "https://music.youtube.com/search?q=la%20gota%20fria");
        assert_eq!(plan(Intent::CloseApp("chrome".into()), &[], &[]), Step::Close("chrome".into()));
        assert_eq!(plan(Intent::System(SystemAction::Lock), &a, &[]), Step::System(SystemAction::Lock));
        assert_eq!(plan(Intent::Type("hola".into()), &a, &[]), Step::Type("hola".into()));
    }
}

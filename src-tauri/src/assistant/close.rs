//! "Cierra Chrome": le pide a cada ventana de esa app que se cierre, como al pulsar su X
//! (WM_CLOSE). Si la app solo se escondió en la bandeja (WhatsApp, Spotify, Discord...), se
//! termina; si sigue mostrando una ventana (p. ej. "¿guardar cambios?"), se deja y se avisa.
use super::intent::normalize;

/// Nombres dichos → nombre del ejecutable (sin `.exe`).
const EXES: [(&str, &str); 24] = [
    ("chrome", "chrome"),
    ("google chrome", "chrome"),
    ("google", "chrome"),
    ("edge", "msedge"),
    ("microsoft edge", "msedge"),
    ("el navegador", "msedge"),
    ("word", "winword"),
    ("powerpoint", "powerpnt"),
    ("power point", "powerpnt"),
    ("excel", "excel"),
    ("outlook", "olk"),
    ("teams", "ms teams"),
    ("bloc de notas", "notepad"),
    ("notepad", "notepad"),
    ("explorador", "explorer"),
    ("explorador de archivos", "explorer"),
    ("archivos", "explorer"),
    ("calculadora", "calculatorapp"),
    ("configuracion", "systemsettings"),
    ("administrador de tareas", "taskmgr"),
    ("visual studio code", "code"),
    ("vs code", "code"),
    ("firefox", "firefox"),
    ("opera", "opera"),
];

/// Clases de ventana del propio Windows (escritorio y barra de tareas): nunca se cierran.
pub const SHELL_CLASSES: [&str; 4] = ["Progman", "WorkerW", "Shell_TrayWnd", "Shell_SecondaryTrayWnd"];

/// ¿Esta ventana (ejecutable y título) es de la app que se pidió cerrar?
pub fn matches(query: &str, exe_stem: &str, title: &str) -> bool {
    let q = normalize(query);
    if q.is_empty() {
        return false;
    }
    let exe = normalize(exe_stem);
    if EXES.iter().any(|(said, e)| *said == q && *e == exe) {
        return true;
    }
    if !exe.is_empty() && exe.replace(' ', "") == q.replace(' ', "") {
        return true;
    }
    // Apps de la Tienda (ApplicationFrameHost) y navegadores: el nombre va al final del título.
    let app_part = normalize(tail(title));
    !app_part.is_empty() && (app_part == q || app_part.ends_with(&format!(" {q}")))
}

/// Lo que va tras el último " - " o " — " del título (donde suele ir el nombre de la app).
fn tail(title: &str) -> &str {
    let cut = [" - ", " — "].iter().filter_map(|sep| title.rfind(sep).map(|i| i + sep.len())).max();
    cut.map_or(title, |i| &title[i..])
}

/// Nombre bonito para el mensaje: el final del título de la primera ventana, o lo pedido.
pub fn label(query: &str, title: Option<&str>) -> String {
    title
        .map(tail)
        .map(str::trim)
        .filter(|t| !t.is_empty() && t.chars().count() <= 40)
        .map(str::to_string)
        .unwrap_or_else(|| query.trim().to_string())
}

/// Procesos de Windows o compartidos que nunca se terminan (cerrar sus ventanas sí).
pub const PROTECTED: [&str; 14] = [
    "explorer", "applicationframehost", "dwm", "csrss", "winlogon", "svchost", "lsass", "services",
    "textinputhost", "searchhost", "startmenuexperiencehost", "shellexperiencehost", "msedgewebview2", "nala",
];

/// Qué hacer con una app tras pedirle que se cierre y esperar.
#[derive(Debug, PartialEq, Eq)]
pub enum After {
    /// Ya no está.
    Gone,
    /// Sigue mostrando una ventana: está preguntando algo (guardar...). No se toca.
    Asking,
    /// Escondió sus ventanas pero sigue viva en la bandeja: se termina.
    Kill,
    /// Sigue viva, pero es de Windows o compartida: se deja.
    Keep,
}

pub fn after_close(exe: &str, still_visible: bool, alive: bool) -> After {
    match (still_visible, alive) {
        (true, _) => After::Asking,
        (false, false) => After::Gone,
        (false, true) if PROTECTED.contains(&exe.to_lowercase().as_str()) => After::Keep,
        (false, true) => After::Kill,
    }
}

/// Resultado: cuántas ventanas se pidió cerrar, cuántas rechazó Windows y el nombre.
pub struct Closed {
    pub asked: usize,
    pub refused: usize,
    /// Alguna ventana sigue abierta preguntando algo.
    pub asking: bool,
    pub label: String,
}

/// Una ventana candidata: dónde está y de quién es.
#[cfg(windows)]
pub struct Win {
    pub hwnd: windows::Win32::Foundation::HWND,
    pub pid: u32,
    pub title: String,
    pub class: String,
    pub exe: String,
}

/// Ventanas de primer nivel, visibles y con título, que no son de Nala ni del escritorio.
#[cfg(windows)]
pub fn windows_now() -> Vec<Win> {
    use windows::core::BOOL;
    use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM};
    use windows::Win32::System::Threading::{
        GetCurrentProcessId, OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetClassNameW, GetWindow, GetWindowTextW, GetWindowThreadProcessId, IsWindowVisible, GW_OWNER,
    };

    unsafe extern "system" fn each(hwnd: HWND, out: LPARAM) -> BOOL {
        unsafe { collect(hwnd, out) }
    }
    unsafe fn collect(hwnd: HWND, out: LPARAM) -> BOOL {
        unsafe {
            let out = &mut *(out.0 as *mut Vec<Win>);
            if !IsWindowVisible(hwnd).as_bool() || GetWindow(hwnd, GW_OWNER).is_ok_and(|o| !o.is_invalid()) {
                return true.into();
            }
            let mut buf = [0u16; 512];
            let n = GetWindowTextW(hwnd, &mut buf) as usize;
            let title = String::from_utf16_lossy(&buf[..n]);
            let n = GetClassNameW(hwnd, &mut buf) as usize;
            let class = String::from_utf16_lossy(&buf[..n]);
            let mut pid = 0u32;
            GetWindowThreadProcessId(hwnd, Some(&mut pid));
            if !title.trim().is_empty() {
                out.push(Win { hwnd, pid, title, class, exe: String::new() });
            }
            true.into()
        }
    }
    fn exe_stem(pid: u32) -> String {
        unsafe {
            let Ok(h) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else { return String::new() };
            let mut buf = [0u16; 1024];
            let mut len = buf.len() as u32;
            let ok = QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, windows::core::PWSTR(buf.as_mut_ptr()), &mut len).is_ok();
            let _ = CloseHandle(h);
            if !ok {
                return String::new();
            }
            let path = String::from_utf16_lossy(&buf[..len as usize]);
            std::path::Path::new(&path).file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default()
        }
    }

    let mut wins: Vec<Win> = Vec::new();
    unsafe {
        let _ = EnumWindows(Some(each), LPARAM(&mut wins as *mut _ as isize));
    }
    let me = unsafe { GetCurrentProcessId() };
    wins.retain(|w| w.pid != me && !SHELL_CLASSES.contains(&w.class.as_str()));
    for w in &mut wins {
        w.exe = exe_stem(w.pid);
    }
    wins
}

#[cfg(windows)]
pub fn close(query: &str) -> Closed {
    use windows::Win32::Foundation::{CloseHandle, LPARAM, WAIT_TIMEOUT, WPARAM};
    use windows::Win32::System::Threading::{
        OpenProcess, TerminateProcess, WaitForSingleObject, PROCESS_SYNCHRONIZE, PROCESS_TERMINATE,
    };
    use windows::Win32::UI::WindowsAndMessaging::{IsWindow, IsWindowVisible, PostMessageW, WM_CLOSE};
    let mut out = Closed { asked: 0, refused: 0, asking: false, label: query.trim().to_string() };
    let mut first: Option<String> = None;
    let targets: Vec<Win> = windows_now().into_iter().filter(|w| matches(query, &w.exe, &w.title)).collect();
    for w in &targets {
        first.get_or_insert_with(|| w.title.clone());
        out.asked += 1;
        if unsafe { PostMessageW(Some(w.hwnd), WM_CLOSE, WPARAM(0), LPARAM(0)) }.is_err() {
            out.refused += 1; // Apps abiertas como administrador: Windows no deja.
        }
    }
    out.label = label(query, first.as_deref());
    if out.asked == out.refused {
        return out;
    }
    let visible = |w: &Win| unsafe { IsWindow(Some(w.hwnd)).as_bool() && IsWindowVisible(w.hwnd).as_bool() };
    // Hasta 3 s para cerrarse por las buenas.
    for _ in 0..20 {
        if !targets.iter().any(visible) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(150));
    }
    let mut pids: Vec<(u32, &str, bool)> = Vec::new();
    for w in &targets {
        match pids.iter_mut().find(|p| p.0 == w.pid) {
            Some(p) => p.2 |= visible(w),
            None => pids.push((w.pid, &w.exe, visible(w))),
        }
    }
    for (pid, exe, still) in pids {
        unsafe {
            let Ok(h) = OpenProcess(PROCESS_SYNCHRONIZE | PROCESS_TERMINATE, false, pid) else { continue };
            let alive = WaitForSingleObject(h, 0) == WAIT_TIMEOUT;
            match after_close(exe, still, alive) {
                After::Asking => out.asking = true,
                After::Kill => {
                    let _ = TerminateProcess(h, 0);
                }
                After::Gone | After::Keep => {}
            }
            let _ = CloseHandle(h);
        }
    }
    out
}

#[cfg(not(windows))]
pub fn close(query: &str) -> Closed {
    Closed { asked: 0, refused: 0, asking: false, label: query.to_string() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_by_spoken_name_exe_or_title() {
        assert!(matches("google chrome", "chrome", "YouTube - Google Chrome"));
        assert!(matches("chrome", "chrome", "Nueva pestaña - Google Chrome"));
        assert!(matches("spotify", "Spotify", "Spotify Premium"));
        assert!(matches("word", "WINWORD", "Documento1 - Word"));
        assert!(matches("whatsapp", "ApplicationFrameHost", "WhatsApp"));
        assert!(matches("calculadora", "ApplicationFrameHost", "Calculadora"));
        assert!(matches("discord", "Discord", "#general | Mi servidor - Discord"));
    }

    #[test]
    fn does_not_close_the_wrong_app() {
        assert!(!matches("chrome", "msedge", "Google - Microsoft Edge"), "una pestaña de Google en Edge no es Chrome");
        assert!(!matches("word", "notepad", "Lista de palabras word.txt - Bloc de notas"));
        assert!(!matches("", "chrome", "Google Chrome"));
        assert!(!matches("spotify", "chrome", "Spotify – Canción - Google Chrome"), "la web de Spotify en Chrome no es la app");
    }

    #[test]
    fn apps_hiding_in_the_tray_are_ended_but_not_windows_itself() {
        assert_eq!(after_close("WhatsApp.Root", false, true), After::Kill);
        assert_eq!(after_close("Spotify", false, true), After::Kill);
        assert_eq!(after_close("notepad", true, true), After::Asking, "preguntando si guardar: no se toca");
        assert_eq!(after_close("chrome", false, false), After::Gone);
        assert_eq!(after_close("explorer", false, true), After::Keep);
        assert_eq!(after_close("ApplicationFrameHost", false, true), After::Keep);
        assert_eq!(after_close("msedgewebview2", false, true), After::Keep, "WebView2 la comparten otras apps (y Nala)");
    }

    #[test]
    fn label_uses_the_app_part_of_the_title() {
        assert_eq!(label("chrome", Some("YouTube - Google Chrome")), "Google Chrome");
        assert_eq!(label("spotify", None), "spotify");
    }
}

#[cfg(all(test, windows))]
mod real {
    #[test]
    #[ignore = "lista las ventanas reales (no cierra nada)"]
    fn real_list_windows() {
        for w in super::windows_now() {
            let m: Vec<&str> = ["google chrome", "chrome", "whatsapp"].into_iter().filter(|q| super::matches(q, &w.exe, &w.title)).collect();
            println!("{:<22} {:<28} {:<45} {:?}", w.exe, w.class, w.title.chars().take(45).collect::<String>(), m);
        }
    }
}


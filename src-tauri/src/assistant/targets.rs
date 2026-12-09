//! Lo que "abre X" puede abrir además de las apps del menú Inicio: carpetas, páginas de
//! Configuración, herramientas de Windows, webs conocidas, dominios y archivos recientes.
use std::path::PathBuf;

use super::apps::AppEntry;
use super::intent::normalize;

/// Carpetas, Configuración y herramientas de Windows: (nombres, destino, etiqueta).
const BUILTIN: &[(&[&str], &str, &str)] = &[
    (&["descargas", "carpeta de descargas"], "shell:Downloads", "Descargas"),
    (&["documentos"], "shell:Personal", "Documentos"),
    (&["escritorio", "carpeta del escritorio"], "shell:Desktop", "Escritorio"),
    (&["imagenes", "fotos"], "shell:My Pictures", "Imágenes"),
    (&["videos"], "shell:My Video", "Vídeos"),
    (&["carpeta de musica"], "shell:My Music", "Música"),
    (&["capturas", "capturas de pantalla"], "shell:Screenshots", "Capturas de pantalla"),
    (&["este equipo", "mi pc", "mi equipo", "explorador", "explorador de archivos", "archivos"], "shell:MyComputerFolder", "Este equipo"),
    (&["papelera", "papelera de reciclaje"], "shell:RecycleBinFolder", "la Papelera"),
    (&["configuracion", "ajustes", "configuracion de windows"], "ms-settings:", "Configuración"),
    (&["bluetooth"], "ms-settings:bluetooth", "Bluetooth"),
    (&["wifi", "wi fi", "redes", "red"], "ms-settings:network-wifi", "Wi-Fi"),
    (&["pantalla"], "ms-settings:display", "Pantalla"),
    (&["sonido"], "ms-settings:sound", "Sonido"),
    (&["windows update", "actualizaciones"], "ms-settings:windowsupdate", "Windows Update"),
    (&["fondo de pantalla", "fondo"], "ms-settings:personalization-background", "Fondo"),
    (&["colores", "modo oscuro"], "ms-settings:colors", "Colores"),
    (&["aplicaciones instaladas", "programas instalados", "aplicaciones"], "ms-settings:appsfeatures", "Aplicaciones"),
    (&["energia", "bateria"], "ms-settings:powersleep", "Energía"),
    (&["notificaciones"], "ms-settings:notifications", "Notificaciones"),
    (&["privacidad"], "ms-settings:privacy", "Privacidad"),
    (&["microfono"], "ms-settings:privacy-microphone", "Micrófono"),
    (&["impresoras"], "ms-settings:printers", "Impresoras"),
    (&["almacenamiento"], "ms-settings:storagesense", "Almacenamiento"),
    (&["fecha y hora", "hora"], "ms-settings:dateandtime", "Fecha y hora"),
    (&["idioma"], "ms-settings:regionlanguage", "Idioma"),
    (&["mouse", "raton"], "ms-settings:mousetouchpad", "Mouse"),
    (&["vpn"], "ms-settings:network-vpn", "VPN"),
    (&["administrador de tareas"], "taskmgr.exe", "el Administrador de tareas"),
    (&["panel de control"], "control.exe", "el Panel de control"),
    (&["cmd", "simbolo del sistema", "consola"], "cmd.exe", "el Símbolo del sistema"),
    (&["powershell"], "powershell.exe", "PowerShell"),
    (&["terminal"], "wt.exe", "Terminal"),
    (&["bloc de notas", "notas"], "notepad.exe", "el Bloc de notas"),
    (&["calculadora"], "calc.exe", "la Calculadora"),
    (&["paint"], "mspaint.exe", "Paint"),
    (&["recortes", "herramienta de recortes"], "ms-screenclip:", "Recortes"),
    (&["editor del registro", "registro"], "regedit.exe", "el Editor del Registro"),
    (&["administrador de dispositivos"], "devmgmt.msc", "el Administrador de dispositivos"),
    (&["servicios"], "services.msc", "Servicios"),
    (&["visor de eventos"], "eventvwr.msc", "el Visor de eventos"),
    (&["informacion del sistema"], "msinfo32.exe", "Información del sistema"),
    (&["teclado en pantalla"], "osk.exe", "el teclado en pantalla"),
    (&["lupa"], "magnify.exe", "la Lupa"),
];

/// Webs conocidas: (nombres, dirección, etiqueta).
const SITES: &[(&[&str], &str, &str)] = &[
    (&["youtube"], "https://www.youtube.com", "YouTube"),
    (&["youtube music"], "https://music.youtube.com", "YouTube Music"),
    (&["google"], "https://www.google.com", "Google"),
    (&["gmail", "correo", "mi correo"], "https://mail.google.com", "Gmail"),
    (&["google drive", "drive"], "https://drive.google.com", "Google Drive"),
    (&["google maps", "maps", "mapas"], "https://maps.google.com", "Google Maps"),
    (&["traductor", "google translate", "traductor de google"], "https://translate.google.com", "el Traductor"),
    (&["netflix"], "https://www.netflix.com", "Netflix"),
    (&["facebook"], "https://www.facebook.com", "Facebook"),
    (&["instagram"], "https://www.instagram.com", "Instagram"),
    (&["twitter", "x"], "https://x.com", "X"),
    (&["tiktok", "tik tok"], "https://www.tiktok.com", "TikTok"),
    (&["whatsapp web"], "https://web.whatsapp.com", "WhatsApp Web"),
    (&["chatgpt", "chat gpt"], "https://chatgpt.com", "ChatGPT"),
    (&["claude"], "https://claude.ai", "Claude"),
    (&["github"], "https://github.com", "GitHub"),
    (&["amazon"], "https://www.amazon.com", "Amazon"),
    (&["mercado libre", "mercadolibre"], "https://www.mercadolibre.com", "Mercado Libre"),
    (&["wikipedia"], "https://es.wikipedia.org", "Wikipedia"),
    (&["outlook", "hotmail"], "https://outlook.live.com", "Outlook"),
    (&["twitch"], "https://www.twitch.tv", "Twitch"),
    (&["reddit"], "https://www.reddit.com", "Reddit"),
    (&["linkedin"], "https://www.linkedin.com", "LinkedIn"),
    (&["prime video", "amazon prime"], "https://www.primevideo.com", "Prime Video"),
    (&["disney plus", "disney"], "https://www.disneyplus.com", "Disney+"),
    (&["pinterest"], "https://www.pinterest.com", "Pinterest"),
    (&["canva"], "https://www.canva.com", "Canva"),
    (&["duolingo"], "https://www.duolingo.com", "Duolingo"),
];

/// Terminaciones que hacen que "algo punto com" se abra como web.
const TLDS: [&str; 20] = [
    "com", "net", "org", "es", "co", "io", "ai", "app", "dev", "tv", "edu", "gov", "mx", "ar", "cl", "pe", "ec", "ve", "info", "me",
];

/// Destino ya resuelto: algo que `shell_open` sabe abrir.
#[derive(Debug, Clone, PartialEq)]
pub struct Target {
    pub target: String,
    pub label: String,
}

fn lookup(table: &[(&[&str], &str, &str)], q: &str) -> Option<Target> {
    table
        .iter()
        .find(|(names, _, _)| names.contains(&q))
        .map(|(_, t, l)| Target { target: t.to_string(), label: l.to_string() })
}

/// Carpeta, página de Configuración o herramienta de Windows.
pub fn builtin(query: &str) -> Option<Target> {
    let q = normalize(query);
    builtin_exact(&q).or_else(|| {
        // Acento costeño: la "s" final se aspira ("lo documento", "la descarga").
        let q = ["la ", "lo ", "el "].iter().find_map(|a| q.strip_prefix(a)).unwrap_or(&q);
        let plural: Vec<String> = q.split(' ').map(|w| if w.ends_with('s') { w.to_string() } else { format!("{w}s") }).collect();
        builtin_exact(&plural.join(" "))
    })
}

fn builtin_exact(q: &str) -> Option<Target> {
    let q = q.strip_prefix("mis ").or_else(|| q.strip_prefix("mi ")).filter(|r| lookup(BUILTIN, r).is_some()).unwrap_or(q);
    if let Some(t) = lookup(BUILTIN, q) {
        return Some(t);
    }
    let rest = ["la carpeta de ", "carpeta de ", "la carpeta ", "carpeta ", "configuracion de ", "configuracion del ", "ajustes de ", "ajustes del "]
        .iter()
        .find_map(|p| q.strip_prefix(p))?;
    lookup(BUILTIN, rest)
}

/// Web conocida por su nombre.
pub fn site(query: &str) -> Option<Target> {
    let q = normalize(query);
    let q = q.strip_prefix("la pagina de ").or_else(|| q.strip_prefix("la web de ")).unwrap_or(&q);
    lookup(SITES, q)
}

/// "google punto com", "youtube.com", "es.wikipedia.org" → https://...
pub fn domain(query: &str) -> Option<Target> {
    let q = normalize(query);
    let words: Vec<&str> = q.split(' ').collect();
    let tld = *words.last()?;
    if words.len() < 2 || !TLDS.contains(&tld) {
        return None;
    }
    let host = if words.contains(&"punto") {
        // "mercado libre punto com": los espacios dentro de cada trozo se juntan.
        q.split(" punto ").map(|part| part.replace(' ', "")).collect::<Vec<_>>().join(".")
    } else {
        // "youtube.com" llega como "youtube com": cada espacio era un punto.
        words.join(".")
    };
    let valid = host.split('.').all(|l| !l.is_empty() && l.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'));
    valid.then(|| Target { target: format!("https://{host}"), label: host.clone() })
}

/// Extensiones que nunca se abren por voz desde las carpetas del usuario (instaladores, scripts).
const RISKY: [&str; 12] = ["exe", "bat", "cmd", "ps1", "msi", "vbs", "js", "jse", "scr", "com", "wsf", "hta"];

/// Archivo o carpeta por su nombre (sin extensión): igual o empieza por lo dicho; los recientes primero.
pub fn find_file<'a>(files: &'a [AppEntry], query: &str) -> Option<&'a AppEntry> {
    let q = normalize(query);
    if q.is_empty() {
        return None;
    }
    let exact = files.iter().find(|f| normalize(&f.name) == q);
    exact.or_else(|| files.iter().find(|f| normalize(&f.name).starts_with(&q)))
}

/// Nombre visible de un archivo: sin `.lnk` (recientes) ni extensión. `None` si es arriesgado.
pub fn file_entry(path: PathBuf) -> Option<AppEntry> {
    let file = path.file_name()?.to_string_lossy().to_string();
    let shown = file.strip_suffix(".lnk").unwrap_or(&file).to_string();
    let (stem, ext) = match shown.rsplit_once('.') {
        Some((s, e)) if !s.is_empty() && e.len() <= 5 && !e.contains(' ') => (s.to_string(), e.to_lowercase()),
        _ => (shown.clone(), String::new()),
    };
    if RISKY.contains(&ext.as_str()) || stem.starts_with('.') || stem.eq_ignore_ascii_case("desktop") {
        return None;
    }
    Some(AppEntry { name: stem, path })
}

/// Recientes de Windows, y lo que hay en Escritorio, Documentos y Descargas (sin entrar en subcarpetas).
pub fn scan_files() -> Vec<AppEntry> {
    let mut dirs: Vec<PathBuf> = Vec::new();
    if let Some(p) = std::env::var_os("APPDATA") {
        dirs.push(PathBuf::from(p).join(r"Microsoft\Windows\Recent"));
    }
    dirs.extend(known_folders());
    let mut out = Vec::new();
    for dir in dirs {
        let Ok(rd) = std::fs::read_dir(&dir) else { continue };
        let mut entries: Vec<(std::time::SystemTime, PathBuf)> = rd
            .flatten()
            .map(|e| (e.metadata().and_then(|m| m.modified()).unwrap_or(std::time::UNIX_EPOCH), e.path()))
            .collect();
        // Lo más nuevo primero, y como mucho 300 por carpeta.
        entries.sort_by(|a, b| b.0.cmp(&a.0));
        out.extend(entries.into_iter().take(300).filter_map(|(_, p)| file_entry(p)));
    }
    out
}

#[cfg(windows)]
fn known_folders() -> Vec<PathBuf> {
    use windows::Win32::System::Com::CoTaskMemFree;
    use windows::Win32::UI::Shell::{FOLDERID_Desktop, FOLDERID_Documents, FOLDERID_Downloads, SHGetKnownFolderPath, KF_FLAG_DEFAULT};
    let mut out = Vec::new();
    for id in [FOLDERID_Desktop, FOLDERID_Documents, FOLDERID_Downloads] {
        unsafe {
            if let Ok(p) = SHGetKnownFolderPath(&id, KF_FLAG_DEFAULT, None) {
                if let Ok(s) = p.to_string() {
                    out.push(PathBuf::from(s));
                }
                CoTaskMemFree(Some(p.0 as *const _));
            }
        }
    }
    out
}

#[cfg(not(windows))]
fn known_folders() -> Vec<PathBuf> {
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folders_settings_and_tools() {
        assert_eq!(builtin("descargas").unwrap().target, "shell:Downloads");
        // En la costa la "s" final se aspira: "abre lo documento".
        assert_eq!(builtin("documento").unwrap().target, "shell:Personal");
        assert_eq!(builtin("la descarga").unwrap().target, "shell:Downloads");
        assert_eq!(builtin("mis descargas").unwrap().target, "shell:Downloads");
        assert_eq!(builtin("la carpeta de documentos").unwrap().target, "shell:Personal");
        assert_eq!(builtin("Configuración").unwrap().target, "ms-settings:");
        assert_eq!(builtin("configuración de bluetooth").unwrap().target, "ms-settings:bluetooth");
        assert_eq!(builtin("administrador de tareas").unwrap().target, "taskmgr.exe");
        assert_eq!(builtin("mi pc").unwrap().target, "shell:MyComputerFolder");
        assert!(builtin("spotify").is_none());
    }

    #[test]
    fn known_sites() {
        assert_eq!(site("YouTube").unwrap().target, "https://www.youtube.com");
        assert_eq!(site("whatsapp web").unwrap().target, "https://web.whatsapp.com");
        assert_eq!(site("la página de netflix").unwrap().target, "https://www.netflix.com");
        assert!(site("bloc de notas").is_none());
    }

    #[test]
    fn domains() {
        assert_eq!(domain("youtube.com").unwrap().target, "https://youtube.com");
        assert_eq!(domain("google punto com").unwrap().target, "https://google.com");
        assert_eq!(domain("mercado libre punto com").unwrap().target, "https://mercadolibre.com");
        assert_eq!(domain("es.wikipedia.org").unwrap().target, "https://es.wikipedia.org");
        assert!(domain("bloc de notas").is_none());
        assert!(domain("com").is_none());
    }

    #[test]
    fn files_by_name_without_risky_ones() {
        let f = |p: &str| file_entry(PathBuf::from(p));
        assert_eq!(f(r"C:\u\Recent\Tarea final.docx.lnk").unwrap().name, "Tarea final");
        assert_eq!(f(r"C:\u\Descargas\Fotos viaje").unwrap().name, "Fotos viaje");
        assert!(f(r"C:\u\Descargas\setup.exe").is_none());
        assert!(f(r"C:\u\Descargas\script.ps1").is_none());
        let files: Vec<AppEntry> = [r"C:\a\Tarea final.docx", r"C:\a\Tarea.pdf"].iter().filter_map(|p| f(p)).collect();
        assert_eq!(find_file(&files, "tarea").unwrap().name, "Tarea");
        assert_eq!(find_file(&files, "tarea fin").unwrap().name, "Tarea final");
        assert!(find_file(&files, "presupuesto").is_none());
    }
}

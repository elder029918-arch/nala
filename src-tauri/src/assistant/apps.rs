//! Índice de apps del menú Inicio: lo único que Nala abre por orden de voz o del móvil.
use std::path::PathBuf;

use super::intent::normalize;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppEntry {
    pub name: String,
    pub path: PathBuf,
}

/// Mejor coincidencia: exacta > empieza por > contiene; empate → nombre más corto, luego alfabético.
/// Destino y argumentos de un acceso directo `.lnk`.
#[cfg(windows)]
pub fn read_shortcut(lnk: &std::path::Path) -> Option<(PathBuf, String)> {
    use windows::core::{Interface, HSTRING};
    use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, IPersistFile, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, STGM_READ};
    use windows::Win32::UI::Shell::{IShellLinkW, ShellLink};
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).ok()?;
        link.cast::<IPersistFile>().ok()?.Load(&HSTRING::from(lnk.as_os_str()), STGM_READ).ok()?;
        let mut target = [0u16; 1024];
        link.GetPath(&mut target, std::ptr::null_mut(), 0).ok()?;
        let mut args = [0u16; 2048];
        link.GetArguments(&mut args).ok()?;
        let s = |b: &[u16]| String::from_utf16_lossy(&b[..b.iter().position(|c| *c == 0).unwrap_or(b.len())]);
        let target = s(&target);
        (!target.is_empty()).then(|| (PathBuf::from(target), s(&args)))
    }
}

#[cfg(not(windows))]
pub fn read_shortcut(_lnk: &std::path::Path) -> Option<(PathBuf, String)> {
    None
}

pub fn find_app<'a>(apps: &'a [AppEntry], query: &str) -> Option<&'a AppEntry> {
    let q = normalize(query);
    if q.is_empty() {
        return None;
    }
    apps.iter()
        .filter_map(|a| {
            let n = normalize(&a.name);
            let rank = if n == q { 0 } else if n.starts_with(&q) { 1 } else if n.contains(&q) { 2 } else { return None };
            Some((rank, n.len(), n, a))
        })
        .min_by(|x, y| (x.0, x.1, &x.2).cmp(&(y.0, y.1, &y.2)))
        .map(|t| t.3)
}

/// Accesos directos del menú Inicio (todo el equipo y el usuario), sin desinstaladores.
pub fn scan_start_menu() -> Vec<AppEntry> {
    let mut roots = Vec::new();
    if let Ok(p) = std::env::var("ProgramData") {
        roots.push(PathBuf::from(p).join(r"Microsoft\Windows\Start Menu\Programs"));
    }
    if let Ok(p) = std::env::var("APPDATA") {
        roots.push(PathBuf::from(p).join(r"Microsoft\Windows\Start Menu\Programs"));
    }
    let mut out: Vec<AppEntry> = Vec::new();
    let mut stack = roots;
    while let Some(dir) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&dir) else { continue };
        for e in rd.flatten() {
            let path = e.path();
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().is_some_and(|x| x.eq_ignore_ascii_case("lnk")) {
                let name = path.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
                let low = normalize(&name);
                if name.is_empty() || low.contains("uninstall") || low.contains("desinstalar") {
                    continue;
                }
                if !out.iter().any(|a| normalize(&a.name) == low) {
                    out.push(AppEntry { name, path });
                }
            }
        }
    }
    out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    out
}

/// Junta los accesos directos con las apps empaquetadas del menú Inicio (Store):
/// gana el acceso directo si el nombre coincide; sin desinstaladores; orden alfabético.
pub fn merge_apps(lnk: Vec<AppEntry>, packaged: Vec<AppEntry>) -> Vec<AppEntry> {
    let mut out = lnk;
    for p in packaged {
        let low = normalize(&p.name);
        if low.is_empty() || low.contains("uninstall") || low.contains("desinstalar") {
            continue;
        }
        if !out.iter().any(|a| normalize(&a.name) == low) {
            out.push(p);
        }
    }
    out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    out
}

/// Apps de la carpeta "Aplicaciones" del menú Inicio (incluye las de la Store, que no tienen
/// acceso directo). Se abren con `shell:AppsFolder\<id>`, nunca con rutas dictadas.
pub fn scan_packaged() -> Vec<AppEntry> {
    #[cfg(windows)]
    {
        std::thread::spawn(win::apps_folder).join().unwrap_or_default()
    }
    #[cfg(not(windows))]
    {
        Vec::new()
    }
}

#[cfg(windows)]
mod win {
    use super::AppEntry;
    use std::path::PathBuf;
    use windows::Win32::System::Com::{CoInitializeEx, CoTaskMemFree, COINIT_APARTMENTTHREADED};
    use windows::Win32::UI::Shell::{
        BHID_EnumItems, FOLDERID_AppsFolder, IEnumShellItems, IShellItem, SHGetKnownFolderItem, KF_FLAG_DEFAULT,
        SIGDN, SIGDN_NORMALDISPLAY, SIGDN_PARENTRELATIVEPARSING,
    };

    fn name(item: &IShellItem, kind: SIGDN) -> Option<String> {
        unsafe {
            let p = item.GetDisplayName(kind).ok()?;
            let s = p.to_string().ok();
            CoTaskMemFree(Some(p.0 as *const _));
            s
        }
    }

    pub fn apps_folder() -> Vec<AppEntry> {
        let mut out = Vec::new();
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let Ok(folder) = SHGetKnownFolderItem::<IShellItem>(&FOLDERID_AppsFolder, KF_FLAG_DEFAULT, None) else {
                return out;
            };
            let Ok(items) = folder.BindToHandler::<_, IEnumShellItems>(None, &BHID_EnumItems) else { return out };
            loop {
                let mut slot = [None];
                if items.Next(&mut slot, None).is_err() {
                    break;
                }
                let Some(item) = slot[0].take() else { break };
                if let (Some(n), Some(id)) = (name(&item, SIGDN_NORMALDISPLAY), name(&item, SIGDN_PARENTRELATIVEPARSING)) {
                    out.push(AppEntry { name: n, path: PathBuf::from(format!(r"shell:AppsFolder\{id}")) });
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn apps(names: &[&str]) -> Vec<AppEntry> {
        names.iter().map(|n| AppEntry { name: n.to_string(), path: PathBuf::from(format!("{n}.lnk")) }).collect()
    }

    #[test]
    #[ignore = "lee la carpeta Aplicaciones real de Windows"]
    fn real_apps_folder_lists_calculator() {
        let p = scan_packaged();
        println!("{} apps; calc = {:?}", p.len(), p.iter().find(|a| a.name.to_lowercase().contains("calcul")));
        assert!(!p.is_empty());
    }

    #[test]
    fn packaged_apps_join_the_index_without_duplicates() {
        let lnk = apps(&["Spotify", "Zoom"]);
        let pkg = vec![
            AppEntry { name: "Calculadora".into(), path: PathBuf::from(r"shell:AppsFolder\Microsoft.WindowsCalculator_8wekyb3d8bbwe!App") },
            AppEntry { name: "spotify".into(), path: PathBuf::from(r"shell:AppsFolder\Spotify!App") },
            AppEntry { name: "Desinstalar algo".into(), path: PathBuf::from(r"shell:AppsFolder\x") },
        ];
        let m = merge_apps(lnk, pkg);
        let names: Vec<&str> = m.iter().map(|a| a.name.as_str()).collect();
        assert_eq!(names, vec!["Calculadora", "Spotify", "Zoom"]);
        assert_eq!(m[1].path, PathBuf::from("Spotify.lnk"), "gana el acceso directo");
    }

    #[test]
    fn best_match() {
        let a = apps(&["Visual Studio Code", "Code Insiders", "Spotify", "Bloc de notas"]);
        assert_eq!(find_app(&a, "code").unwrap().name, "Code Insiders");
        assert_eq!(find_app(&a, "spoti").unwrap().name, "Spotify");
        assert_eq!(find_app(&a, "visual studio code").unwrap().name, "Visual Studio Code");
        assert_eq!(find_app(&a, "BLOC DE NOTAS").unwrap().name, "Bloc de notas");
        assert!(find_app(&a, "xyz").is_none());
        assert!(find_app(&a, "  ").is_none());
    }

    #[test]
    fn ignores_accents() {
        let a = apps(&["Calculadora", "Música"]);
        assert_eq!(find_app(&a, "musica").unwrap().name, "Música");
    }
}

#[cfg(all(test, windows))]
mod real_shortcut {
    #[test]
    #[ignore = "lee los accesos directos reales del menú Inicio (no abre nada)"]
    fn real_youtube_music_shortcut() {
        let apps = super::merge_apps(super::scan_start_menu(), super::scan_packaged());
        let ytm = apps.iter().find(|a| super::normalize(&a.name) == "youtube music").expect("YouTube Music en el menú Inicio");
        let (exe, args) = super::read_shortcut(&ytm.path).expect("acceso directo legible");
        println!("{} -> {} {}", ytm.path.display(), exe.display(), args);
        assert!(crate::assistant::actions::web_app_args(&args, "u").is_some());
    }
}

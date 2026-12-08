//! Índice de apps del menú Inicio: lo único que Nala abre por orden de voz o del móvil.
use std::path::PathBuf;

use super::intent::normalize;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppEntry {
    pub name: String,
    pub path: PathBuf,
}

/// Mejor coincidencia: exacta > empieza por > contiene; empate → nombre más corto, luego alfabético.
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

#[cfg(test)]
mod tests {
    use super::*;

    fn apps(names: &[&str]) -> Vec<AppEntry> {
        names.iter().map(|n| AppEntry { name: n.to_string(), path: PathBuf::from(format!("{n}.lnk")) }).collect()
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

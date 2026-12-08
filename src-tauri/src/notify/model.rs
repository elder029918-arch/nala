//! Lógica pura de notificaciones: cuáles son nuevas, AUMID válido, textos recortados.
use std::collections::HashSet;

use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NotifItem {
    pub id: u32,
    /// Nombre visible de la app que la envió.
    pub app: String,
    pub aumid: String,
    pub title: String,
    pub body: String,
    /// ms UTC.
    pub at: i64,
}

/// Las que no se habían visto, de la más antigua a la más reciente.
pub fn new_items(seen: &HashSet<u32>, current: Vec<NotifItem>) -> Vec<NotifItem> {
    let mut out: Vec<NotifItem> = current.into_iter().filter(|n| !seen.contains(&n.id)).collect();
    out.sort_by_key(|n| n.at);
    out
}

/// AUMID seguro para `shell:AppsFolder\…`: letras, dígitos, `.`, `_`, `-`, `!`.
pub fn valid_aumid(s: &str) -> bool {
    !s.is_empty() && s.len() <= 256 && s.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-' | '!'))
}

/// "0.7.0" → "0.7.0.0" (los paquetes de Windows usan cuatro números).
pub fn package_version(v: &str) -> String {
    let nums: Vec<u32> = v.split(['.', '-', '+']).take(3).map(|p| p.parse().unwrap_or(0)).collect();
    let get = |i: usize| nums.get(i).copied().unwrap_or(0);
    format!("{}.{}.{}.0", get(0), get(1), get(2))
}

/// Recorta por caracteres (nunca parte un emoji) y añade "…" si sobra.
pub fn trim_text(s: &str, max: usize) -> String {
    let s = s.trim();
    if s.chars().count() <= max {
        return s.to_string();
    }
    let mut out: String = s.chars().take(max).collect();
    out.push('…');
    out
}

/// Lo que llega al frontend: sin vista previa, el texto no sale de Rust.
pub fn for_frontend(mut n: NotifItem, preview: bool) -> NotifItem {
    if !preview {
        // El título suele ser quién escribe (un contacto); el cuerpo es lo que dijo.
        n.body.clear();
    }
    n
}

/// Un sondeo: con la lectura fallida (`None`) no se toca nada; la primera lectura solo marca las
/// que ya había; después devuelve las nuevas en orden.
pub fn poll_step(seen: Option<HashSet<u32>>, read: Option<Vec<NotifItem>>) -> (Option<HashSet<u32>>, Vec<NotifItem>) {
    let Some(current) = read else { return (seen, Vec::new()) };
    let ids = current.iter().map(|n| n.id).collect();
    let new = match &seen {
        Some(prev) => new_items(prev, current),
        None => Vec::new(),
    };
    (Some(ids), new)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    fn item(id: u32, at: i64) -> NotifItem {
        NotifItem { id, app: "App".into(), aumid: "A!App".into(), title: "t".into(), body: "b".into(), at }
    }

    #[test]
    fn only_unseen_items_in_time_order() {
        let seen: HashSet<u32> = [1, 2].into_iter().collect();
        let out = new_items(&seen, vec![item(3, 30), item(1, 10), item(4, 20)]);
        assert_eq!(out.iter().map(|n| n.id).collect::<Vec<_>>(), [4, 3]);
    }

    #[test]
    fn aumid_validation() {
        assert!(valid_aumid("Microsoft.WindowsTerminal_8wekyb3d8bbwe!App"));
        assert!(valid_aumid("Discord"));
        for bad in ["", "a b", r"..\x", "cmd&calc", "x\"y", "a/b"] {
            assert!(!valid_aumid(bad), "{bad}");
        }
        assert!(!valid_aumid(&"a".repeat(300)));
    }

    #[test]
    fn package_version_has_four_parts() {
        assert_eq!(package_version("0.7.0"), "0.7.0.0");
        assert_eq!(package_version("1.2.3-beta"), "1.2.3.0");
    }

    #[test]
    fn trim_text_never_splits_a_character() {
        let s = "😀".repeat(300);
        let t = trim_text(&s, 200);
        assert_eq!(t.chars().count(), 201); // 200 + "…"
        assert!(t.ends_with('…'));
        assert_eq!(trim_text("  hola  ", 200), "hola");
    }

    #[test]
    fn without_preview_the_body_is_dropped() {
        let n = item(1, 1);
        assert_eq!(for_frontend(n.clone(), false).body, "");
        assert_eq!(for_frontend(n, true).body, "b");
    }

    #[test]
    fn failed_read_keeps_the_seen_set_and_emits_nothing() {
        let it = |id: u32| NotifItem { id, app: "A".into(), aumid: "A".into(), title: "t".into(), body: "b".into(), at: id as i64 };
        let (seen, new) = poll_step(None, Some(vec![it(1)]));
        assert!(new.is_empty());
        let (seen, new) = poll_step(seen, None);
        assert!(new.is_empty());
        assert_eq!(seen, Some(HashSet::from([1])));
        let (_, new) = poll_step(seen, Some(vec![it(1), it(2)]));
        assert_eq!(new.iter().map(|n| n.id).collect::<Vec<_>>(), vec![2]);
    }
}

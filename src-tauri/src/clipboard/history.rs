//! Historial de portapapeles de texto: el más reciente arriba, sin repetidos.
use serde::{Deserialize, Serialize};

pub const MAX_ITEMS: usize = 50;
pub const MAX_CHARS: usize = 100_000;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClipItem {
    pub text: String,
    pub at: i64,
}

/// Añade `text` arriba. Devuelve false si se ignora (vacío, solo espacios o demasiado largo).
pub fn push(items: &mut Vec<ClipItem>, text: &str, at: i64) -> bool {
    if text.trim().is_empty() || text.chars().count() > MAX_CHARS {
        return false;
    }
    items.retain(|i| i.text != text);
    items.insert(0, ClipItem { text: text.to_string(), at });
    items.truncate(MAX_ITEMS);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ignora_vacio_espacios_y_textos_enormes() {
        let mut v = Vec::new();
        assert!(!push(&mut v, "", 1));
        assert!(!push(&mut v, "  \n\t ", 1));
        assert!(!push(&mut v, &"a".repeat(MAX_CHARS + 1), 1));
        assert!(v.is_empty());
    }

    #[test]
    fn repetido_sube_arriba_sin_duplicar() {
        let mut v = Vec::new();
        push(&mut v, "uno", 1);
        push(&mut v, "dos", 2);
        assert!(push(&mut v, "uno", 3));
        assert_eq!(v, vec![ClipItem { text: "uno".into(), at: 3 }, ClipItem { text: "dos".into(), at: 2 }]);
    }

    #[test]
    fn el_51_descarta_el_mas_viejo() {
        let mut v = Vec::new();
        for i in 0..=MAX_ITEMS as i64 {
            push(&mut v, &format!("t{i}"), i);
        }
        assert_eq!(v.len(), MAX_ITEMS);
        assert_eq!(v[0].text, "t50");
        assert_eq!(v.last().unwrap().text, "t1");
    }
}

/// Texto UTF-16 hasta el primer NUL, sin pasar del final del bloque (puede no tener NUL).
pub fn wide_until_nul(buf: &[u16]) -> String {
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..end])
}

#[cfg(test)]
mod wide_tests {
    use super::wide_until_nul;

    #[test]
    fn stops_at_nul_or_at_end_of_block() {
        let with_nul: Vec<u16> = "hola\0basura".encode_utf16().collect();
        assert_eq!(wide_until_nul(&with_nul), "hola");
        let without: Vec<u16> = "sin fin".encode_utf16().collect();
        assert_eq!(wide_until_nul(&without), "sin fin");
        assert_eq!(wide_until_nul(&[]), "");
    }
}

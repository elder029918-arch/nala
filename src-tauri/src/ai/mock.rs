//! Proveedor de prueba, sin red: sirve para probar el chat de punta a punta.
use std::time::Duration;

use super::provider::{AiError, AiProvider, ChatMsg};

pub struct MockProvider {
    pub delay: Duration,
}

impl Default for MockProvider {
    fn default() -> Self {
        Self { delay: Duration::from_millis(40) }
    }
}

/// Respuesta completa que daría el proveedor de prueba.
pub fn reply(msgs: &[ChatMsg]) -> String {
    let last = msgs.iter().rev().find(|m| m.role == "user").map(|m| m.content.as_str()).unwrap_or("");
    let translating = msgs.iter().any(|m| m.role == "system" && m.content.starts_with("Traduce"));
    if translating {
        format!("[{last}]")
    } else {
        format!("Soy la Nala de prueba. Me preguntaste: «{last}»")
    }
}

impl AiProvider for MockProvider {
    fn stream(&self, msgs: &[ChatMsg], _model: &str, on_delta: &mut dyn FnMut(&str) -> bool) -> Result<(), AiError> {
        let text = reply(msgs);
        // Palabra a palabra, conservando los espacios.
        let mut rest = text.as_str();
        while !rest.is_empty() {
            let cut = rest.char_indices().skip(1).find(|(_, c)| *c == ' ').map(|(i, _)| i).unwrap_or(rest.len());
            let (word, tail) = rest.split_at(cut);
            if !on_delta(word) {
                return Ok(());
            }
            rest = tail;
            if !self.delay.is_zero() {
                std::thread::sleep(self.delay);
            }
        }
        Ok(())
    }

    fn validate_key(&self) -> Result<(), AiError> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn user(text: &str) -> ChatMsg {
        ChatMsg { role: "user".into(), content: text.into() }
    }

    #[test]
    fn streams_word_by_word() {
        let p = MockProvider { delay: Duration::ZERO };
        let mut got = String::new();
        let mut parts = 0;
        p.stream(&[user("hola")], "m", &mut |d| {
            got.push_str(d);
            parts += 1;
            true
        })
        .unwrap();
        assert_eq!(got, "Soy la Nala de prueba. Me preguntaste: «hola»");
        assert!(parts > 3);
    }

    #[test]
    fn non_ascii_text_streams_without_panicking() {
        let p = MockProvider { delay: Duration::ZERO };
        let msgs = [ChatMsg { role: "system".into(), content: "Traduce".into() }, user("¿qué tal? ñandú")];
        let mut got = String::new();
        p.stream(&msgs, "m", &mut |d| {
            got.push_str(d);
            true
        })
        .unwrap();
        assert_eq!(got, "[¿qué tal? ñandú]");
    }

    #[test]
    fn stops_when_cancelled() {
        let p = MockProvider { delay: Duration::ZERO };
        let mut parts = 0;
        p.stream(&[user("hola")], "m", &mut |_| {
            parts += 1;
            parts < 2
        })
        .unwrap();
        assert_eq!(parts, 2);
    }

    #[test]
    fn translation_request_echoes_text_in_brackets() {
        let msgs = [
            ChatMsg { role: "system".into(), content: "Traduce al inglés. Responde solo con la traducción.".into() },
            user("buenos días"),
        ];
        assert_eq!(reply(&msgs), "[buenos días]");
    }
}

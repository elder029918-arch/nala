//! Lector de líneas SSE del formato compatible con OpenAI (lo usa groq.rs al hacer streaming).

#[derive(Debug, PartialEq)]
pub enum SseLine {
    /// Trozo de texto de la respuesta.
    Delta(String),
    /// `data: [DONE]`: fin de la respuesta.
    Done,
    /// Comentario, línea vacía, evento sin texto o JSON que no se entiende.
    Skip,
}

/// Interpreta una línea como `data: {"choices":[{"delta":{"content":"Hola"}}]}`.
pub fn parse_line(line: &str) -> SseLine {
    let Some(data) = line.trim().strip_prefix("data:") else { return SseLine::Skip };
    let data = data.trim();
    if data == "[DONE]" {
        return SseLine::Done;
    }
    let Ok(v) = serde_json::from_str::<serde_json::Value>(data) else { return SseLine::Skip };
    match v.pointer("/choices/0/delta/content").and_then(|c| c.as_str()) {
        Some(text) if !text.is_empty() => SseLine::Delta(text.to_string()),
        _ => SseLine::Skip,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn delta_with_content() {
        let l = r#"data: {"id":"x","choices":[{"index":0,"delta":{"content":"Hola"}}]}"#;
        assert_eq!(parse_line(l), SseLine::Delta("Hola".into()));
    }

    #[test]
    fn done_marker() {
        assert_eq!(parse_line("data: [DONE]"), SseLine::Done);
        assert_eq!(parse_line("data:[DONE]\r"), SseLine::Done);
    }

    #[test]
    fn skips_comments_empty_role_only_and_garbage() {
        assert_eq!(parse_line(": ping"), SseLine::Skip);
        assert_eq!(parse_line(""), SseLine::Skip);
        assert_eq!(parse_line(r#"data: {"choices":[{"delta":{"role":"assistant"}}]}"#), SseLine::Skip);
        assert_eq!(parse_line("data: {roto"), SseLine::Skip);
        assert_eq!(parse_line(r#"data: {"choices":[{"delta":{"content":""}}]}"#), SseLine::Skip);
    }
}

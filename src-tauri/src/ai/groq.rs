//! Proveedor Groq (API compatible con OpenAI).
//!
//! Todo lo que rodea a la API ya está hecho: la clave se guarda cifrada (key.rs), el modelo sale de
//! Ajustes, los errores se traducen a mensajes claros (provider.rs) y el notch muestra la respuesta
//! a trozos. Solo falta la petición HTTP, marcada abajo con `TODO(Elder)`.
use super::provider::{AiError, AiProvider, ChatMsg};
#[allow(unused_imports)]
use super::sse::{parse_line, SseLine};

pub const ENDPOINT: &str = "https://api.groq.com/openai/v1/chat/completions";
pub const DEFAULT_MODEL: &str = "llama-3.3-70b-versatile";
pub const MODELS: [&str; 4] = ["llama-3.3-70b-versatile", "llama-3.1-8b-instant", "openai/gpt-oss-120b", "openai/gpt-oss-20b"];

pub struct GroqProvider {
    /// Clave ya descifrada (nunca se escribe en logs).
    pub key: String,
}

impl AiProvider for GroqProvider {
    fn stream(&self, msgs: &[ChatMsg], model: &str, on_delta: &mut dyn FnMut(&str) -> bool) -> Result<(), AiError> {
        // TODO(Elder): haz aquí la petición en streaming a Groq.
        //
        // 1. POST a ENDPOINT con estas cabeceras:
        //      Authorization: Bearer {self.key}
        //      Content-Type: application/json
        //    y este cuerpo:
        //      { "model": model, "stream": true,
        //        "messages": [ { "role": "user", "content": "Hola" }, ... ] }
        //    (`msgs` ya viene en ese formato: serde_json::json!({ "model": model, "stream": true, "messages": msgs })).
        //
        // 2. La respuesta llega como texto SSE, una línea por evento:
        //      data: {"choices":[{"delta":{"content":"Ho"}}]}
        //      data: {"choices":[{"delta":{"content":"la"}}]}
        //      data: [DONE]
        //    Lee el cuerpo línea a línea (std::io::BufRead::lines sobre el lector) y pásalas por
        //    `parse_line`:
        //      SseLine::Delta(t) => if !on_delta(&t) { return Ok(()) }   // el usuario canceló
        //      SseLine::Done     => return Ok(()),
        //      SseLine::Skip     => {}
        //
        // 3. Errores: un código HTTP => Err(AiError::from_status(code)) (401/403 clave, 429 límite).
        //    Sin conexión (DNS, conexión rechazada) => Err(AiError::Offline).
        //    Un proxy o cortafuegos que corta TLS => Err(AiError::Blocked).
        //
        // Ejemplo con `ureq` 3 (ya es dependencia del proyecto):
        //      let resp = ureq::post(ENDPOINT)
        //          .header("Authorization", &format!("Bearer {}", self.key))
        //          .send_json(serde_json::json!({ "model": model, "stream": true, "messages": msgs }));
        //      ... resp.into_body().into_reader() ...
        let _ = (msgs, model, on_delta, &self.key);
        Err(AiError::NotImplemented)
    }

    fn validate_key(&self) -> Result<(), AiError> {
        // TODO(Elder): comprueba la clave con GET https://api.groq.com/openai/v1/models y la
        // cabecera Authorization. 200 => Ok(()); 401/403 => Err(AiError::InvalidKey).
        Err(AiError::NotImplemented)
    }
}

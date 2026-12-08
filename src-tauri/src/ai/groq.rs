//! Proveedor Groq (API compatible con OpenAI): chat en streaming y comprobación de la clave.
//! La clave nunca se escribe en logs ni vuelve al frontend.
use std::io::{BufRead, BufReader};
use std::time::Duration;

use super::provider::{AiError, AiProvider, ChatMsg};
use super::sse::{parse_line, SseLine};

pub const BASE: &str = "https://api.groq.com/openai/v1";
/// Los Llama 3.x se apagaron en Groq el 16/08/2026; gpt-oss es el reemplazo que recomienda Groq.
pub const DEFAULT_MODEL: &str = "openai/gpt-oss-120b";
pub const MODELS: [&str; 2] = ["openai/gpt-oss-120b", "openai/gpt-oss-20b"];
const USER_AGENT: &str = "Nala/0.9";

pub struct GroqProvider {
    /// Clave ya descifrada (nunca se escribe en logs).
    pub key: String,
    /// URL base de la API (otra en los tests).
    pub base: String,
}

impl GroqProvider {
    pub fn new(key: String) -> Self {
        GroqProvider { key, base: BASE.to_string() }
    }

    fn agent() -> ureq::Agent {
        ureq::Agent::config_builder().timeout_connect(Some(Duration::from_secs(10))).build().into()
    }
}

/// Error a partir de una respuesta HTTP fallida de Groq, leyendo su cuerpo JSON.
pub fn error_from_body(status: u16, body: &str) -> AiError {
    let v: serde_json::Value = serde_json::from_str(body).unwrap_or_default();
    let code = v["error"]["code"].as_str().unwrap_or("");
    if matches!(code, "model_decommissioned" | "model_not_found") {
        return AiError::Model;
    }
    AiError::from_status(status)
}

/// Traduce un error de ureq a uno que entienda el usuario.
pub fn map_err(e: ureq::Error) -> AiError {
    match e {
        ureq::Error::StatusCode(code) => AiError::from_status(code),
        ureq::Error::Io(_) | ureq::Error::ConnectionFailed | ureq::Error::HostNotFound | ureq::Error::Timeout(_) => AiError::Offline,
        ureq::Error::Tls(_) => AiError::Blocked,
        _ => AiError::Other,
    }
}

impl AiProvider for GroqProvider {
    fn stream(&self, msgs: &[ChatMsg], model: &str, on_delta: &mut dyn FnMut(&str) -> bool) -> Result<(), AiError> {
        let agent: ureq::Agent =
            ureq::Agent::config_builder().timeout_connect(Some(Duration::from_secs(10))).http_status_as_error(false).build().into();
        let resp = agent
            .post(&format!("{}/chat/completions", self.base))
            .header("Authorization", &format!("Bearer {}", self.key))
            .header("User-Agent", USER_AGENT)
            .send_json(serde_json::json!({ "model": model, "stream": true, "messages": msgs }))
            .map_err(map_err)?;
        let status = resp.status().as_u16();
        if !(200..300).contains(&status) {
            // El cuerpo explica el motivo (modelo retirado, etc.); no contiene la clave.
            let body = resp.into_body().with_config().limit(8192).read_to_string().unwrap_or_default();
            return Err(error_from_body(status, &body));
        }
        let reader = BufReader::new(resp.into_body().into_reader());
        for line in reader.lines() {
            let line = line.map_err(|_| AiError::Offline)?;
            match parse_line(&line) {
                SseLine::Delta(t) => {
                    if !on_delta(&t) {
                        return Ok(());
                    }
                }
                SseLine::Done => return Ok(()),
                SseLine::Skip => {}
            }
        }
        Ok(())
    }

    fn validate_key(&self) -> Result<(), AiError> {
        Self::agent()
            .get(&format!("{}/models", self.base))
            .header("Authorization", &format!("Bearer {}", self.key))
            .header("User-Agent", USER_AGENT)
            .call()
            .map(|_| ())
            .map_err(map_err)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retired_model_error_says_so() {
        let body = r#"{"error":{"message":"The model `llama-3.3-70b-versatile` has been decommissioned","type":"invalid_request_error","code":"model_decommissioned"}}"#;
        assert_eq!(error_from_body(400, body), AiError::Model);
        let body = r#"{"error":{"message":"The model `x` does not exist","code":"model_not_found"}}"#;
        assert_eq!(error_from_body(404, body), AiError::Model);
        assert_eq!(error_from_body(401, "{}"), AiError::InvalidKey);
        assert_eq!(error_from_body(429, "{}"), AiError::RateLimited);
        assert_eq!(error_from_body(500, "no json"), AiError::Other);
    }

    /// Servidor local de una sola respuesta; devuelve la URL base.
    fn serve(status: u16, body: &'static str) -> String {
        let server = tiny_http::Server::http("127.0.0.1:0").unwrap();
        let port = server.server_addr().to_ip().unwrap().port();
        std::thread::spawn(move || {
            if let Ok(req) = server.recv() {
                let _ = req.respond(tiny_http::Response::from_string(body).with_status_code(status));
            }
        });
        format!("http://127.0.0.1:{port}")
    }

    fn groq(base: String) -> GroqProvider {
        GroqProvider { key: "gsk_test".into(), base }
    }

    fn collect(p: &GroqProvider, stop_after: usize) -> (Result<(), AiError>, Vec<String>) {
        let mut got = Vec::new();
        let msgs = [ChatMsg { role: "user".into(), content: "Hola".into() }];
        let r = p.stream(&msgs, DEFAULT_MODEL, &mut |d| {
            got.push(d.to_string());
            got.len() < stop_after
        });
        (r, got)
    }

    const SSE: &str = "data: {\"choices\":[{\"delta\":{\"content\":\"Ho\"}}]}

data: {\"choices\":[{\"delta\":{\"content\":\"la\"}}]}

data: [DONE]

";

    #[test]
    fn streams_the_deltas() {
        let (r, got) = collect(&groq(serve(200, SSE)), 99);
        assert!(r.is_ok());
        assert_eq!(got, ["Ho", "la"]);
    }

    #[test]
    fn stops_when_the_user_cancels() {
        let (r, got) = collect(&groq(serve(200, SSE)), 1);
        assert!(r.is_ok());
        assert_eq!(got, ["Ho"]);
    }

    #[test]
    fn bad_key_and_rate_limit() {
        assert_eq!(collect(&groq(serve(401, "{}")), 9).0, Err(AiError::InvalidKey));
        assert_eq!(collect(&groq(serve(429, "{}")), 9).0, Err(AiError::RateLimited));
    }

    #[test]
    fn closed_port_is_offline() {
        let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
        assert_eq!(collect(&groq(format!("http://127.0.0.1:{port}")), 9).0, Err(AiError::Offline));
    }

    #[test]
    fn validate_key_ok_and_invalid() {
        assert_eq!(groq(serve(200, "{\"data\":[]}")).validate_key(), Ok(()));
        assert_eq!(groq(serve(401, "{}")).validate_key(), Err(AiError::InvalidKey));
    }
}

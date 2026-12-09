//! Transcripción con Groq Whisper. El audio va en memoria y no se guarda en ningún sitio.
use crate::ai::provider::AiError;

/// El modelo completo (no "turbo"): entiende mejor los acentos y las órdenes cortas.
pub const MODEL: &str = "whisper-large-v3";

/// Envía el WAV a `{base}/audio/transcriptions` y devuelve el texto. `prompt`: pistas de acento
/// y vocabulario para Whisper (vacío: sin pistas).
pub fn transcribe(base: &str, key: &str, wav: Vec<u8>, prompt: &str) -> Result<String, AiError> {
    const B: &str = "nala-voz-7f3a9c";
    let mut body = Vec::with_capacity(wav.len() + 512);
    let field = |body: &mut Vec<u8>, name: &str, value: &str| {
        body.extend_from_slice(
            format!("--{B}\r\nContent-Disposition: form-data; name=\"{name}\"\r\n\r\n{value}\r\n").as_bytes(),
        );
    };
    field(&mut body, "model", MODEL);
    field(&mut body, "language", "es");
    field(&mut body, "response_format", "json");
    if !prompt.is_empty() {
        field(&mut body, "prompt", prompt);
    }
    body.extend_from_slice(
        format!("--{B}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"voz.wav\"\r\nContent-Type: audio/wav\r\n\r\n")
            .as_bytes(),
    );
    body.extend_from_slice(&wav);
    body.extend_from_slice(format!("\r\n--{B}--\r\n").as_bytes());
    let agent: ureq::Agent =
        ureq::Agent::config_builder().timeout_global(Some(std::time::Duration::from_secs(30))).build().into();
    let mut resp = agent
        .post(&format!("{base}/audio/transcriptions"))
        .header("Authorization", &format!("Bearer {key}"))
        .header("User-Agent", "Nala/0.9")
        .header("Content-Type", &format!("multipart/form-data; boundary={B}"))
        .send(&body[..])
        .map_err(crate::ai::groq::map_err)?;
    let v: serde_json::Value = resp.body_mut().read_json().map_err(|_| AiError::Other)?;
    Ok(v["text"].as_str().unwrap_or("").trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn serve(status: u16, body: &'static str) -> String {
        let server = tiny_http::Server::http("127.0.0.1:0").unwrap();
        let port = server.server_addr().to_ip().unwrap().port();
        std::thread::spawn(move || {
            if let Ok(mut req) = server.recv() {
                let mut sink = Vec::new();
                let _ = req.as_reader().read_to_end(&mut sink);
                let sent = String::from_utf8_lossy(&sink);
                let ok = sent.contains(MODEL) && (!sent.contains("name=\"prompt\"") || sent.contains("costa caribe"));
                let (code, text) = if ok { (status, body) } else { (400, "sin modelo") };
                let _ = req.respond(tiny_http::Response::from_string(text).with_status_code(code));
            }
        });
        format!("http://127.0.0.1:{port}")
    }

    #[test]
    fn returns_the_text() {
        let base = serve(200, r#"{"text":" Abre Spotify "}"#);
        assert_eq!(transcribe(&base, "k", vec![1, 2, 3], "").unwrap(), "Abre Spotify");
    }

    #[test]
    fn bad_key() {
        assert_eq!(transcribe(&serve(401, "{}"), "k", vec![1], ""), Err(AiError::InvalidKey));
    }

    #[test]
    fn sends_the_accent_prompt() {
        let base = serve(200, r#"{"text":"pásala"}"#);
        assert_eq!(transcribe(&base, "k", vec![1], "Español de Colombia, costa caribe").unwrap(), "pásala");
    }
}

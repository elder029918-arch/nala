//! Contrato común de los proveedores de IA y sus errores.
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatMsg {
    /// "system" | "user" | "assistant"
    pub role: String,
    pub content: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AiError {
    Offline,
    RateLimited,
    InvalidKey,
    Blocked,
    NoKey,
    /// El modelo elegido ya no existe en Groq (Groq retira modelos con el tiempo).
    Model,
    Other,
}

impl AiError {
    /// Texto para el usuario.
    pub fn message(self) -> &'static str {
        match self {
            AiError::Offline => "Sin conexión a internet",
            AiError::RateLimited => "Has llegado al límite de Groq; prueba en un rato",
            AiError::InvalidKey => "La clave de Groq no es válida",
            AiError::Blocked => "La red bloqueó la conexión con Groq",
            AiError::NoKey => "Pega tu clave de Groq en Ajustes → Pregúntale a Nala",
            AiError::Model => "Ese modelo ya no está en Groq; elige otro en Ajustes → Pregúntale a Nala",
            AiError::Other => "Algo salió mal; inténtalo de nuevo",
        }
    }

    /// Error a partir de un código HTTP de la API (401/403 clave, 429 límite).
    pub fn from_status(status: u16) -> AiError {
        match status {
            401 | 403 => AiError::InvalidKey,
            429 => AiError::RateLimited,
            _ => AiError::Other,
        }
    }
}

/// Un proveedor entrega la respuesta a trozos llamando a `on_delta`; si `on_delta` devuelve
/// false, el usuario canceló y hay que parar.
pub trait AiProvider: Send + Sync {
    fn stream(&self, msgs: &[ChatMsg], model: &str, on_delta: &mut dyn FnMut(&str) -> bool) -> Result<(), AiError>;
    /// Comprueba la clave con una petición mínima.
    fn validate_key(&self) -> Result<(), AiError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn messages_are_the_spanish_texts() {
        assert_eq!(AiError::Offline.message(), "Sin conexión a internet");
        assert_eq!(AiError::RateLimited.message(), "Has llegado al límite de Groq; prueba en un rato");
        assert_eq!(AiError::InvalidKey.message(), "La clave de Groq no es válida");
        assert_eq!(AiError::Blocked.message(), "La red bloqueó la conexión con Groq");
        assert_eq!(AiError::NoKey.message(), "Pega tu clave de Groq en Ajustes → Pregúntale a Nala");
        assert_eq!(AiError::Other.message(), "Algo salió mal; inténtalo de nuevo");
    }

    #[test]
    fn http_status_mapping() {
        assert_eq!(AiError::from_status(401), AiError::InvalidKey);
        assert_eq!(AiError::from_status(403), AiError::InvalidKey);
        assert_eq!(AiError::from_status(429), AiError::RateLimited);
        assert_eq!(AiError::from_status(500), AiError::Other);
    }
}

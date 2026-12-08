//! Intérprete local de órdenes en español. Lo que no es una orden va al chat con Groq.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MediaAction {
    Toggle,
    Play,
    Pause,
    Next,
    Prev,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VolumeAction {
    Up,
    Down,
    Set(u8),
    Mute,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Intent {
    OpenApp(String),
    Media(MediaAction),
    Volume(VolumeAction),
    PlayMusic(String),
    Chat(String),
}

/// Minúsculas, sin tildes ni signos, espacios simples.
pub fn normalize(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.to_lowercase().chars() {
        let c = match c {
            'á' | 'à' | 'ä' => 'a',
            'é' | 'è' | 'ë' => 'e',
            'í' | 'ì' | 'ï' => 'i',
            'ó' | 'ò' | 'ö' => 'o',
            'ú' | 'ù' | 'ü' => 'u',
            c if c.is_alphanumeric() || c == ' ' || c == 'ñ' => c,
            _ => ' ',
        };
        out.push(c);
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn strip_any<'a>(s: &'a str, prefixes: &[&str]) -> Option<&'a str> {
    prefixes.iter().find_map(|p| s.strip_prefix(p))
}

pub fn parse_intent(text: &str) -> Intent {
    let chat = || Intent::Chat(text.trim().to_string());
    let full = normalize(text);
    let n = full.strip_prefix("oye nala ").unwrap_or(&full);
    let n = n.strip_prefix("nala ").unwrap_or(n);

    if n.contains("volumen") || matches!(n, "silencio" | "silencia" | "mute") {
        if let Some(num) = n.split(' ').find_map(|w| w.parse::<u32>().ok()) {
            return Intent::Volume(VolumeAction::Set(num.min(100) as u8));
        }
        if n.contains("maximo") || n.contains("tope") {
            return Intent::Volume(VolumeAction::Set(100));
        }
        if n.contains("minimo") {
            return Intent::Volume(VolumeAction::Set(0));
        }
        if n.starts_with("sube") || n.contains("mas volumen") || n.contains("mas alto") {
            return Intent::Volume(VolumeAction::Up);
        }
        if n.starts_with("baja") || n.contains("menos volumen") || n.contains("mas bajo") {
            return Intent::Volume(VolumeAction::Down);
        }
        if n.contains("silencio") || n.contains("silencia") || n.contains("mute") {
            return Intent::Volume(VolumeAction::Mute);
        }
        // Una frase de volumen que no entiendo nunca debe acabar buscando música.
        return chat();
    }
    match n {
        "pausa" | "pausar" | "para" | "para la musica" | "deten la musica" | "pausa la musica" | "stop" => {
            return Intent::Media(MediaAction::Pause)
        }
        "reanuda" | "reanudar" | "play" | "continua" | "sigue" | "reproduce" | "dale play" | "reanuda la musica" => {
            return Intent::Media(MediaAction::Play)
        }
        _ => {}
    }
    if n.starts_with("siguiente") || n.starts_with("salta") || n == "pasa la cancion" {
        return Intent::Media(MediaAction::Next);
    }
    if n.starts_with("anterior") || n == "cancion anterior" || n == "vuelve a la anterior" {
        return Intent::Media(MediaAction::Prev);
    }
    if let Some(rest) = strip_any(n, &["abre ", "abrir ", "lanza ", "ejecuta ", "inicia ", "abreme "]) {
        let rest = strip_any(rest, &["el ", "la ", "los ", "las "]).unwrap_or(rest);
        if !rest.is_empty() {
            return Intent::OpenApp(rest.to_string());
        }
    }
    if let Some(rest) = strip_any(n, &["pon ", "ponme ", "reproduce ", "toca "]) {
        let rest = strip_any(rest, &["musica de ", "algo de ", "la cancion ", "canciones de ", "musica "]).unwrap_or(rest);
        if !rest.is_empty() {
            return Intent::PlayMusic(rest.to_string());
        }
    }
    chat()
}

#[cfg(test)]
mod tests {
    use super::*;
    use Intent::*;

    #[test]
    fn open_apps() {
        assert_eq!(parse_intent("Abre Spotify"), OpenApp("spotify".into()));
        assert_eq!(parse_intent("abrir el bloc de notas"), OpenApp("bloc de notas".into()));
        assert_eq!(parse_intent("oye nala, lanza Discord."), OpenApp("discord".into()));
    }

    #[test]
    fn media() {
        assert_eq!(parse_intent("pausa"), Media(MediaAction::Pause));
        assert_eq!(parse_intent("para la música"), Media(MediaAction::Pause));
        assert_eq!(parse_intent("Reanuda"), Media(MediaAction::Play));
        assert_eq!(parse_intent("play"), Media(MediaAction::Play));
        assert_eq!(parse_intent("siguiente canción"), Media(MediaAction::Next));
        assert_eq!(parse_intent("anterior"), Media(MediaAction::Prev));
    }

    #[test]
    fn volume() {
        assert_eq!(parse_intent("sube el volumen"), Volume(VolumeAction::Up));
        assert_eq!(parse_intent("baja el volumen"), Volume(VolumeAction::Down));
        assert_eq!(parse_intent("volumen al 40"), Volume(VolumeAction::Set(40)));
        assert_eq!(parse_intent("pon el volumen al máximo"), Volume(VolumeAction::Set(100)));
        assert_eq!(parse_intent("pon el volumen a tope"), Volume(VolumeAction::Set(100)));
        assert_eq!(parse_intent("pon el volumen al mínimo"), Volume(VolumeAction::Set(0)));
        assert_eq!(parse_intent("pon el volumen más alto"), Volume(VolumeAction::Up));
        assert_eq!(parse_intent("pon el volumen más bajo"), Volume(VolumeAction::Down));
        assert!(!matches!(parse_intent("pon el volumen bonito"), PlayMusic(_)), "una frase de volumen nunca busca música");
        assert_eq!(parse_intent("volumen al 300 %"), Volume(VolumeAction::Set(100)));
        assert_eq!(parse_intent("silencio"), Volume(VolumeAction::Mute));
    }

    #[test]
    fn play_music() {
        assert_eq!(parse_intent("pon música de Bad Bunny"), PlayMusic("bad bunny".into()));
        assert_eq!(parse_intent("reproduce despacito"), PlayMusic("despacito".into()));
        assert_eq!(parse_intent("pon algo de jazz"), PlayMusic("jazz".into()));
    }

    #[test]
    fn everything_else_is_chat() {
        assert_eq!(parse_intent("¿Qué tiempo hace en Madrid?"), Chat("¿Qué tiempo hace en Madrid?".into()));
        assert_eq!(parse_intent("abre"), Chat("abre".into()));
    }
}

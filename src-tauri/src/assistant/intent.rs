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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Site {
    Google,
    YouTube,
    YouTubeMusic,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SystemAction {
    Lock,
    /// Apagar o reiniciar con 60 s de margen ("cancela el apagado" lo detiene).
    Shutdown,
    Restart,
    CancelShutdown,
    Screenshot,
    ShowDesktop,
    CloseWindow,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Intent {
    OpenApp(String),
    /// Cerrar las ventanas de una app (como pulsar su X).
    CloseApp(String),
    Media(MediaAction),
    Volume(VolumeAction),
    PlayMusic(String),
    Search { query: String, site: Site },
    System(SystemAction),
    /// Escribir este texto (tal cual se dijo) en la ventana activa.
    Type(String),
    Chat(String),
}

/// Formas de nombrar al equipo: "apaga el pc", "bloquea la computadora"...
const PC: [&str; 12] = [
    "el pc", "la pc", "pc", "el equipo", "el computador", "la computadora", "el ordenador", "la compu", "el portatil",
    "la laptop", "la pantalla", "la sesion",
];

/// El texto original después de las primeras `words` palabras (normalizadas) de la orden.
fn raw_after(text: &str, words: usize) -> String {
    let mut left = words;
    let mut rest = text.trim();
    while left > 0 {
        let Some((first, tail)) = rest.split_once(char::is_whitespace).or(Some((rest, ""))) else { break };
        if first.is_empty() {
            break;
        }
        if !normalize(first).is_empty() {
            left -= 1;
        }
        rest = tail.trim_start();
    }
    // Signos sueltos tras el prefijo ("teclea: hola").
    rest.trim_start_matches(|c: char| matches!(c, ',' | ':' | ';')).trim().to_string()
}

fn system_action(n: &str) -> Option<SystemAction> {
    use SystemAction::*;
    let on_pc = |rest: &str| PC.contains(&rest);
    if let Some(r) = strip_any(n, &["bloquea ", "bloquear "]) {
        if on_pc(r) {
            return Some(Lock);
        }
    }
    if let Some(r) = strip_any(n, &["apaga ", "apagar "]) {
        if on_pc(r) && r != "la pantalla" {
            return Some(Shutdown);
        }
    }
    if let Some(r) = strip_any(n, &["reinicia ", "reiniciar "]) {
        if on_pc(r) {
            return Some(Restart);
        }
    }
    if n.contains("cancela el apagado") || n.contains("cancela el reinicio") || n.contains("cancelar el apagado") || n.starts_with("no apagues") {
        return Some(CancelShutdown);
    }
    if n.contains("captura de pantalla") || n.starts_with("haz una captura") || n.starts_with("toma una captura") || n == "captura la pantalla" {
        return Some(Screenshot);
    }
    if matches!(n, "muestra el escritorio" | "minimiza todo" | "minimizar todo" | "ve al escritorio" | "ir al escritorio") {
        return Some(ShowDesktop);
    }
    if matches!(n, "cierra la ventana" | "cierra ventana" | "cierra esta ventana" | "cierra esto" | "cerrar ventana" | "cerrar la ventana") {
        return Some(CloseWindow);
    }
    None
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
    // Cómo se habla en la costa: "bájale", "pásala", "ábreme el wasap", "porfa"...
    let n = crate::voice::dialect::canonical(n);
    let n = n.as_str();
    // Palabras de "oye nala" y muletillas que se quitaron al principio (solo cuenta al teclear).
    let lead = full.split(' ').count().saturating_sub(n.split(' ').count());

    if let Some(a) = system_action(n) {
        return Intent::System(a);
    }
    if let Some(rest) = strip_any(n, &["cierra ", "cerrar ", "termina ", "sal de "]) {
        let rest = strip_any(rest, &["el ", "la ", "los ", "las ", "lo "]).unwrap_or(rest);
        if !rest.is_empty() {
            return Intent::CloseApp(rest.to_string());
        }
    }
    for prefix in ["teclea ", "escribe aqui ", "escribe esto "] {
        if n.starts_with(prefix) {
            let text = raw_after(text, lead + prefix.trim().split(' ').count());
            if !text.is_empty() {
                return Intent::Type(text);
            }
        }
    }
    if let Some(rest) = strip_any(n, &["busca en youtube music ", "buscar en youtube music "]) {
        return Intent::Search { query: rest.to_string(), site: Site::YouTubeMusic };
    }
    if let Some(rest) = strip_any(n, &["busca en youtube ", "buscar en youtube "]) {
        return Intent::Search { query: rest.to_string(), site: Site::YouTube };
    }
    if let Some(rest) = strip_any(n, &["busca en google ", "buscar en google ", "busca ", "buscar ", "buscame ", "googlea "]) {
        if let Some(q) = rest.strip_suffix(" en youtube music") {
            return Intent::Search { query: q.to_string(), site: Site::YouTubeMusic };
        }
        if let Some(q) = rest.strip_suffix(" en youtube") {
            return Intent::Search { query: q.to_string(), site: Site::YouTube };
        }
        let q = rest.strip_suffix(" en google").unwrap_or(rest);
        return Intent::Search { query: q.to_string(), site: Site::Google };
    }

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
        let ytm = rest.strip_prefix("en youtube music ").or_else(|| rest.strip_suffix(" en youtube music"));
        if let Some(q) = ytm.filter(|q| !q.is_empty()) {
            return Intent::Search { query: q.to_string(), site: Site::YouTubeMusic };
        }
        let yt = rest.strip_prefix("en youtube ").or_else(|| rest.strip_suffix(" en youtube"));
        if let Some(q) = yt.filter(|q| !q.is_empty()) {
            return Intent::Search { query: q.to_string(), site: Site::YouTube };
        }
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
    fn web_searches() {
        assert_eq!(parse_intent("busca recetas de arepas"), Search { query: "recetas de arepas".into(), site: Site::Google });
        assert_eq!(parse_intent("Busca gatos graciosos en YouTube"), Search { query: "gatos graciosos".into(), site: Site::YouTube });
        assert_eq!(parse_intent("busca en youtube tutoriales de rust"), Search { query: "tutoriales de rust".into(), site: Site::YouTube });
        assert_eq!(parse_intent("pon lofi en youtube"), Search { query: "lofi".into(), site: Site::YouTube });
        assert_eq!(parse_intent("googlea el clima"), Search { query: "el clima".into(), site: Site::Google });
    }

    #[test]
    fn system_actions() {
        assert_eq!(parse_intent("bloquea el pc"), System(SystemAction::Lock));
        assert_eq!(parse_intent("Bloquea la pantalla"), System(SystemAction::Lock));
        assert_eq!(parse_intent("apaga el computador"), System(SystemAction::Shutdown));
        assert_eq!(parse_intent("reinicia el equipo"), System(SystemAction::Restart));
        assert_eq!(parse_intent("cancela el apagado"), System(SystemAction::CancelShutdown));
        assert_eq!(parse_intent("haz una captura de pantalla"), System(SystemAction::Screenshot));
        assert_eq!(parse_intent("muestra el escritorio"), System(SystemAction::ShowDesktop));
        assert_eq!(parse_intent("minimiza todo"), System(SystemAction::ShowDesktop));
        assert_eq!(parse_intent("cierra la ventana"), System(SystemAction::CloseWindow));
        // "apaga" sin hablar del equipo no apaga nada.
        assert!(!matches!(parse_intent("apaga la luz"), System(_)));
    }

    #[test]
    fn typing_keeps_the_original_text() {
        assert_eq!(parse_intent("teclea Hola, ¿qué tal?"), Type("Hola, ¿qué tal?".into()));
        assert_eq!(parse_intent("Oye Nala, escribe aquí Nos vemos mañana."), Type("Nos vemos mañana.".into()));
        assert_eq!(parse_intent("teclea"), Chat("teclea".into()));
    }

    #[test]
    fn understands_the_costeno_way() {
        assert_eq!(parse_intent("Bájale al volumen"), Volume(VolumeAction::Down));
        assert_eq!(parse_intent("súbele, porfa"), Volume(VolumeAction::Up));
        assert_eq!(parse_intent("Pásala"), Media(MediaAction::Next));
        assert_eq!(parse_intent("eche, quítala"), Media(MediaAction::Pause));
        assert_eq!(parse_intent("Ábreme el wasap"), OpenApp("whatsapp".into()));
        assert_eq!(parse_intent("ey Nala, abra Spotify pues"), OpenApp("spotify".into()));
        assert_eq!(parse_intent("ponga champeta en yutub"), Search { query: "champeta".into(), site: Site::YouTube });
        assert_eq!(parse_intent("bloquee el computador"), System(SystemAction::Lock));
        assert_eq!(parse_intent("ey teclea Hola, porfa"), Type("Hola, porfa".into()));
    }

    #[test]
    fn closes_apps() {
        assert_eq!(parse_intent("cierra google chrome"), CloseApp("google chrome".into()));
        assert_eq!(parse_intent("Cierra el Spotify"), CloseApp("spotify".into()));
        assert_eq!(parse_intent("ciérrame el wasap porfa"), CloseApp("whatsapp".into()));
        assert_eq!(parse_intent("puedes cerrar la calculadora?"), CloseApp("calculadora".into()));
        assert_eq!(parse_intent("cierra la ventana"), System(SystemAction::CloseWindow));
        assert_eq!(parse_intent("cierra"), Chat("cierra".into()));
    }

    #[test]
    fn polite_requests_are_still_orders() {
        assert_eq!(parse_intent("¿Puedes abrir Spotify?"), OpenApp("spotify".into()));
        assert_eq!(parse_intent("me puedes poner música de Diomedes"), PlayMusic("diomedes".into()));
        assert_eq!(parse_intent("quiero que me pongas champeta en youtube"), Search { query: "champeta".into(), site: Site::YouTube });
        assert_eq!(parse_intent("quiero escuchar Binomio de Oro"), PlayMusic("binomio de oro".into()));
        assert_eq!(parse_intent("por favor sube el volumen"), Volume(VolumeAction::Up));
        assert_eq!(parse_intent("¿Puedes decirme qué hora es?"), Chat("¿Puedes decirme qué hora es?".into()));
    }

    #[test]
    fn youtube_music() {
        let ytm = |q: &str| Search { query: q.into(), site: Site::YouTubeMusic };
        assert_eq!(parse_intent("Puedes poner en Youtube Music, Estás aquí, de Silvestre Dangond"), ytm("estas aqui de silvestre dangond"));
        assert_eq!(parse_intent("pon La gota fría en YouTube Music"), ytm("la gota fria"));
        assert_eq!(parse_intent("busca vallenato en youtube music"), ytm("vallenato"));
        assert_eq!(parse_intent("pon en youtube lofi"), Search { query: "lofi".into(), site: Site::YouTube });
    }

    #[test]
    fn everything_else_is_chat() {
        assert_eq!(parse_intent("¿Qué tiempo hace en Madrid?"), Chat("¿Qué tiempo hace en Madrid?".into()));
        assert_eq!(parse_intent("abre"), Chat("abre".into()));
    }
}

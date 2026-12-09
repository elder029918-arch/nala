//! Español de la costa caribe colombiana: cómo habla el usuario y cómo ayudar a Whisper.
//! Todo es texto en memoria: nada se escribe a disco salvo las correcciones que el usuario guarda.
use crate::settings::VoiceFix;

/// Whisper admite unas 224 fichas de pista: ~800 caracteres.
pub const MAX_PROMPT: usize = 800;

/// Muletillas al principio de una orden.
/// Las largas antes que las cortas que empiezan igual ("me puedes" antes que "me").
const LEAD: [&str; 22] = [
    "oye nala ", "ey ", "ei ", "oe ", "oye ", "eche ", "echa ", "aja ", "bueno ", "nala ", "por favor ", "porfa ",
    "me puedes ", "me podrias ", "puedes ", "podrias ", "quiero que ", "necesito que ", "hazme el favor de ",
    "hazme el favor y ", "quiero ", "me ",
];
/// Muletillas al final de una orden.
const TAIL: [&str; 11] =
    [" porfa", " porfis", " por favor", " pues", " ya", " mija", " mijo", " parce", " mi llave", " compa", " nala"];

/// Frases completas de la costa para la música.
const PHRASES: [(&str, &str); 22] = [
    ("pasala", "siguiente"),
    ("pasa esa", "siguiente"),
    ("pa la siguiente", "siguiente"),
    ("pa la otra", "siguiente"),
    ("la otra", "siguiente"),
    ("cambiala", "siguiente"),
    ("cambia esa", "siguiente"),
    ("la que sigue", "siguiente"),
    ("quitala", "pausa"),
    ("quita la musica", "pausa"),
    ("parala", "pausa"),
    ("paralo", "pausa"),
    ("para eso", "pausa"),
    ("dale", "play"),
    ("dale play", "play"),
    ("metele play", "play"),
    ("ponla", "play"),
    ("devuelvela", "anterior"),
    ("la de antes", "anterior"),
    ("echala pa tras", "anterior"),
    ("mas duro", "sube el volumen"),
    ("ponlo mas duro", "sube el volumen"),
];

/// Volumen dicho a la costeña: "súbele", "bájale un poquito", "más pasito".
const UP: [&str; 5] = ["subele", "subale", "suba", "metele", "subile"];
const DOWN: [&str; 4] = ["bajale", "bajele", "baje", "bajile"];
const VOLUME_REST: [&str; 9] =
    ["", "un poquito", "un poco", "al volumen", "el volumen", "volumen", "mas", "al volumen un poquito", "un poquito al volumen"];
const SOFTER: [&str; 4] = ["mas pasito", "mas bajito", "mas suave", "mas despacio"];

/// Primera palabra: clíticos y formas de usted → la forma que conoce el intérprete.
const VERBS: [(&str, &str); 35] = [
    ("abrir", "abre"),
    ("abras", "abre"),
    ("poner", "pon"),
    ("pongas", "pon"),
    ("escuchar", "pon"),
    ("oir", "pon"),
    ("cerrar", "cierra"),
    ("cierres", "cierra"),
    ("buscar", "busca"),
    ("busques", "busca"),
    ("reproducir", "reproduce"),
    ("bloquear", "bloquea"),
    ("pausar", "pausa"),
    ("abreme", "abre"),
    ("abrime", "abre"),
    ("abra", "abre"),
    ("abrame", "abre"),
    ("ponme", "pon"),
    ("ponga", "pon"),
    ("pongame", "pon"),
    ("ponle", "pon"),
    ("busque", "busca"),
    ("busqueme", "busca"),
    ("bloquee", "bloquea"),
    ("bloqueame", "bloquea"),
    ("apague", "apaga"),
    ("reinicie", "reinicia"),
    ("cierre", "cierra"),
    ("cierrame", "cierra"),
    ("muestreme", "muestra"),
    ("muestrame", "muestra"),
    ("pause", "pausa"),
    ("pausala", "pausa"),
    ("reproduzca", "reproduce"),
    ("baje", "baja"),
];

/// Nombres de apps como suelen salir mal oídos.
const ALIASES: [(&str, &str); 18] = [
    ("wasap", "whatsapp"),
    ("guasap", "whatsapp"),
    ("wasa", "whatsapp"),
    ("whasap", "whatsapp"),
    ("wassap", "whatsapp"),
    ("espotifai", "spotify"),
    ("espotify", "spotify"),
    ("spoti", "spotify"),
    ("yutub", "youtube"),
    ("yutu", "youtube"),
    ("youtub", "youtube"),
    ("feisbuk", "facebook"),
    ("instagran", "instagram"),
    ("netflis", "netflix"),
    ("neflis", "netflix"),
    ("gugle", "google"),
    ("gugul", "google"),
    ("tik tok", "tiktok"),
];

/// Lleva una orden normalizada (minúsculas, sin tildes) a la forma que entiende el intérprete.
pub fn canonical(n: &str) -> String {
    let mut s = n.trim().to_string();
    while let Some(rest) = LEAD.iter().find_map(|p| s.strip_prefix(p)) {
        s = rest.to_string();
    }
    // Lo que se va a teclear se queda tal cual.
    if s.starts_with("teclea ") || s.starts_with("escribe ") {
        return s;
    }
    while let Some(rest) = TAIL.iter().find_map(|t| s.strip_suffix(t)) {
        s = rest.to_string();
    }
    if let Some((_, to)) = PHRASES.iter().find(|(from, _)| *from == s) {
        return to.to_string();
    }
    if SOFTER.contains(&s.as_str()) {
        return "baja el volumen".into();
    }
    let (first, rest) = s.split_once(' ').unwrap_or((s.as_str(), ""));
    if VOLUME_REST.contains(&rest) {
        if UP.contains(&first) {
            return "sube el volumen".into();
        }
        if DOWN.contains(&first) {
            return "baja el volumen".into();
        }
    }
    let verb = VERBS.iter().find(|(from, _)| *from == first).map(|(_, to)| *to).unwrap_or(first);
    let mut rest = rest.to_string();
    for (from, to) in ALIASES {
        rest = replace_words(&rest, from, to);
    }
    if verb == "abre" || verb == "cierra" {
        if let Some(r) = ["el ", "la ", "los ", "las ", "lo "].iter().find_map(|a| rest.strip_prefix(a)) {
            rest = r.to_string();
        }
    }
    if rest.is_empty() { verb.to_string() } else { format!("{verb} {rest}") }
}

/// Reemplaza `from` (una o varias palabras) por `to` solo como palabras completas.
fn replace_words(text: &str, from: &str, to: &str) -> String {
    let words: Vec<&str> = text.split(' ').collect();
    let pat: Vec<&str> = from.split(' ').collect();
    let mut out: Vec<&str> = Vec::with_capacity(words.len());
    let mut i = 0;
    while i < words.len() {
        if words.len() - i >= pat.len() && words[i..i + pat.len()] == pat[..] {
            out.push(to);
            i += pat.len();
        } else {
            out.push(words[i]);
            i += 1;
        }
    }
    out.join(" ")
}

/// Texto de pistas para Whisper: acento, palabras del usuario, correcciones y apps.
pub fn whisper_prompt(words: &[String], fixes: &[VoiceFix], apps: &[String]) -> String {
    let mut out = String::from(
        "Español de Colombia, costa caribe (Barranquilla, Cartagena, Santa Marta). \
         Órdenes a Nala, asistente del computador: ábreme Spotify, ponme música de Diomedes, \
         bájale al volumen, súbele, pásala, dale play, abre WhatsApp, busca champeta en YouTube.",
    );
    let mut seen: Vec<String> = Vec::new();
    let names = words.iter().chain(fixes.iter().map(|f| &f.meant)).chain(apps.iter());
    for name in names {
        let name = name.trim();
        let key = name.to_lowercase();
        if name.is_empty() || seen.contains(&key) {
            continue;
        }
        let sep = if seen.is_empty() { " Palabras: " } else { ", " };
        if out.chars().count() + sep.chars().count() + name.chars().count() > MAX_PROMPT {
            break;
        }
        out.push_str(sep);
        out.push_str(name);
        seen.push(key);
    }
    out
}

/// Aplica las correcciones guardadas («oído» → «quería decir») por palabras completas.
pub fn apply_fixes(text: &str, fixes: &[VoiceFix]) -> String {
    use crate::assistant::intent::normalize;
    if fixes.is_empty() {
        return text.to_string();
    }
    let tokens: Vec<&str> = text.split_whitespace().collect();
    let norm: Vec<String> = tokens.iter().map(|t| normalize(t)).collect();
    // Las correcciones más largas primero: "es pote fai" antes que "fai".
    let mut pats: Vec<(Vec<String>, &str)> = fixes
        .iter()
        .map(|f| (normalize(&f.heard).split(' ').map(String::from).collect::<Vec<_>>(), f.meant.as_str()))
        .filter(|(p, _)| !p.is_empty() && !p[0].is_empty())
        .collect();
    pats.sort_by_key(|(p, _)| std::cmp::Reverse(p.len()));
    let mut out: Vec<String> = Vec::with_capacity(tokens.len());
    let mut i = 0;
    'next: while i < tokens.len() {
        for (pat, meant) in &pats {
            if tokens.len() - i >= pat.len() && norm[i..i + pat.len()] == pat[..] {
                out.push(meant.to_string());
                i += pat.len();
                continue 'next;
            }
        }
        out.push(tokens[i].to_string());
        i += 1;
    }
    out.join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fix(h: &str, m: &str) -> VoiceFix {
        VoiceFix { heard: h.into(), meant: m.into() }
    }

    #[test]
    fn strips_costeno_fillers() {
        assert_eq!(canonical("ey abre spotify porfa"), "abre spotify");
        assert_eq!(canonical("eche nala pausa la musica pues"), "pausa la musica");
        assert_eq!(canonical("aja ponme musica de diomedes por favor"), "pon musica de diomedes");
    }

    #[test]
    fn clitics_and_usted_forms() {
        assert_eq!(canonical("bajale al volumen"), "baja el volumen");
        assert_eq!(canonical("bajale"), "baja el volumen");
        assert_eq!(canonical("subele un poquito"), "sube el volumen");
        assert_eq!(canonical("abreme el wasap"), "abre whatsapp");
        assert_eq!(canonical("abra espotifai"), "abre spotify");
        assert_eq!(canonical("ponga champeta en yutub"), "pon champeta en youtube");
        assert_eq!(canonical("busque el clima en barranquilla"), "busca el clima en barranquilla");
        assert_eq!(canonical("bloquee el computador"), "bloquea el computador");
        assert_eq!(canonical("abre lo documento"), "abre documento");
    }

    #[test]
    fn music_slang() {
        assert_eq!(canonical("pasala"), "siguiente");
        assert_eq!(canonical("pa la siguiente"), "siguiente");
        assert_eq!(canonical("cambiala"), "siguiente");
        assert_eq!(canonical("quitala"), "pausa");
        assert_eq!(canonical("dale"), "play");
        assert_eq!(canonical("metele play"), "play");
        assert_eq!(canonical("devuelvela"), "anterior");
        assert_eq!(canonical("mas duro"), "sube el volumen");
        assert_eq!(canonical("mas pasito"), "baja el volumen");
    }

    #[test]
    fn leaves_other_text_alone() {
        assert_eq!(canonical("que tiempo hace en cartagena"), "que tiempo hace en cartagena");
        assert_eq!(canonical("teclea hola mi llave"), "teclea hola mi llave");
        assert_eq!(canonical("dale like al video"), "dale like al video");
    }

    #[test]
    fn fixes_replace_whole_words_only() {
        let f = [fix("es pote fai", "Spotify"), fix("guasa", "WhatsApp")];
        assert_eq!(apply_fixes("Abre es pote fai", &f), "Abre Spotify");
        assert_eq!(apply_fixes("abre GUASA, porfa", &f), "abre WhatsApp porfa");
        assert_eq!(apply_fixes("guasabara", &f), "guasabara");
        assert_eq!(apply_fixes("pausa", &[]), "pausa");
    }

    #[test]
    fn prompt_mentions_accent_words_and_is_capped() {
        let p = whisper_prompt(&["Diomedes".into()], &[fix("guasa", "WhatsApp")], &["Spotify".into()]);
        assert!(p.contains("Colombia"));
        assert!(p.contains("Diomedes") && p.contains("WhatsApp") && p.contains("Spotify"));
        let many: Vec<String> = (0..500).map(|i| format!("palabra{i}")).collect();
        assert!(whisper_prompt(&many, &[], &many).chars().count() <= MAX_PROMPT);
    }
}

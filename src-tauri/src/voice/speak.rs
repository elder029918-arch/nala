//! Nala habla: lee en voz alta sus respuestas con las voces de Windows (sin internet).
//! El texto solo vive en memoria mientras se dice; nada se guarda.

/// Lo que se lee de una respuesta larga (el resto queda escrito en el chat).
pub const MAX_SPEECH: usize = 450;

/// Prepara una respuesta para decirla: sin Markdown, enlaces, emojis ni símbolos que la voz
/// leería raro, y cortada en una frase completa si es larga.
pub fn for_speech(text: &str) -> String {
    let mut out = String::new();
    let mut in_code = false;
    for line in text.lines() {
        let l = line.trim();
        if l.starts_with("```") {
            in_code = !in_code;
            continue;
        }
        if in_code || l.is_empty() {
            continue;
        }
        let l = l.trim_start_matches(['#', '>', ' ']);
        let l = strip_list_marker(l);
        if !out.is_empty() {
            out.push_str(if out.ends_with(['.', '!', '?', ':', ';']) { " " } else { ". " });
        }
        out.push_str(&links_to_text(l));
    }
    let mut s = String::with_capacity(out.len());
    for c in out.chars() {
        match c {
            '*' | '_' | '`' | '«' | '»' | '"' | '|' | '~' => {}
            '%' => s.push_str(" por ciento"),
            // Emojis, flechas y marcas como ✓: la voz diría su nombre.
            c if (c as u32) >= 0x2190 && !c.is_alphanumeric() => {}
            c => s.push(c),
        }
    }
    let s = s.replace(" s.", " segundos.").replace(" s ", " segundos ");
    let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    cap(&s)
}

fn strip_list_marker(l: &str) -> &str {
    if let Some(r) = l.strip_prefix("- ").or_else(|| l.strip_prefix("* ")).or_else(|| l.strip_prefix("• ")) {
        return r;
    }
    let digits = l.chars().take_while(|c| c.is_ascii_digit()).count();
    if digits > 0 && digits < 3 {
        if let Some(r) = l[digits..].strip_prefix(". ").or_else(|| l[digits..].strip_prefix(") ")) {
            return r;
        }
    }
    l
}

/// `[texto](url)` → texto; una URL suelta → "el enlace".
fn links_to_text(l: &str) -> String {
    let mut out = String::new();
    let mut rest = l;
    while let Some(i) = rest.find('[') {
        let after = &rest[i + 1..];
        match after.find("](").and_then(|j| after[j + 2..].find(')').map(|k| (j, j + 2 + k))) {
            Some((j, end)) => {
                out.push_str(&rest[..i]);
                out.push_str(&after[..j]);
                rest = &after[end + 1..];
            }
            None => break,
        }
    }
    out.push_str(rest);
    out.split(' ')
        .map(|w| if w.starts_with("http://") || w.starts_with("https://") || w.starts_with("www.") { "el enlace" } else { w })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Corta en la última frase completa que quepa en `MAX_SPEECH`.
fn cap(s: &str) -> String {
    if s.chars().count() <= MAX_SPEECH {
        return s.to_string();
    }
    let head: String = s.chars().take(MAX_SPEECH).collect();
    match head.rfind(['.', '!', '?']) {
        Some(i) if i > MAX_SPEECH / 3 => head[..=i].to_string(),
        _ => format!("{}…", head.rsplit_once(' ').map_or(head.as_str(), |(a, _)| a)),
    }
}

/// Voz para hablar: el español de Colombia o latino antes que el de España; voz femenina
/// si hay. `voices`: (idioma BCP-47, es femenina).
pub fn pick_voice(voices: &[(String, bool)]) -> Option<usize> {
    let tags: Vec<String> = voices.iter().map(|(l, _)| l.clone()).collect();
    let lang = super::offline::pick_spanish(&tags)?.to_lowercase();
    let same = |i: &usize| voices[*i].0.to_lowercase() == lang;
    (0..voices.len()).filter(same).find(|i| voices[*i].1).or_else(|| (0..voices.len()).find(same))
}

/// Dice `text` (cortando lo que estuviera diciendo).
pub fn say(text: &str) {
    let t = for_speech(text);
    if !t.is_empty() {
        send(Some(t));
    }
}

/// Se calla (al empezar a grabar, por ejemplo).
pub fn hush() {
    send(None);
}

#[cfg(windows)]
fn send(msg: Option<String>) {
    use std::sync::mpsc::{channel, Sender};
    use std::sync::{Mutex, OnceLock};
    static TX: OnceLock<Mutex<Sender<Option<String>>>> = OnceLock::new();
    let tx = TX.get_or_init(|| {
        let (tx, rx) = channel();
        std::thread::spawn(move || win::run(rx));
        Mutex::new(tx)
    });
    let _ = tx.lock().unwrap_or_else(|e| e.into_inner()).send(msg);
}

#[cfg(not(windows))]
fn send(_msg: Option<String>) {}

#[cfg(windows)]
mod win {
    use std::sync::mpsc::Receiver;
    use windows::core::{Interface, HSTRING};
    use windows::Media::Core::MediaSource;
    use windows::Media::Playback::{IMediaPlaybackSource, MediaPlayer};
    use windows::Media::SpeechSynthesis::{SpeechSynthesizer, VoiceGender};

    fn synth() -> windows::core::Result<SpeechSynthesizer> {
        let s = SpeechSynthesizer::new()?;
        let all = SpeechSynthesizer::AllVoices()?;
        let mut voices = Vec::new();
        for i in 0..all.Size()? {
            let v = all.GetAt(i)?;
            voices.push((v.Language()?.to_string(), v.Gender()? == VoiceGender::Female));
        }
        if let Some(i) = super::pick_voice(&voices) {
            s.SetVoice(&all.GetAt(i as u32)?)?;
        }
        Ok(s)
    }

    fn play(s: &SpeechSynthesizer, player: &MediaPlayer, text: &str) -> windows::core::Result<()> {
        let stream = s.SynthesizeTextToStreamAsync(&HSTRING::from(text))?.join()?;
        let src = MediaSource::CreateFromStream(&stream, &stream.ContentType()?)?;
        player.SetSource(&src.cast::<IMediaPlaybackSource>()?)?;
        player.Play()
    }

    /// Hilo de la voz: dueño del sintetizador y del reproductor, que deben seguir vivos mientras suena.
    pub fn run(rx: Receiver<Option<String>>) {
        unsafe {
            let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_MULTITHREADED);
        }
        let (Ok(s), Ok(player)) = (synth(), MediaPlayer::new()) else { return };
        while let Ok(msg) = rx.recv() {
            let _ = player.Pause();
            if let Some(text) = msg {
                let _ = play(&s, &player, &text);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn speech_drops_markdown_links_and_emojis() {
        assert_eq!(for_speech("**¡Claro!** Abriendo `Spotify` 🎵"), "¡Claro! Abriendo Spotify");
        assert_eq!(for_speech("## Pasos\n1. Abre [YouTube Music](https://music.youtube.com)\n- Busca la canción"), "Pasos. Abre YouTube Music. Busca la canción");
        assert_eq!(for_speech("Mira https://example.com ahí"), "Mira el enlace ahí");
        assert_eq!(for_speech("Volumen al 40 %"), "Volumen al 40 por ciento");
        assert_eq!(for_speech("✓ Buscando «vallenato»"), "Buscando vallenato");
        assert_eq!(for_speech("Código:\n```\nlet x = 1;\n```\nListo."), "Código: Listo.");
    }

    #[test]
    fn long_answers_are_cut_at_a_sentence() {
        let long = "Esta es una frase de prueba bastante larga. ".repeat(20);
        let s = for_speech(&long);
        assert!(s.chars().count() <= MAX_SPEECH);
        assert!(s.ends_with('.'));
    }

    #[test]
    fn prefers_latin_american_female_voice() {
        let v = |l: &str, f: bool| (l.to_string(), f);
        assert_eq!(pick_voice(&[v("es-ES", true), v("es-MX", false), v("es-MX", true)]), Some(2));
        assert_eq!(pick_voice(&[v("en-US", true), v("es-ES", false), v("es-ES", true)]), Some(2));
        assert_eq!(pick_voice(&[v("es-ES", false)]), Some(0));
        assert_eq!(pick_voice(&[v("en-US", true)]), None);
    }
}

#[cfg(all(test, windows))]
mod real {
    #[test]
    #[ignore = "usa las voces reales de Windows"]
    fn real_synthesis_produces_audio() {
        use windows::core::HSTRING;
        use windows::Media::SpeechSynthesis::SpeechSynthesizer;
        let all = SpeechSynthesizer::AllVoices().unwrap();
        let mut voices = Vec::new();
        for i in 0..all.Size().unwrap() {
            let v = all.GetAt(i).unwrap();
            voices.push((v.Language().unwrap().to_string(), v.Gender().unwrap() == windows::Media::SpeechSynthesis::VoiceGender::Female));
        }
        let i = super::pick_voice(&voices).unwrap();
        let s = SpeechSynthesizer::new().unwrap();
        s.SetVoice(&all.GetAt(i as u32).unwrap()).unwrap();
        println!("voz: {}", all.GetAt(i as u32).unwrap().DisplayName().unwrap());
        let st = s.SynthesizeTextToStreamAsync(&HSTRING::from("Hola, soy Nala")).unwrap().join().unwrap();
        println!("bytes: {}", st.Size().unwrap());
        assert!(st.Size().unwrap() > 1000);
    }
}

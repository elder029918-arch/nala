//! Letras sincronizadas desde LRCLIB, con caché en disco y resultados negativos en memoria.

use serde::Deserialize;
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct LrclibItem {
    pub synced_lyrics: Option<String>,
    pub duration: Option<f64>,
}

/// Tolerancia de duración al elegir entre resultados de búsqueda.
const DURATION_TOLERANCE_MS: f64 = 3_000.0;
/// Tras un fallo de red no se vuelve a intentar la misma canción antes de esto.
const RETRY_AFTER: Duration = Duration::from_secs(60);
const API: &str = "https://lrclib.net/api";
const USER_AGENT: &str = "Nala/0.6";

/// Clave de caché: FNV-1a 64 de `artista|título|segundos` en minúsculas.
pub fn cache_key(artist: &str, title: &str, duration_ms: u64) -> String {
    let secs = (duration_ms + 500) / 1000;
    let text = format!("{}|{}|{}", artist.trim().to_lowercase(), title.trim().to_lowercase(), secs);
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in text.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{h:016x}")
}

/// La letra sincronizada del resultado con duración más cercana (±3 s; sin duración, la primera).
pub fn pick_synced(items: &[LrclibItem], duration_ms: u64) -> Option<String> {
    let target = duration_ms as f64;
    items
        .iter()
        .filter(|i| i.synced_lyrics.as_deref().is_some_and(|t| !t.trim().is_empty()))
        .map(|i| (i, i.duration.map(|d| (d * 1000.0 - target).abs()).unwrap_or(0.0)))
        .filter(|(_, diff)| duration_ms == 0 || *diff <= DURATION_TOLERANCE_MS)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .and_then(|(i, _)| i.synced_lyrics.clone())
}

/// Caché: letras encontradas en disco; "no hay letra" en memoria para toda la sesión;
/// fallos de red en memoria durante `RETRY_AFTER`.
pub struct LyricsCache {
    dir: PathBuf,
    missing: Mutex<HashMap<String, Option<Instant>>>,
}

impl LyricsCache {
    pub fn new(dir: PathBuf) -> Self {
        Self { dir, missing: Mutex::new(HashMap::new()) }
    }

    /// `fetch` devuelve `Ok(Some)` con letra, `Ok(None)` si no existe y `Err` si falló la red.
    pub fn get_or_fetch(&self, key: &str, fetch: impl FnOnce() -> Result<Option<String>, ()>) -> Option<String> {
        let file = self.dir.join(format!("{key}.lrc"));
        if let Ok(text) = fs::read_to_string(&file) {
            return Some(text);
        }
        if let Some(entry) = self.missing.lock().unwrap().get(key) {
            match entry {
                None => return None,
                Some(at) if at.elapsed() < RETRY_AFTER => return None,
                Some(_) => {}
            }
        }
        match fetch() {
            Ok(Some(text)) => {
                let _ = fs::create_dir_all(&self.dir);
                let _ = fs::write(&file, &text);
                self.missing.lock().unwrap().remove(key);
                Some(text)
            }
            Ok(None) => {
                self.missing.lock().unwrap().insert(key.into(), None);
                None
            }
            Err(()) => {
                self.missing.lock().unwrap().insert(key.into(), Some(Instant::now()));
                None
            }
        }
    }
}

fn agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(6)))
        .http_status_as_error(false)
        .build()
        .into()
}

/// Pide a LRCLIB: primero `/get` exacto y, si no hay letra sincronizada, `/search`.
fn fetch_remote(title: &str, artist: &str, album: &str, duration_ms: u64) -> Result<Option<String>, ()> {
    let agent = agent();
    let secs = ((duration_ms + 500) / 1000).to_string();
    let mut req = agent
        .get(format!("{API}/get"))
        .header("User-Agent", USER_AGENT)
        .query("track_name", title)
        .query("artist_name", artist);
    if !album.is_empty() {
        req = req.query("album_name", album);
    }
    if duration_ms > 0 {
        req = req.query("duration", &secs);
    }
    let mut resp = req.call().map_err(|_| ())?;
    match resp.status().as_u16() {
        200 => {
            let item: LrclibItem = resp.body_mut().read_json().map_err(|_| ())?;
            if let Some(t) = pick_synced(std::slice::from_ref(&item), 0) {
                return Ok(Some(t));
            }
        }
        404 => {}
        _ => return Err(()),
    }
    let mut resp = agent
        .get(format!("{API}/search"))
        .header("User-Agent", USER_AGENT)
        .query("track_name", title)
        .query("artist_name", artist)
        .call()
        .map_err(|_| ())?;
    if resp.status().as_u16() != 200 {
        return Err(());
    }
    let items: Vec<LrclibItem> = resp.body_mut().read_json().map_err(|_| ())?;
    Ok(pick_synced(&items, duration_ms))
}

/// Estado gestionado por Tauri.
pub struct LyricsState(pub std::sync::Arc<LyricsCache>);

/// Letra LRC sincronizada de la canción, o `None`. Corre fuera del hilo principal.
#[tauri::command]
pub async fn fetch_lyrics(
    state: tauri::State<'_, LyricsState>,
    title: String,
    artist: String,
    album: String,
    duration_ms: u64,
) -> Result<Option<String>, ()> {
    if title.trim().is_empty() {
        return Ok(None);
    }
    let key = cache_key(&artist, &title, duration_ms);
    let cache = state.0.clone();
    tauri::async_runtime::spawn_blocking(move || {
        cache.get_or_fetch(&key, || fetch_remote(&title, &artist, &album, duration_ms))
    })
    .await
    .map_err(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use tempfile::tempdir;

    fn item(synced: Option<&str>, dur: f64) -> LrclibItem {
        LrclibItem { synced_lyrics: synced.map(String::from), duration: Some(dur) }
    }

    #[test]
    fn cache_key_stable() {
        let a = cache_key("Artista", "Canción", 200_400);
        assert_eq!(a, cache_key("artista", "CANCIÓN", 199_600));
        assert_ne!(a, cache_key("Artista", "Otra", 200_400));
        assert!(a.chars().all(|c| c.is_ascii_hexdigit()));
    }

    #[test]
    fn plain_lyrics_ignored() {
        assert_eq!(pick_synced(&[item(None, 200.0), item(Some("  "), 200.0)], 200_000), None);
    }

    #[test]
    fn picks_closest_duration() {
        let items = [item(Some("[00:01.00]lejos"), 210.0), item(Some("[00:01.00]cerca"), 201.0)];
        assert_eq!(pick_synced(&items, 200_000).as_deref(), Some("[00:01.00]cerca"));
        assert_eq!(pick_synced(&[item(Some("x"), 250.0)], 200_000), None);
    }

    #[test]
    fn negative_result_is_cached() {
        let d = tempdir().unwrap();
        let cache = LyricsCache::new(d.path().to_path_buf());
        let calls = Cell::new(0);
        for _ in 0..3 {
            let r = cache.get_or_fetch("k", || {
                calls.set(calls.get() + 1);
                Ok(None)
            });
            assert_eq!(r, None);
        }
        assert_eq!(calls.get(), 1);
    }

    #[test]
    fn found_lyrics_saved_to_disk() {
        let d = tempdir().unwrap();
        let cache = LyricsCache::new(d.path().to_path_buf());
        assert_eq!(cache.get_or_fetch("k", || Ok(Some("[00:01.00]a".into()))).as_deref(), Some("[00:01.00]a"));
        let again = LyricsCache::new(d.path().to_path_buf());
        assert_eq!(again.get_or_fetch("k", || panic!("no debe pedir a la red")).as_deref(), Some("[00:01.00]a"));
    }

    #[test]
    fn network_error_retried_later_not_immediately() {
        let d = tempdir().unwrap();
        let cache = LyricsCache::new(d.path().to_path_buf());
        let calls = Cell::new(0);
        let fail = || {
            calls.set(calls.get() + 1);
            Err(())
        };
        cache.get_or_fetch("k", fail);
        cache.get_or_fetch("k", fail);
        assert_eq!(calls.get(), 1);
    }
}

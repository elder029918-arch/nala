//! Estado de lo que suena y decisiones puras (cuándo avisar, posición estimada).

use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct MediaState {
    pub app: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub playing: bool,
    pub duration_ms: u64,
    pub position_ms: u64,
    /// Momento (unix ms) en que la app informó `position_ms`.
    pub sampled_at: u64,
    /// Carátula como data URL.
    pub art: Option<String>,
}

/// Diferencia de posición (ms) a partir de la cual se considera un salto en la canción.
const SEEK_TOLERANCE_MS: u64 = 2_000;

/// Posición estimada en `now_ms`: avanza solo si suena y no pasa de la duración (si se conoce).
pub fn position_at(s: &MediaState, now_ms: u64) -> u64 {
    let pos = if s.playing {
        s.position_ms + now_ms.saturating_sub(s.sampled_at)
    } else {
        s.position_ms
    };
    if s.duration_ms > 0 { pos.min(s.duration_ms) } else { pos }
}

/// Si hay que avisar al frontend: cambió la canción, el estado o hubo un salto de posición.
pub fn changed(prev: Option<&MediaState>, cur: Option<&MediaState>) -> bool {
    match (prev, cur) {
        (None, None) => false,
        (Some(a), Some(b)) => {
            let same = a.app == b.app
                && a.title == b.title
                && a.artist == b.artist
                && a.album == b.album
                && a.playing == b.playing
                && a.duration_ms == b.duration_ms
                && a.art.is_some() == b.art.is_some();
            !same || position_at(a, b.sampled_at).abs_diff(b.position_ms) > SEEK_TOLERANCE_MS
        }
        _ => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn song() -> MediaState {
        MediaState {
            app: "Spotify.exe".into(),
            title: "Canción".into(),
            artist: "Artista".into(),
            album: "Disco".into(),
            playing: true,
            duration_ms: 200_000,
            position_ms: 10_000,
            sampled_at: 1_000_000,
            art: None,
        }
    }

    #[test]
    fn snapshot_none_when_no_session() {
        assert!(changed(Some(&song()), None));
        assert!(changed(None, Some(&song())));
        assert!(!changed(None, None));
    }

    #[test]
    fn position_does_not_trigger_change() {
        let a = song();
        let mut b = song();
        b.position_ms = 15_000;
        b.sampled_at = 1_005_000;
        assert!(!changed(Some(&a), Some(&b)));
    }

    #[test]
    fn seek_triggers_change() {
        let a = song();
        let mut b = song();
        b.position_ms = 90_000;
        b.sampled_at = 1_005_000;
        assert!(changed(Some(&a), Some(&b)));
    }

    #[test]
    fn pause_and_track_change_trigger_change() {
        let a = song();
        let mut b = song();
        b.playing = false;
        assert!(changed(Some(&a), Some(&b)));
        let mut c = song();
        c.title = "Otra".into();
        assert!(changed(Some(&a), Some(&c)));
    }

    #[test]
    fn position_advances_only_when_playing() {
        let mut s = song();
        assert_eq!(position_at(&s, 1_003_000), 13_000);
        s.playing = false;
        assert_eq!(position_at(&s, 1_003_000), 10_000);
    }

    #[test]
    fn position_capped_at_duration() {
        let s = song();
        assert_eq!(position_at(&s, 9_000_000), 200_000);
    }

    #[test]
    fn progress_hidden_without_duration() {
        let mut s = song();
        s.duration_ms = 0;
        // Sin duración no se limita (el frontend oculta la barra).
        assert_eq!(position_at(&s, 1_500_000), 510_000);
    }
}

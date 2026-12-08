//! Envoltorio fino de los controles multimedia de Windows (GSMTC). Se verifica a mano.

use super::model::MediaState;
use base64::Engine;
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSession as Session,
    GlobalSystemMediaTransportControlsSessionManager as Manager,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status,
};
use windows::Storage::Streams::DataReader;
use windows::core::Result;

/// Diferencia entre 1601-01-01 (FILETIME) y 1970-01-01, en unidades de 100 ns.
const FILETIME_UNIX_OFFSET: i64 = 116_444_736_000_000_000;
/// Carátulas más grandes que esto se ignoran.
const MAX_ART_BYTES: u64 = 2 * 1024 * 1024;

pub fn now_unix_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// Inicializa COM/WinRT en el hilo actual (multihilo).
pub fn init_thread() {
    use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    }
}

pub fn manager() -> Result<Manager> {
    Manager::RequestAsync()?.join()
}

fn current(mgr: &Manager) -> Option<Session> {
    mgr.GetCurrentSession().ok()
}

/// Lee lo que suena. `prev` permite reutilizar la carátula si la canción no cambió.
pub fn read(mgr: &Manager, prev: Option<&MediaState>) -> Option<MediaState> {
    let session = current(mgr)?;
    let props = session.TryGetMediaPropertiesAsync().ok()?.join().ok()?;
    let title = props.Title().map(|h| h.to_string()).unwrap_or_default();
    if title.is_empty() {
        return None;
    }
    let artist = props.Artist().map(|h| h.to_string()).unwrap_or_default();
    let album = props.AlbumTitle().map(|h| h.to_string()).unwrap_or_default();
    let app = session.SourceAppUserModelId().map(|h| h.to_string()).unwrap_or_default();
    let playing = session
        .GetPlaybackInfo()
        .and_then(|p| p.PlaybackStatus())
        .is_ok_and(|s| s == Status::Playing);

    let (mut duration_ms, mut position_ms, mut sampled_at) = (0, 0, now_unix_ms());
    if let Ok(tl) = session.GetTimelineProperties() {
        let start = tl.StartTime().map(|t| t.Duration).unwrap_or(0);
        let end = tl.EndTime().map(|t| t.Duration).unwrap_or(0);
        let pos = tl.Position().map(|t| t.Duration).unwrap_or(0);
        duration_ms = ((end - start).max(0) / 10_000) as u64;
        position_ms = ((pos - start).max(0) / 10_000) as u64;
        let updated = tl.LastUpdatedTime().map(|d| d.UniversalTime).unwrap_or(0);
        if updated > FILETIME_UNIX_OFFSET {
            sampled_at = ((updated - FILETIME_UNIX_OFFSET) / 10_000) as u64;
        }
    }

    let same_song = prev.is_some_and(|p| p.title == title && p.artist == artist && p.app == app);
    let art = if same_song && prev.is_some_and(|p| p.art.is_some()) {
        prev.and_then(|p| p.art.clone())
    } else {
        props.Thumbnail().ok().and_then(|r| read_art(&r).ok().flatten())
    };

    Some(MediaState { app, title, artist, album, playing, duration_ms, position_ms, sampled_at, art })
}

fn read_art(r: &windows::Storage::Streams::IRandomAccessStreamReference) -> Result<Option<String>> {
    let stream = r.OpenReadAsync()?.join()?;
    let size = stream.Size()?;
    if size == 0 || size > MAX_ART_BYTES {
        return Ok(None);
    }
    let mime = stream.ContentType().map(|h| h.to_string()).unwrap_or_default();
    let mime = if mime.starts_with("image/") { mime } else { "image/png".into() };
    let reader = DataReader::CreateDataReader(&stream)?;
    reader.LoadAsync(size as u32)?.join()?;
    let mut buf = vec![0u8; size as usize];
    reader.ReadBytes(&mut buf)?;
    let b64 = base64::engine::general_purpose::STANDARD.encode(&buf);
    Ok(Some(format!("data:{mime};base64,{b64}")))
}

/// Ejecuta un control sobre la sesión actual.
pub fn control(action: &str) -> Result<()> {
    let mgr = manager()?;
    let Some(s) = current(&mgr) else { return Ok(()) };
    let op = match action {
        "playPause" => s.TryTogglePlayPauseAsync()?,
        "play" => s.TryPlayAsync()?,
        "pause" => s.TryPauseAsync()?,
        "next" => s.TrySkipNextAsync()?,
        "previous" => s.TrySkipPreviousAsync()?,
        _ => return Ok(()),
    };
    op.join()?;
    Ok(())
}

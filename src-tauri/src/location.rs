//! "Usar mi ubicación": posición aproximada con Windows.Devices.Geolocation (10 s como mucho).
use std::sync::mpsc;
use std::time::Duration;

use crate::settings::Location;

const DENIED: &str = "Activa la ubicación en Configuración de Windows → Privacidad → Ubicación, o busca tu ciudad";

#[cfg(windows)]
fn position() -> Result<(f64, f64), String> {
    use windows::Devices::Geolocation::{GeolocationAccessStatus, Geolocator};
    let status = Geolocator::RequestAccessAsync().and_then(|op| op.join()).map_err(|_| DENIED.to_string())?;
    if status != GeolocationAccessStatus::Allowed {
        return Err(DENIED.into());
    }
    let pos = Geolocator::new()
        .and_then(|g| g.GetGeopositionAsync())
        .and_then(|op| op.join())
        .and_then(|p| p.Coordinate())
        .and_then(|c| c.Point())
        .and_then(|p| p.Position())
        .map_err(|_| DENIED.to_string())?;
    Ok((pos.Latitude, pos.Longitude))
}

#[cfg(not(windows))]
fn position() -> Result<(f64, f64), String> {
    Err(DENIED.into())
}

/// `timezone` la da el frontend (la del PC), porque la posición es la del propio equipo.
#[tauri::command]
pub async fn locate_me(timezone: String) -> Result<Location, String> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(position());
    });
    let (lat, lon) = tauri::async_runtime::spawn_blocking(move || rx.recv_timeout(Duration::from_secs(10)))
        .await
        .map_err(|_| DENIED.to_string())?
        .map_err(|_| "Windows tardó demasiado en dar la ubicación; busca tu ciudad".to_string())??;
    Ok(Location { name: "Mi ubicación".into(), country: String::new(), lat, lon, timezone })
}

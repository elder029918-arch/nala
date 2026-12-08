//! Actualizaciones desde las releases de GitHub con firma verificada (tauri-plugin-updater).
//! La clave pública entra al compilar con `NALA_UPDATER_PUBKEY`; sin ella, no se comprueba nada.
use serde::Serialize;
use tauri::AppHandle;
use tauri_plugin_updater::{Updater, UpdaterExt};

pub const ENDPOINT: &str = "https://github.com/elder029918-arch/nala/releases/latest/download/latest.json";

pub fn parse_pubkey(v: Option<&str>) -> Option<&str> {
    v.map(str::trim).filter(|s| !s.is_empty())
}

fn pubkey() -> Option<&'static str> {
    parse_pubkey(option_env!("NALA_UPDATER_PUBKEY"))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdatesStatus {
    enabled: bool,
    current: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    version: String,
    notes: String,
}

fn updater(app: &AppHandle) -> Result<Updater, String> {
    let key = pubkey().ok_or("Las actualizaciones se activan cuando generes la clave (ver README)")?;
    let url = ENDPOINT.parse().map_err(|_| "Dirección de actualizaciones no válida".to_string())?;
    app.updater_builder()
        .pubkey(key)
        .endpoints(vec![url])
        .and_then(|b| b.build())
        .map_err(|_| "No pude preparar las actualizaciones".to_string())
}

#[tauri::command]
pub fn updates_status(app: AppHandle) -> UpdatesStatus {
    UpdatesStatus { enabled: pubkey().is_some(), current: app.package_info().version.to_string() }
}

/// La versión nueva si la hay (None sin clave, sin red o ya actualizada).
#[tauri::command]
pub async fn updates_check(app: AppHandle) -> Result<Option<UpdateInfo>, String> {
    if pubkey().is_none() {
        return Ok(None);
    }
    let update = updater(&app)?.check().await.map_err(|_| "No pude comprobar las actualizaciones".to_string())?;
    Ok(update.map(|u| UpdateInfo { version: u.version.clone(), notes: u.body.clone().unwrap_or_default() }))
}

/// Descarga, verifica la firma, instala y reinicia.
#[tauri::command]
pub async fn updates_install(app: AppHandle) -> Result<(), String> {
    let update = updater(&app)?
        .check()
        .await
        .map_err(|_| "No pude comprobar las actualizaciones".to_string())?
        .ok_or("Ya tienes la última versión")?;
    update
        .download_and_install(|_, _| {}, || {})
        .await
        .map_err(|_| "No pude instalar la actualización; inténtalo más tarde".to_string())?;
    app.restart();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pubkey_empty_or_missing_disables_updates() {
        assert_eq!(parse_pubkey(None), None);
        assert_eq!(parse_pubkey(Some("  ")), None);
        assert_eq!(parse_pubkey(Some(" abc \n")), Some("abc"));
    }

    #[test]
    fn endpoint_points_to_latest_release() {
        assert_eq!(ENDPOINT, "https://github.com/elder029918-arch/nala/releases/latest/download/latest.json");
    }
}

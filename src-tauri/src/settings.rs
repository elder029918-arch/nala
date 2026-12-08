//! Ajustes de Nala, guardados en %APPDATA%\Nala\settings.json.

use serde::{Deserialize, Serialize};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, State};

const FILE: &str = "settings.json";
const DEFAULT_TINT: &str = "#1a1a2e";

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub enum NotchSize {
    Small,
    #[default]
    Medium,
    Large,
    ExtraLarge,
}

impl NotchSize {
    pub fn scale(&self) -> f64 {
        match self {
            NotchSize::Small => 1.0,
            NotchSize::Medium => 1.15,
            NotchSize::Large => 1.30,
            NotchSize::ExtraLarge => 1.50,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub enum Attach {
    #[default]
    Joined,
    Floating,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub enum OpenOn {
    #[default]
    Hover,
    Click,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub enum Ring {
    #[default]
    Battery,
    None,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct MascotSettings {
    pub enabled: bool,
    pub idle_minutes: u32,
    pub greet_on_start: bool,
    pub peek_when_away: bool,
    pub wave_on_return: bool,
    pub sleep_when_long_away: bool,
    pub battery_reactions: bool,
}

impl Default for MascotSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            idle_minutes: 2,
            greet_on_start: true,
            peek_when_away: true,
            wave_on_return: true,
            sleep_when_long_away: true,
            battery_reactions: true,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Settings {
    pub version: u32,
    pub user_name: String,
    pub start_with_windows: bool,
    pub autostart_prompted: bool,
    pub notch_size: NotchSize,
    pub minimal_notch: bool,
    pub attach: Attach,
    pub monitor_id: Option<String>,
    pub hide_in_fullscreen: bool,
    pub open_on: OpenOn,
    pub animation_speed: f64,
    pub motion_blur: bool,
    pub glass: bool,
    pub glass_tint: String,
    pub ring: Ring,
    pub mascot: MascotSettings,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            version: 1,
            user_name: "Elder".into(),
            start_with_windows: false,
            autostart_prompted: false,
            notch_size: NotchSize::Medium,
            minimal_notch: true,
            attach: Attach::Joined,
            monitor_id: None,
            hide_in_fullscreen: true,
            open_on: OpenOn::Hover,
            animation_speed: 1.0,
            motion_blur: false,
            glass: true,
            glass_tint: DEFAULT_TINT.into(),
            ring: Ring::Battery,
            mascot: MascotSettings::default(),
        }
    }
}

fn is_hex_color(s: &str) -> bool {
    s.len() == 7 && s.starts_with('#') && s[1..].chars().all(|c| c.is_ascii_hexdigit())
}

/// Aplica los límites de cada ajuste.
pub fn sanitize(mut s: Settings) -> Settings {
    s.mascot.idle_minutes = s.mascot.idle_minutes.clamp(1, 10);
    s.animation_speed = if s.animation_speed.is_finite() {
        s.animation_speed.clamp(0.5, 2.0)
    } else {
        1.0
    };
    if !is_hex_color(&s.glass_tint) {
        s.glass_tint = DEFAULT_TINT.into();
    }
    s
}

/// Carpeta de datos: %APPDATA%\Nala (se crea si no existe).
pub fn data_dir() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    let dir = base.join("Nala");
    let _ = fs::create_dir_all(&dir);
    dir
}

/// Lee los ajustes. Si faltan, usa los de por defecto; si están corruptos, guarda
/// una copia `.bak` y usa los de por defecto.
pub fn load_from(dir: &Path) -> Settings {
    let path = dir.join(FILE);
    let Ok(text) = fs::read_to_string(&path) else {
        return Settings::default();
    };
    // El Bloc de notas puede guardar con BOM UTF-8; no es un archivo corrupto.
    let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
    match serde_json::from_str::<Settings>(text) {
        Ok(s) => sanitize(s),
        Err(_) => {
            let bak = dir.join(format!("{FILE}.bak"));
            let _ = fs::remove_file(&bak);
            let _ = fs::rename(&path, &bak);
            Settings::default()
        }
    }
}

/// Guarda los ajustes de forma atómica (archivo temporal + renombrar).
pub fn save_to(dir: &Path, s: &Settings) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    let tmp = dir.join(format!("{FILE}.tmp"));
    let json = serde_json::to_string_pretty(s).map_err(io::Error::other)?;
    fs::write(&tmp, json)?;
    fs::rename(&tmp, dir.join(FILE))
}

pub struct SettingsState(pub Mutex<Settings>);

/// Crea o borra la entrada de arranque de Windows (HKCU\...\Run) si no coincide.
fn apply_autostart(app: &AppHandle, wanted: bool) {
    use tauri_plugin_autostart::ManagerExt;
    let launcher = app.autolaunch();
    if launcher.is_enabled().unwrap_or(false) != wanted {
        let _ = if wanted { launcher.enable() } else { launcher.disable() };
    }
}

/// Al iniciar, el ajuste refleja lo que de verdad hay en Windows (alguien pudo borrar la entrada).
pub fn sync_autostart_from_system(app: &AppHandle) {
    use tauri::Manager;
    use tauri_plugin_autostart::ManagerExt;
    let Ok(enabled) = app.autolaunch().is_enabled() else { return };
    let state = app.state::<SettingsState>();
    let mut s = state.0.lock().unwrap();
    if s.start_with_windows != enabled {
        s.start_with_windows = enabled;
        let _ = save_to(&data_dir(), &s);
    }
}

#[tauri::command]
pub fn get_settings(state: State<'_, SettingsState>) -> Settings {
    state.0.lock().unwrap().clone()
}

#[tauri::command]
pub fn set_settings(
    app: AppHandle,
    state: State<'_, SettingsState>,
    settings: Settings,
) -> Result<Settings, String> {
    let s = sanitize(settings);
    apply_autostart(&app, s.start_with_windows);
    save_to(&data_dir(), &s).map_err(|e| e.to_string())?;
    *state.0.lock().unwrap() = s.clone();
    let _ = app.emit("nala://settings", &s);
    crate::notch::place(&app);
    crate::notch::refresh_glass(&app);
    Ok(s)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn defaults_when_missing() {
        let d = tempdir().unwrap();
        assert_eq!(load_from(d.path()), Settings::default());
    }

    #[test]
    fn roundtrip() {
        let d = tempdir().unwrap();
        let mut s = Settings::default();
        s.user_name = "Ana".into();
        save_to(d.path(), &s).unwrap();
        assert_eq!(load_from(d.path()), s);
    }

    #[test]
    fn corrupt_file_backed_up_and_defaults() {
        let d = tempdir().unwrap();
        fs::write(d.path().join("settings.json"), "{no json").unwrap();
        assert_eq!(load_from(d.path()), Settings::default());
        assert!(d.path().join("settings.json.bak").exists());
    }

    #[test]
    fn old_version_missing_fields_get_defaults() {
        let d = tempdir().unwrap();
        fs::write(d.path().join("settings.json"), r#"{"version":1,"userName":"Ana"}"#).unwrap();
        let s = load_from(d.path());
        assert_eq!(s.user_name, "Ana");
        assert_eq!(s.mascot.idle_minutes, 2);
    }

    #[test]
    fn utf8_bom_is_accepted() {
        let d = tempdir().unwrap();
        fs::write(d.path().join("settings.json"), "\u{feff}{\"userName\":\"Ana\"}").unwrap();
        assert_eq!(load_from(d.path()).user_name, "Ana");
        assert!(!d.path().join("settings.json.bak").exists());
    }

    #[test]
    fn sanitize_clamps() {
        let mut s = Settings::default();
        s.mascot.idle_minutes = 0;
        s.animation_speed = 9.0;
        s.glass_tint = "rojo".into();
        let s = sanitize(s);
        assert_eq!(
            (s.mascot.idle_minutes, s.animation_speed, s.glass_tint.as_str()),
            (1, 2.0, "#1a1a2e")
        );
    }

    #[test]
    fn size_scales() {
        assert_eq!(NotchSize::ExtraLarge.scale(), 1.5);
        assert_eq!(NotchSize::Medium.scale(), 1.15);
    }
}

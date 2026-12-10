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
    /// Se ajusta al ancho de la pantalla (lo calcula el notch).
    Auto,
    Small,
    #[default]
    Medium,
    Large,
    ExtraLarge,
}

impl NotchSize {
    pub fn scale(&self) -> f64 {
        match self {
            NotchSize::Auto | NotchSize::Small => 1.0,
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
    Water,
    Tasks,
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
    /// Reacciona a la voz, el chat, los archivos soltados y la música.
    pub nala_reactions: bool,
    /// La perrita acostada dentro del notch cerrado.
    pub in_notch: bool,
    /// Qué mascota vive en el notch: puppy, cat, parrot o robot.
    pub kind: String,
}

pub const PET_KINDS: [&str; 4] = ["puppy", "cat", "parrot", "robot"];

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
            nala_reactions: true,
            in_notch: true,
            kind: "puppy".into(),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PageEntry {
    pub id: String,
    pub enabled: bool,
}

/// Páginas conocidas en su orden por defecto, con si vienen activadas.
const KNOWN_PAGES: [(&str, bool); 12] = [
    ("chat", true),
    ("music", true),
    ("pomodoro", true),
    ("todo", true),
    ("water", true),
    ("calendar", true),
    ("weather", true),
    ("widgets", true),
    ("prayer", false),
    ("shelf", true),
    ("home", true),
    ("today", true),
];

fn default_pages() -> Vec<PageEntry> {
    KNOWN_PAGES.iter().map(|(id, enabled)| PageEntry { id: (*id).into(), enabled: *enabled }).collect()
}

/// Ubicación compartida por clima, oración y widgets.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Location {
    pub name: String,
    #[serde(default)]
    pub country: String,
    pub lat: f64,
    pub lon: f64,
    /// Zona horaria IANA (p. ej. "Europe/Madrid").
    pub timezone: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(default, rename_all = "camelCase")]
pub struct WeatherSettings {
    /// "c" o "f".
    pub unit: String,
}

impl Default for WeatherSettings {
    fn default() -> Self {
        Self { unit: "c".into() }
    }
}

pub const PRAYER_METHODS: [&str; 13] =
    ["mwl", "isna", "ummAlQura", "egypt", "karachi", "kemenag", "jakim", "muis", "diyanet", "uoif", "tehran", "russia", "gulf"];

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(default, rename_all = "camelCase")]
pub struct PrayerSettings {
    pub method: String,
    /// "shafi" o "hanafi".
    pub asr: String,
    /// "atTime", "tenBefore" u "off".
    pub remind: String,
    pub sound: bool,
    pub pause_music: bool,
}

impl Default for PrayerSettings {
    fn default() -> Self {
        Self { method: "mwl".into(), asr: "shafi".into(), remind: "atTime".into(), sound: true, pause_music: false }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(default, rename_all = "camelCase")]
pub struct NotificationSettings {
    pub enabled: bool,
    /// Apagado: solo se muestra quién la envió (privacidad).
    pub preview: bool,
}

impl Default for NotificationSettings {
    fn default() -> Self {
        Self { enabled: true, preview: true }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(default, rename_all = "camelCase")]
pub struct VoiceSettings {
    pub enabled: bool,
    /// Atajo "mantener para hablar" (formato de global-shortcut).
    pub shortcut: String,
    /// Escucha local de "oye Nala" (reconocimiento de Windows, sin internet).
    pub wake_word: bool,
    /// Nala contesta en voz alta lo que le pides por voz (voz de Windows, sin internet).
    pub speak: bool,
    /// «Mis palabras»: nombres propios que Whisper debe esperar (pistas).
    pub words: Vec<String>,
    /// Correcciones que el usuario confirmó al entrenar a Nala.
    pub fixes: Vec<VoiceFix>,
}

/// «Cuando oigas `heard`, entiende `meant`».
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, Default)]
#[serde(default)]
pub struct VoiceFix {
    pub heard: String,
    pub meant: String,
}

pub const MAX_VOICE_WORDS: usize = 50;
pub const MAX_VOICE_FIXES: usize = 100;
/// Tope de caracteres de una palabra o de cada lado de una corrección.
pub const MAX_VOICE_TEXT: usize = 60;

impl Default for VoiceSettings {
    fn default() -> Self {
        Self { enabled: true, shortcut: "Ctrl+Space".into(), wake_word: true, speak: true, words: Vec::new(), fixes: Vec::new() }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct RemoteSettings {
    /// Control desde el móvil (red local). Apagado por defecto.
    pub enabled: bool,
    pub token: String,
    /// Mouse y teclado desde el móvil. Apagado por defecto (aparte del control normal).
    pub input: bool,
    /// Ver la pantalla del PC en el móvil. Apagado por defecto (aparte de lo demás).
    pub screen: bool,
}

/// Atajos de voz que ofrece Ajustes (Ctrl+Espacio choca con VS Code y el IME).
pub const VOICE_SHORTCUTS: [&str; 3] = ["Ctrl+Space", "Ctrl+Shift+Space", "Ctrl+Alt+KeyV"];

pub const WIDGET_KINDS: [&str; 10] = ["battery", "water", "tasks", "week", "prayer", "focus", "clocks", "moon", "countdown", "sky"];
pub const COUNTDOWN_TARGETS: [&str; 6] = ["newYear", "christmas", "ramadan", "eidFitr", "eidAdha", "custom"];

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(default, rename_all = "camelCase")]
pub struct CountdownSettings {
    pub target: String,
    /// `YYYY-MM-DD` para la fecha propia.
    pub date: String,
    pub label: String,
}

impl Default for CountdownSettings {
    fn default() -> Self {
        Self { target: "newYear".into(), date: String::new(), label: String::new() }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(default, rename_all = "camelCase")]
pub struct WidgetSettings {
    pub slots: [String; 2],
    pub clocks: [String; 2],
    pub countdown: CountdownSettings,
}

impl Default for WidgetSettings {
    fn default() -> Self {
        Self {
            slots: ["sky".into(), "battery".into()],
            clocks: ["America/New_York".into(), "Europe/Madrid".into()],
            countdown: CountdownSettings::default(),
        }
    }
}

/// Valores permitidos de "mostrar letras antes" (ms).
pub const LYRICS_LEAD_STEPS: [u32; 4] = [0, 300, 600, 1000];

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(default, rename_all = "camelCase")]
pub struct MusicSettings {
    pub enabled: bool,
    pub lyrics: bool,
    pub lyrics_pill: bool,
    pub lyrics_lead_ms: u32,
}

impl Default for MusicSettings {
    fn default() -> Self {
        Self { enabled: true, lyrics: true, lyrics_pill: true, lyrics_lead_ms: 0 }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(default, rename_all = "camelCase")]
pub struct HudSettings {
    pub volume: bool,
    pub brightness: bool,
    pub caps_lock: bool,
    pub keyboard_layout: bool,
    pub battery: bool,
    pub wifi: bool,
    pub bluetooth: bool,
}

impl Default for HudSettings {
    fn default() -> Self {
        Self {
            volume: true,
            brightness: true,
            caps_lock: true,
            keyboard_layout: true,
            battery: true,
            wifi: true,
            bluetooth: true,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(default, rename_all = "camelCase")]
pub struct PomodoroSettings {
    pub focus_min: u32,
    pub short_min: u32,
    pub long_min: u32,
    pub sessions_per_round: u32,
}

impl Default for PomodoroSettings {
    fn default() -> Self {
        Self { focus_min: 25, short_min: 5, long_min: 15, sessions_per_round: 4 }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(default, rename_all = "camelCase")]
pub struct WaterSettings {
    pub enabled: bool,
    pub goal_ml: u32,
    pub bottle_ml: u32,
    pub start_hour: u32,
    pub end_hour: u32,
}

impl Default for WaterSettings {
    fn default() -> Self {
        Self { enabled: true, goal_ml: 2000, bottle_ml: 500, start_hour: 9, end_hour: 21 }
    }
}

/// Valores permitidos del aviso antes de acabar una tarea (min).
pub const TODO_LEAD_STEPS: [u32; 3] = [5, 10, 15];

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(default, rename_all = "camelCase")]
pub struct TodoSettings {
    pub reminder_lead_min: u32,
}

impl Default for TodoSettings {
    fn default() -> Self {
        Self { reminder_lead_min: 10 }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub enum WeekStart {
    #[default]
    Monday,
    Sunday,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(default, rename_all = "camelCase")]
pub struct CalendarSettings {
    pub ical_url: String,
    pub week_start: WeekStart,
    pub reminder_min: u32,
}

impl Default for CalendarSettings {
    fn default() -> Self {
        Self { ical_url: String::new(), week_start: WeekStart::Monday, reminder_min: 10 }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct ShelfSettings {
    pub clear_on_start: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(default, rename_all = "camelCase")]
pub struct ClipboardSettings {
    pub enabled: bool,
    pub remember: bool,
}

impl Default for ClipboardSettings {
    fn default() -> Self {
        Self { enabled: true, remember: false }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub enum AiProviderKind {
    #[default]
    Groq,
    Mock,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(default, rename_all = "camelCase")]
pub struct AiSettings {
    pub provider: AiProviderKind,
    pub model: String,
}

impl Default for AiSettings {
    fn default() -> Self {
        Self { provider: AiProviderKind::Groq, model: crate::ai::groq::DEFAULT_MODEL.into() }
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
    /// Fase 8: el notch vacío no se ve; una franja arriba lo despliega.
    pub hide_when_idle: bool,
    pub animation_speed: f64,
    pub motion_blur: bool,
    pub glass: bool,
    pub glass_tint: String,
    pub ring: Ring,
    pub mascot: MascotSettings,
    pub pages: Vec<PageEntry>,
    pub page_icons: bool,
    pub show_clock: bool,
    pub music: MusicSettings,
    pub hud: HudSettings,
    pub reminder_sounds: bool,
    pub pomodoro: PomodoroSettings,
    pub water: WaterSettings,
    pub todo: TodoSettings,
    pub calendar: CalendarSettings,
    pub shelf: ShelfSettings,
    pub clipboard: ClipboardSettings,
    pub ai: AiSettings,
    pub location: Option<Location>,
    pub weather: WeatherSettings,
    pub prayer: PrayerSettings,
    pub widgets: WidgetSettings,
    /// Última versión cuyas novedades se vieron (vacía = primera instalación).
    pub last_seen_version: String,
    pub notifications: NotificationSettings,
    pub voice: VoiceSettings,
    pub remote: RemoteSettings,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            version: SETTINGS_VERSION,
            user_name: "Elder".into(),
            start_with_windows: false,
            autostart_prompted: false,
            notch_size: NotchSize::Medium,
            minimal_notch: true,
            attach: Attach::Joined,
            monitor_id: None,
            hide_in_fullscreen: true,
            open_on: OpenOn::Hover,
            hide_when_idle: false,
            animation_speed: 1.0,
            motion_blur: false,
            glass: false,
            glass_tint: DEFAULT_TINT.into(),
            ring: Ring::Battery,
            mascot: MascotSettings::default(),
            pages: default_pages(),
            page_icons: true,
            show_clock: true,
            music: MusicSettings::default(),
            hud: HudSettings::default(),
            reminder_sounds: true,
            pomodoro: PomodoroSettings::default(),
            water: WaterSettings::default(),
            todo: TodoSettings::default(),
            calendar: CalendarSettings::default(),
            shelf: ShelfSettings::default(),
            clipboard: ClipboardSettings::default(),
            ai: AiSettings::default(),
            location: None,
            weather: WeatherSettings::default(),
            prayer: PrayerSettings::default(),
            widgets: WidgetSettings::default(),
            last_seen_version: String::new(),
            notifications: NotificationSettings::default(),
            voice: VoiceSettings::default(),
            remote: RemoteSettings::default(),
        }
    }
}

/// Versión actual del archivo de ajustes.
pub const SETTINGS_VERSION: u32 = 2;

/// Cambios de una sola vez al cargar un archivo de una versión anterior.
pub fn migrate(mut s: Settings) -> Settings {
    if s.version < 2 {
        // 0.8.0: el aspecto por defecto pasa a ser negro; el vidrio queda como opción.
        s.glass = false;
    }
    s.version = SETTINGS_VERSION;
    s
}

fn is_hex_color(s: &str) -> bool {
    s.len() == 7 && s.starts_with('#') && s[1..].chars().all(|c| c.is_ascii_hexdigit())
}

/// Aplica los límites de cada ajuste.
pub fn sanitize(mut s: Settings) -> Settings {
    if !VOICE_SHORTCUTS.contains(&s.voice.shortcut.as_str()) {
        s.voice.shortcut = VoiceSettings::default().shortcut;
    }
    let short = |t: &str| t.trim().chars().take(MAX_VOICE_TEXT).collect::<String>();
    s.voice.words = s.voice.words.iter().map(|w| short(w)).filter(|w| !w.is_empty()).take(MAX_VOICE_WORDS).collect();
    s.voice.fixes = s
        .voice
        .fixes
        .iter()
        .map(|f| VoiceFix { heard: short(&f.heard), meant: short(&f.meant) })
        .filter(|f| !f.heard.is_empty() && !f.meant.is_empty())
        .take(MAX_VOICE_FIXES)
        .collect();
    s.mascot.idle_minutes = s.mascot.idle_minutes.clamp(1, 10);
    if !PET_KINDS.contains(&s.mascot.kind.as_str()) {
        s.mascot.kind = "puppy".into();
    }
    s.animation_speed = if s.animation_speed.is_finite() {
        s.animation_speed.clamp(0.5, 2.0)
    } else {
        1.0
    };
    if !is_hex_color(&s.glass_tint) {
        s.glass_tint = DEFAULT_TINT.into();
    }
    let lead = s.music.lyrics_lead_ms;
    s.music.lyrics_lead_ms =
        *LYRICS_LEAD_STEPS.iter().rev().min_by_key(|v| (**v as i64 - lead as i64).abs()).unwrap();
    let p = &mut s.pomodoro;
    p.focus_min = p.focus_min.clamp(1, 120);
    p.short_min = p.short_min.clamp(1, 60);
    p.long_min = p.long_min.clamp(1, 60);
    p.sessions_per_round = p.sessions_per_round.clamp(2, 8);
    let w = &mut s.water;
    w.goal_ml = w.goal_ml.clamp(1500, 3000);
    w.bottle_ml = w.bottle_ml.clamp(100, 2000);
    if w.start_hour > 23 || w.end_hour > 23 || w.end_hour <= w.start_hour {
        w.start_hour = 9;
        w.end_hour = 21;
    }
    let lead = s.todo.reminder_lead_min;
    s.todo.reminder_lead_min =
        *TODO_LEAD_STEPS.iter().rev().min_by_key(|v| (**v as i64 - lead as i64).abs()).unwrap();
    s.calendar.reminder_min = s.calendar.reminder_min.min(120);
    s.calendar.ical_url = s.calendar.ical_url.trim().to_string();
    if !crate::ai::groq::MODELS.contains(&s.ai.model.as_str()) {
        s.ai.model = crate::ai::groq::DEFAULT_MODEL.into();
    }
    let mut seen = std::collections::HashSet::new();
    s.pages.retain(|p| seen.insert(p.id.clone()));
    for (id, enabled) in KNOWN_PAGES {
        if !seen.contains(id) {
            s.pages.push(PageEntry { id: id.into(), enabled });
        }
    }
    sanitize_phase6(&mut s);
    s
}

fn sanitize_phase6(s: &mut Settings) {
    let bad_location = s.location.as_ref().is_some_and(|l| {
        !(l.lat.is_finite() && l.lon.is_finite() && (-90.0..=90.0).contains(&l.lat) && (-180.0..=180.0).contains(&l.lon))
            || l.timezone.trim().is_empty()
    });
    if bad_location {
        s.location = None;
    }
    let fix = |v: &mut String, allowed: &[&str], default: &str| {
        if !allowed.contains(&v.as_str()) {
            *v = default.into();
        }
    };
    fix(&mut s.weather.unit, &["c", "f"], "c");
    fix(&mut s.prayer.method, &PRAYER_METHODS, "mwl");
    fix(&mut s.prayer.asr, &["shafi", "hanafi"], "shafi");
    fix(&mut s.prayer.remind, &["atTime", "tenBefore", "off"], "atTime");
    let d = WidgetSettings::default();
    for i in 0..2 {
        fix(&mut s.widgets.slots[i], &WIDGET_KINDS, &d.slots[i]);
        if s.widgets.clocks[i].trim().is_empty() {
            s.widgets.clocks[i] = d.clocks[i].clone();
        }
    }
    fix(&mut s.widgets.countdown.target, &COUNTDOWN_TARGETS, "newYear");
    s.widgets.countdown.label = s.widgets.countdown.label.chars().take(40).collect();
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
        Ok(s) => sanitize(migrate(s)),
        Err(_) => {
            let bak = dir.join(format!("{FILE}.bak"));
            let _ = fs::remove_file(&bak);
            let _ = fs::rename(&path, &bak);
            Settings::default()
        }
    }
}

/// Guarda los ajustes: de forma atómica (temporal + renombrar) y, si Windows no deja,
/// escribiendo el archivo directamente. Después comprueba que en el disco quedó lo guardado:
/// unos ajustes que solo viven en memoria se pierden al reiniciar o actualizar.
pub fn save_to(dir: &Path, s: &Settings) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    let path = dir.join(FILE);
    let tmp = dir.join(format!("{FILE}.tmp"));
    let json = serde_json::to_string_pretty(s).map_err(io::Error::other)?;
    if fs::write(&tmp, &json).and_then(|_| fs::rename(&tmp, &path)).is_err() {
        let _ = fs::remove_file(&tmp);
        fs::write(&path, &json)?;
    }
    if fs::read_to_string(&path)? != json {
        return Err(io::Error::other(format!("Windows no dejó guardar en {}", path.display())));
    }
    Ok(())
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

/// Lo que solo cambia Rust (el token del móvil) no se toma de la ventana de Ajustes.
pub fn keep_server_owned(mut incoming: Settings, current: &Settings) -> Settings {
    incoming.remote.token = current.remote.token.clone();
    incoming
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
    let s = keep_server_owned(sanitize(settings), &state.0.lock().unwrap());
    apply_autostart(&app, s.start_with_windows);
    save_to(&data_dir(), &s).map_err(|e| e.to_string())?;
    *state.0.lock().unwrap() = s.clone();
    let _ = app.emit("nala://settings", &s);
    crate::notch::place(&app);
    crate::notch::refresh_glass(&app);
    crate::voice::apply(&app);
    crate::remote::apply(&app);
    Ok(s)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn voice_defaults() {
        let v = Settings::default().voice;
        assert!(v.enabled);
        assert_eq!(v.shortcut, "Ctrl+Space");
        assert!(v.wake_word);
        assert!(v.speak);
    }

    #[test]
    fn unknown_voice_shortcut_falls_back_to_default() {
        let mut s = Settings::default();
        s.voice.shortcut = "Alt+F4".into();
        assert_eq!(sanitize(s).voice.shortcut, "Ctrl+Space");
        let mut s = Settings::default();
        s.voice.shortcut = "Ctrl+Alt+KeyV".into();
        assert_eq!(sanitize(s).voice.shortcut, "Ctrl+Alt+KeyV");
    }

    #[test]
    fn voice_training_is_capped() {
        let mut s = Settings::default();
        s.voice.words = (0..80).map(|i| format!(" palabra{i} ")).chain(["  ".to_string()]).collect();
        s.voice.fixes = vec![VoiceFix { heard: "x".repeat(200), meant: "Spotify".into() }, VoiceFix { heard: "".into(), meant: "a".into() }];
        let s = sanitize(s);
        assert_eq!(s.voice.words.len(), MAX_VOICE_WORDS);
        assert_eq!(s.voice.words[0], "palabra0");
        assert_eq!(s.voice.fixes.len(), 1);
        assert_eq!(s.voice.fixes[0].heard.chars().count(), MAX_VOICE_TEXT);
    }

    #[test]
    fn saving_from_the_window_keeps_the_remote_token() {
        let mut current = Settings::default();
        current.remote.token = "a".repeat(32);
        let mut incoming = Settings::default();
        incoming.remote.enabled = true;
        incoming.remote.token = "otro".into();
        let s = keep_server_owned(incoming, &current);
        assert!(s.remote.enabled);
        assert_eq!(s.remote.token, "a".repeat(32));
    }

    #[test]
    fn remote_is_off_by_default() {
        let r = Settings::default().remote;
        assert!(!r.input, "el mouse y el teclado también empiezan apagados");
        assert!(!r.screen, "ver la pantalla también empieza apagado");
        assert!(!r.enabled);
        assert_eq!(r.token, "");
    }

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
    fn saves_even_when_the_temp_file_cannot_be_written() {
        let d = tempdir().unwrap();
        save_to(d.path(), &Settings::default()).unwrap();
        // Algo ocupa el nombre del temporal (o Windows no deja renombrar): se escribe directo.
        fs::create_dir(d.path().join("settings.json.tmp")).unwrap();
        let mut s = Settings::default();
        s.voice.fixes.push(VoiceFix { heard: "kitana".into(), meant: "quítala".into() });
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
    fn v1_with_glass_is_migrated_to_black_once() {
        let d = tempdir().unwrap();
        fs::write(d.path().join("settings.json"), r#"{"version":1,"glass":true}"#).unwrap();
        let s = load_from(d.path());
        assert!(!s.glass);
        assert_eq!(s.version, 2);
    }

    #[test]
    fn v2_keeps_glass_if_the_user_turned_it_on() {
        let d = tempdir().unwrap();
        fs::write(d.path().join("settings.json"), r#"{"version":2,"glass":true}"#).unwrap();
        assert!(load_from(d.path()).glass);
    }

    #[test]
    fn hide_when_idle_defaults_off() {
        assert!(!Settings::default().hide_when_idle);
    }

    #[test]
    fn utf8_bom_is_accepted() {
        let d = tempdir().unwrap();
        fs::write(d.path().join("settings.json"), "\u{feff}{\"userName\":\"Ana\"}").unwrap();
        assert_eq!(load_from(d.path()).user_name, "Ana");
        assert!(!d.path().join("settings.json.bak").exists());
    }

    #[test]
    fn the_pet_defaults_to_the_puppy_and_unknown_pets_fall_back_to_it() {
        assert_eq!(MascotSettings::default().kind, "puppy");
        for ok in ["puppy", "cat", "parrot", "robot"] {
            let mut s = Settings::default();
            s.mascot.kind = ok.into();
            assert_eq!(sanitize(s).mascot.kind, ok);
        }
        let mut s = Settings::default();
        s.mascot.kind = "dragón".into();
        assert_eq!(sanitize(s).mascot.kind, "puppy");
        // Ajustes guardados antes de existir el campo: la perrita de siempre.
        let old: MascotSettings = serde_json::from_str(r#"{"enabled":true}"#).unwrap();
        assert_eq!(old.kind, "puppy");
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

    #[test]
    fn lead_ms_snaps_to_allowed() {
        let mut s = Settings::default();
        for (input, want) in [(450, 600), (5000, 1000), (0, 0), (100, 0), (310, 300)] {
            s.music.lyrics_lead_ms = input;
            assert_eq!(sanitize(s.clone()).music.lyrics_lead_ms, want, "entrada {input}");
        }
    }

    #[test]
    fn duplicate_pages_removed() {
        let mut s = Settings::default();
        s.pages = vec![
            PageEntry { id: "music".into(), enabled: true },
            PageEntry { id: "music".into(), enabled: false },
            PageEntry { id: "home".into(), enabled: true },
        ];
        let out = sanitize(s).pages;
        assert_eq!(out.iter().filter(|p| p.id == "music").count(), 1);
        assert_eq!(out[0], PageEntry { id: "music".into(), enabled: true });
    }

    #[test]
    fn old_file_gets_new_defaults() {
        let d = tempdir().unwrap();
        fs::write(d.path().join("settings.json"), r#"{"version":1,"mascot":{"idleMinutes":3}}"#).unwrap();
        let s = load_from(d.path());
        assert_eq!(s.mascot.idle_minutes, 3);
        assert_eq!(s.music, MusicSettings::default());
        assert!(s.music.enabled && s.music.lyrics && s.music.lyrics_pill);
        assert_eq!(s.music.lyrics_lead_ms, 0);
        assert_eq!(s.hud, HudSettings::default());
        assert!(s.hud.volume && s.hud.bluetooth);
        assert_eq!(s.pages, default_pages());
        assert!(s.page_icons && s.show_clock);
        assert!(!s.shelf.clear_on_start);
        assert!(s.clipboard.enabled && !s.clipboard.remember);
        assert_eq!(s.ai.provider, AiProviderKind::Groq);
        assert_eq!(s.ai.model, "openai/gpt-oss-120b");
    }

    #[test]
    fn unknown_ai_model_falls_back_to_default() {
        let mut s = Settings::default();
        s.ai.model = "otro".into();
        assert_eq!(sanitize(s).ai.model, "openai/gpt-oss-120b");
    }

    #[test]
    fn retired_llama_models_move_to_gpt_oss() {
        // Groq apagó los Llama el 16/08/2026: quien los tenía guardados pasa al modelo por defecto.
        for old in ["llama-3.3-70b-versatile", "llama-3.1-8b-instant"] {
            let mut s = Settings::default();
            s.ai.model = old.into();
            assert_eq!(sanitize(s).ai.model, "openai/gpt-oss-120b", "{old}");
        }
    }

    #[test]
    fn pomodoro_clamped() {
        let mut s = Settings::default();
        assert_eq!(s.pomodoro, PomodoroSettings { focus_min: 25, short_min: 5, long_min: 15, sessions_per_round: 4 });
        s.pomodoro = PomodoroSettings { focus_min: 0, short_min: 999, long_min: 0, sessions_per_round: 20 };
        let p = sanitize(s).pomodoro;
        assert_eq!((p.focus_min, p.short_min, p.long_min, p.sessions_per_round), (1, 60, 1, 8));
    }

    #[test]
    fn water_hours_fixed_when_inverted() {
        let mut s = Settings::default();
        assert_eq!((s.water.goal_ml, s.water.bottle_ml, s.water.start_hour, s.water.end_hour), (2000, 500, 9, 21));
        s.water.start_hour = 22;
        s.water.end_hour = 8;
        s.water.goal_ml = 9000;
        s.water.bottle_ml = 10;
        let w = sanitize(s).water;
        assert_eq!((w.start_hour, w.end_hour, w.goal_ml, w.bottle_ml), (9, 21, 3000, 100));
    }

    #[test]
    fn todo_lead_snaps() {
        let mut s = Settings::default();
        assert_eq!(s.todo.reminder_lead_min, 10);
        s.todo.reminder_lead_min = 13;
        assert_eq!(sanitize(s.clone()).todo.reminder_lead_min, 15);
        s.todo.reminder_lead_min = 1;
        assert_eq!(sanitize(s).todo.reminder_lead_min, 5);
    }

    #[test]
    fn ring_accepts_water_and_tasks() {
        let s: Settings = serde_json::from_str(r#"{"ring":"water"}"#).unwrap();
        assert_eq!(s.ring, Ring::Water);
        let s: Settings = serde_json::from_str(r#"{"ring":"tasks"}"#).unwrap();
        assert_eq!(s.ring, Ring::Tasks);
    }

    #[test]
    fn calendar_defaults_and_pages_include_phase3() {
        let s = Settings::default();
        assert_eq!(s.calendar, CalendarSettings { ical_url: String::new(), week_start: WeekStart::Monday, reminder_min: 10 });
        assert!(s.reminder_sounds);
        let ids: Vec<_> = s.pages.iter().map(|p| p.id.as_str()).collect();
        assert_eq!(ids, ["chat", "music", "pomodoro", "todo", "water", "calendar", "weather", "widgets", "prayer", "shelf", "home", "today"]);
        assert!(!s.pages.iter().find(|p| p.id == "prayer").unwrap().enabled, "oración apagada por defecto");
        let mut c = Settings::default();
        c.calendar.reminder_min = 500;
        assert_eq!(sanitize(c).calendar.reminder_min, 120);
    }

    #[test]
    fn phase6_defaults() {
        let s = Settings::default();
        assert_eq!(s.location, None);
        assert_eq!(s.weather.unit, "c");
        assert_eq!((s.prayer.method.as_str(), s.prayer.asr.as_str(), s.prayer.remind.as_str()), ("mwl", "shafi", "atTime"));
        assert!(s.prayer.sound && !s.prayer.pause_music);
        assert_eq!(s.widgets.slots, ["sky".to_string(), "battery".to_string()]);
        assert_eq!(s.widgets.clocks, ["America/New_York".to_string(), "Europe/Madrid".to_string()]);
        assert_eq!(s.widgets.countdown.target, "newYear");
    }

    #[test]
    fn phase6_invalid_values_fall_back() {
        let mut s = Settings::default();
        s.location = Some(Location { name: "X".into(), country: "".into(), lat: 200.0, lon: 0.0, timezone: "UTC".into() });
        s.weather.unit = "k".into();
        s.prayer.method = "otro".into();
        s.prayer.asr = "x".into();
        s.prayer.remind = "x".into();
        s.widgets.slots = ["nada".into(), "moon".into()];
        s.widgets.clocks = ["".into(), "Asia/Tokyo".into()];
        s.widgets.countdown.target = "x".into();
        let s = sanitize(s);
        assert_eq!(s.location, None);
        assert_eq!(s.weather.unit, "c");
        assert_eq!((s.prayer.method.as_str(), s.prayer.asr.as_str(), s.prayer.remind.as_str()), ("mwl", "shafi", "atTime"));
        assert_eq!(s.widgets.slots, ["sky".to_string(), "moon".to_string()]);
        assert_eq!(s.widgets.clocks, ["America/New_York".to_string(), "Asia/Tokyo".to_string()]);
        assert_eq!(s.widgets.countdown.target, "newYear");
        let mut t = Settings::default();
        t.location = Some(Location { name: "X".into(), country: "".into(), lat: 10.0, lon: 10.0, timezone: " ".into() });
        assert_eq!(sanitize(t).location, None, "sin zona horaria");
    }

    #[test]
    fn old_page_list_gets_new_pages_with_their_default() {
        let d = tempdir().unwrap();
        let old = r#"{"pages":[{"id":"music","enabled":true},{"id":"home","enabled":false}]}"#;
        fs::write(d.path().join("settings.json"), old).unwrap();
        let s = load_from(d.path());
        assert_eq!(s.pages[0], PageEntry { id: "music".into(), enabled: true });
        assert_eq!(s.pages[1], PageEntry { id: "home".into(), enabled: false });
        let get = |id: &str| s.pages.iter().find(|p| p.id == id).cloned().unwrap();
        assert!(get("weather").enabled && get("widgets").enabled && get("chat").enabled);
        assert!(!get("prayer").enabled);
        assert_eq!(s.pages.len(), 12);
        assert!(get("today").enabled);
    }

    #[test]
    fn phase7_defaults_and_old_files() {
        let s = Settings::default();
        assert_eq!(s.last_seen_version, "");
        assert_eq!(s.notifications, NotificationSettings { enabled: true, preview: true });
        let d = tempdir().unwrap();
        fs::write(d.path().join("settings.json"), r#"{"lastSeenVersion":"0.6.0"}"#).unwrap();
        let l = load_from(d.path());
        assert_eq!(l.last_seen_version, "0.6.0");
        assert!(l.notifications.enabled && l.notifications.preview);
    }
}

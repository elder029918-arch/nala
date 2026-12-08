//! Ventana del notch: colocación, clics que atraviesan y pantalla completa.

pub mod drop;
pub mod droptarget;
pub mod fullscreen;
pub mod glass;
pub mod geometry;
#[cfg(windows)]
pub mod win32;

use geometry::{MonitorInfo, NOTCH_WINDOW_BASE, Rect, monitors_changed, pick_monitor, window_rect};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, WebviewWindow};

use crate::settings::SettingsState;

pub const NOTCH_LABEL: &str = "notch";

/// Rect "clicable" en px CSS relativos a la ventana (píldora + mascota si se ve).
#[derive(Default, Clone, Copy)]
struct HitCss {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
}

/// Estado compartido de la ventana del notch.
#[derive(Default)]
pub struct NotchState {
    hit: Mutex<HitCss>,
    /// Rect físico actual de la ventana y escala de su monitor.
    placed: Mutex<Option<(Rect, f64)>>,
    monitor_rect: Mutex<Option<Rect>>,
    monitors: Mutex<Vec<MonitorInfo>>,
    /// Oculto porque hay una app a pantalla completa.
    hidden: AtomicBool,
    glass: Mutex<Option<glass::GlassMode>>,
    /// Modo teclado activo: al recolocar o volver a mostrar no se repone WS_EX_NOACTIVATE.
    keyboard: AtomicBool,
    /// Mostrado a petición (atajo): la pantalla completa no lo oculta hasta este instante.
    forced_until: Mutex<Option<Instant>>,
}

/// Cuánto tiempo respeta la pantalla completa un notch que el usuario ha pedido con un atajo.
const FORCED_SHOW: Duration = Duration::from_secs(10);

/// ¿Hay que ocultar el notch? No si el usuario lo ha llamado o está escribiendo en él.
fn should_hide(hide_setting: bool, fullscreen: bool, forced: bool, keyboard: bool) -> bool {
    hide_setting && fullscreen && !forced && !keyboard
}

/// Muestra el notch a petición del usuario (atajos), aunque haya algo a pantalla completa.
pub fn show_requested(app: &AppHandle) {
    let Some(win) = notch_window(app) else { return };
    let state = app.state::<NotchState>();
    *state.forced_until.lock().unwrap() = Some(Instant::now() + FORCED_SHOW);
    let was_hidden = state.hidden.swap(false, Ordering::Relaxed);
    let _ = win.show();
    apply_no_activate(&win);
    if was_hidden {
        let _ = app.emit("nala://fullscreen", false);
    }
}

pub(crate) fn notch_window(app: &AppHandle) -> Option<WebviewWindow> {
    app.get_webview_window(NOTCH_LABEL)
}

/// Monitores tal como los ve Tauri.
pub fn list_monitors(app: &AppHandle) -> Vec<MonitorInfo> {
    let Some(win) = notch_window(app) else { return vec![] };
    let primary = win.primary_monitor().ok().flatten().and_then(|m| m.name().cloned());
    win.available_monitors()
        .unwrap_or_default()
        .iter()
        .enumerate()
        .map(|(i, m)| {
            let id = m.name().cloned().unwrap_or_else(|| format!("monitor-{i}"));
            MonitorInfo {
                primary: primary.as_deref() == Some(id.as_str()),
                id,
                rect: Rect {
                    x: m.position().x,
                    y: m.position().y,
                    w: m.size().width as i32,
                    h: m.size().height as i32,
                },
                scale: m.scale_factor(),
            }
        })
        .collect()
}

/// Coloca la ventana del notch según los ajustes y la muestra (salvo a pantalla completa).
pub fn place(app: &AppHandle) {
    let Some(win) = notch_window(app) else { return };
    let settings = app.state::<SettingsState>().0.lock().unwrap().clone();
    let monitors = list_monitors(app);
    let Some(mon) = pick_monitor(&monitors, settings.monitor_id.as_deref()) else { return };
    let r = window_rect(mon, NOTCH_WINDOW_BASE.0, NOTCH_WINDOW_BASE.1, settings.attach, settings.hide_when_idle);
    let _ = win.set_size(PhysicalSize::new(r.w as u32, r.h as u32));
    let _ = win.set_position(PhysicalPosition::new(r.x, r.y));
    let state = app.state::<NotchState>();
    *state.placed.lock().unwrap() = Some((r, mon.scale));
    *state.monitor_rect.lock().unwrap() = Some(mon.rect);
    *state.monitors.lock().unwrap() = monitors.clone();
    if !state.hidden.load(Ordering::Relaxed) {
        let _ = win.show();
        apply_no_activate(&win);
    }
}

/// Tauri reescribe los estilos al mostrar la ventana: hay que aplicarlo después de `show()`.
fn apply_no_activate(win: &WebviewWindow) {
    #[cfg(windows)]
    if let Ok(hwnd) = win.hwnd() {
        let keyboard = win.state::<NotchState>().keyboard.load(Ordering::Relaxed);
        win32::make_no_activate(hwnd.0 as isize);
        if keyboard {
            win32::set_activatable(hwnd.0 as isize, true);
        }
    }
    #[cfg(not(windows))]
    let _ = win;
}

/// Modo teclado: el notch admite el foco mientras se escribe en un campo (tareas, chat).
#[tauri::command]
pub fn notch_keyboard(app: AppHandle, on: bool) {
    let Some(win) = notch_window(&app) else { return };
    app.state::<NotchState>().keyboard.store(on, Ordering::Relaxed);
    #[cfg(windows)]
    if let Ok(hwnd) = win.hwnd() {
        win32::set_activatable(hwnd.0 as isize, on);
    }
    if on {
        let _ = win.set_focus();
    }
}

#[tauri::command]
pub fn set_hit_rect(state: tauri::State<'_, NotchState>, x: f64, y: f64, w: f64, h: f64) {
    *state.hit.lock().unwrap() = HitCss { x, y, w, h };
}

/// Modo de vidrio actual según ajustes, Windows y ahorro de batería.
fn current_glass(app: &AppHandle) -> glass::GlassMode {
    let enabled = app.state::<SettingsState>().0.lock().unwrap().glass;
    #[cfg(windows)]
    let saver = win32::power_status().is_some_and(|(_, _, _, flag)| flag == 1);
    #[cfg(not(windows))]
    let saver = false;
    glass::glass_mode(enabled, glass::transparency_on(), saver)
}

/// Recalcula el vidrio y avisa al frontend si cambió.
pub fn refresh_glass(app: &AppHandle) {
    let mode = current_glass(app);
    let state = app.state::<NotchState>();
    let mut last = state.glass.lock().unwrap();
    if *last != Some(mode) {
        *last = Some(mode);
        let _ = app.emit("nala://glass", mode);
    }
}

#[tauri::command]
pub fn get_glass_mode(app: AppHandle) -> glass::GlassMode {
    current_glass(&app)
}

#[tauri::command]
pub fn list_monitors_cmd(app: AppHandle) -> Vec<MonitorInfo> {
    list_monitors(&app)
}

/// Rect clicable en píxeles físicos de pantalla.
fn hit_physical(state: &NotchState) -> Option<Rect> {
    let (win, scale) = (*state.placed.lock().unwrap())?;
    let h = *state.hit.lock().unwrap();
    Some(Rect {
        x: win.x + (h.x * scale).round() as i32,
        y: win.y + (h.y * scale).round() as i32,
        w: (h.w * scale).round() as i32,
        h: (h.h * scale).round() as i32,
    })
}

/// Posición del cursor en píxeles físicos (la usa el OCR para elegir monitor).
pub fn cursor_physical() -> (i32, i32) {
    cursor_pos()
}

/// Prepara la ventana y arranca los hilos de cursor y pantalla completa.
pub fn setup(app: &AppHandle) {
    if let Some(win) = notch_window(app) {
        let _ = win.set_ignore_cursor_events(true);
    }
    place(app);
    spawn_cursor_thread(app.clone());
    spawn_fullscreen_thread(app.clone());
}

/// Deja pasar los clics fuera de la píldora: ignora el ratón salvo dentro del rect clicable.
fn spawn_cursor_thread(app: AppHandle) {
    thread::spawn(move || {
        let mut ignoring = true;
        loop {
            let state = app.state::<NotchState>();
            let (cx, cy) = cursor_pos();
            let placed = state.placed.lock().unwrap().map(|(r, _)| r);
            let near = placed.is_some_and(|r| {
                Rect { x: r.x - 100, y: r.y - 100, w: r.w + 200, h: r.h + 200 }.contains(cx, cy)
            });
            let hit = hit_physical(&state);
            let scale = state.placed.lock().unwrap().map_or(1.0, |(_, s)| s);
            let inside = hit.is_some_and(|r| r.contains(cx, cy));
            // Con el botón pulsado puede haber un arrastre de archivos: cerca del notch se acepta
            // el ratón para que Windows ofrezca la ventana como destino.
            let left_down = left_button_down();
            let in_zone = hit.is_some_and(|r| drop::drop_zone(r, scale).contains(cx, cy));
            let accept = drop::accept_mouse(inside, in_zone, left_down);
            if accept == ignoring {
                ignoring = !accept;
                if let Some(win) = notch_window(&app) {
                    let _ = win.set_ignore_cursor_events(ignoring);
                }
            }
            // Rápido cerca del notch (respuesta inmediata al ratón); lejos, algo menos.
            let ms = if near { 30 } else { 80 };
            thread::sleep(Duration::from_millis(ms));
        }
    });
}

/// Cada segundo: oculta el notch si hay algo a pantalla completa; cada 2 s, recoloca si cambian
/// los monitores, su resolución o su escalado.
fn spawn_fullscreen_thread(app: AppHandle) {
    thread::spawn(move || {
        let mut tick: u64 = 0;
        loop {
            thread::sleep(Duration::from_secs(1));
            tick += 1;
            let state = app.state::<NotchState>();
            // WebView2 crea ventanas hijas cuando quiere: el destino de arrastre se aplica a las nuevas.
            if tick % 2 == 0 {
                droptarget::install(&app);
            }
            if tick % 5 == 0 {
                refresh_glass(&app);
            }
            if tick % 2 == 0 {
                let cur = list_monitors(&app);
                if monitors_changed(&state.monitors.lock().unwrap(), &cur) {
                    place(&app);
                }
            }
            let hide_setting = app.state::<SettingsState>().0.lock().unwrap().hide_in_fullscreen;
            let forced = state.forced_until.lock().unwrap().is_some_and(|t| Instant::now() < t);
            let keyboard = state.keyboard.load(Ordering::Relaxed);
            let full = should_hide(hide_setting, is_foreground_fullscreen(&app, &state), forced, keyboard);
            if full != state.hidden.load(Ordering::Relaxed) {
                state.hidden.store(full, Ordering::Relaxed);
                if let Some(win) = notch_window(&app) {
                    if full {
                        let _ = win.hide();
                    } else {
                        let _ = win.show();
                        apply_no_activate(&win);
                    }
                }
                let _ = app.emit("nala://fullscreen", full);
            }
        }
    });
}

#[cfg(windows)]
fn cursor_pos() -> (i32, i32) {
    win32::cursor_pos()
}

#[cfg(windows)]
fn left_button_down() -> bool {
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON};
    // SAFETY: GetAsyncKeyState solo lee el estado de una tecla.
    unsafe { GetAsyncKeyState(VK_LBUTTON.0 as i32) < 0 }
}

#[cfg(not(windows))]
fn left_button_down() -> bool {
    false
}

#[cfg(not(windows))]
fn cursor_pos() -> (i32, i32) {
    (0, 0)
}

#[cfg(windows)]
fn is_foreground_fullscreen(app: &AppHandle, state: &NotchState) -> bool {
    let Some(mon) = *state.monitor_rect.lock().unwrap() else { return false };
    let Some((rect, class, hwnd)) = win32::foreground() else { return false };
    // Ventanas propias (el notch y la superposición del OCR) no cuentan como pantalla completa.
    let own = |label: &str| app.get_webview_window(label).and_then(|w| w.hwnd().ok()).map(|h| h.0 as isize);
    if own("notch") == Some(hwnd) || own("ocr") == Some(hwnd) {
        return false;
    }
    fullscreen::is_fullscreen(Some(&rect), &class, &mon)
}

#[cfg(not(windows))]
fn is_foreground_fullscreen(_: &AppHandle, _: &NotchState) -> bool {
    false
}

#[cfg(test)]
mod show_tests {
    use super::*;

    #[test]
    fn fullscreen_does_not_hide_a_notch_the_user_summoned() {
        assert!(should_hide(true, true, false, false));
        assert!(!should_hide(false, true, false, false), "ajuste apagado");
        assert!(!should_hide(true, false, false, false), "sin pantalla completa");
        assert!(!should_hide(true, true, true, false), "mostrado con el atajo");
        assert!(!should_hide(true, true, false, true), "escribiendo en el notch");
    }
}

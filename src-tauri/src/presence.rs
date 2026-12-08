//! Detecta cuándo Elder se levanta del PC (sin teclado ni ratón) y cuándo vuelve.

use serde::Serialize;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, SystemTime};
use tauri::{AppHandle, Emitter, Manager};

use crate::settings::SettingsState;

/// Por debajo de esto (ms sin entrada) se considera que volvió.
const RETURN_BELOW_MS: u32 = 1500;

/// Milisegundos sin entrada; resta envolvente porque el contador de ticks es u32 (~49 días).
pub fn idle_ms(now_tick: u32, last_input_tick: u32) -> u32 {
    now_tick.wrapping_sub(last_input_tick)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum PresenceEvent {
    Away,
    #[serde(rename_all = "camelCase")]
    Returned { away_ms: u64 },
}

#[derive(Default)]
pub struct Presence {
    away: bool,
    longest_idle: u32,
}

impl Presence {
    pub fn is_away(&self) -> bool {
        self.away
    }

    pub fn update(&mut self, idle_ms: u32, threshold_ms: u32) -> Option<PresenceEvent> {
        if self.away {
            self.longest_idle = self.longest_idle.max(idle_ms);
            if idle_ms < RETURN_BELOW_MS {
                self.away = false;
                return Some(PresenceEvent::Returned { away_ms: self.longest_idle as u64 });
            }
            None
        } else if idle_ms >= threshold_ms {
            self.away = true;
            self.longest_idle = idle_ms;
            Some(PresenceEvent::Away)
        } else {
            None
        }
    }

    /// Hueco entre dos sondeos (el PC estuvo suspendido). Si es largo, cuenta como "fuera" para
    /// que la tecla que lo despierta dispare el saludo.
    pub fn note_gap(&mut self, gap_ms: u64, threshold_ms: u32) -> Option<PresenceEvent> {
        if self.away || gap_ms < threshold_ms as u64 {
            return None;
        }
        self.away = true;
        self.longest_idle = gap_ms.min(u32::MAX as u64) as u32;
        Some(PresenceEvent::Away)
    }
}

#[cfg(windows)]
fn read_idle_ms() -> Option<u32> {
    use windows::Win32::System::SystemInformation::GetTickCount;
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};
    let mut info = LASTINPUTINFO { cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
    unsafe {
        if !GetLastInputInfo(&mut info).as_bool() {
            return None;
        }
        Some(idle_ms(GetTickCount(), info.dwTime))
    }
}

#[cfg(not(windows))]
fn read_idle_ms() -> Option<u32> {
    None
}

/// Si ahora mismo está "fuera" (para sincronizar la mascota al cargar la ventana).
#[derive(Default)]
pub struct PresenceState(pub AtomicBool);

#[tauri::command]
pub fn get_presence(state: tauri::State<'_, PresenceState>) -> bool {
    state.0.load(Ordering::Relaxed)
}

/// Cada segundo compara la inactividad con el umbral de los ajustes y emite `nala://presence`.
pub fn spawn(app: AppHandle) {
    thread::spawn(move || {
        let mut presence = Presence::default();
        let mut last = SystemTime::now();
        loop {
            thread::sleep(Duration::from_secs(1));
            let minutes = app.state::<SettingsState>().0.lock().unwrap().mascot.idle_minutes;
            let threshold = minutes.saturating_mul(60_000);
            let now = SystemTime::now();
            // Reloj de pared: avanza durante la suspensión, a diferencia del sueño del hilo.
            let gap = now.duration_since(last).map(|d| d.as_millis() as u64).unwrap_or(0).saturating_sub(1000);
            last = now;
            let gap_ev = presence.note_gap(gap, threshold);
            let idle_ev = read_idle_ms().and_then(|idle| presence.update(idle, threshold));
            for ev in [gap_ev, idle_ev].into_iter().flatten() {
                #[cfg(debug_assertions)]
                eprintln!("[nala] presence: {ev:?}");
                app.state::<PresenceState>().0.store(presence.is_away(), Ordering::Relaxed);
                let _ = app.emit("nala://presence", ev);
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wraps_tick_counter() {
        assert_eq!(idle_ms(5, u32::MAX - 4), 10);
    }

    #[test]
    fn away_then_returned_once() {
        let mut p = Presence::default();
        assert_eq!(p.update(119_000, 120_000), None);
        assert_eq!(p.update(120_000, 120_000), Some(PresenceEvent::Away));
        assert_eq!(p.update(300_000, 120_000), None);
        assert!(matches!(p.update(200, 120_000), Some(PresenceEvent::Returned { .. })));
        assert_eq!(p.update(200, 120_000), None);
    }

    #[test]
    fn is_away_reflects_state() {
        let mut p = Presence::default();
        assert!(!p.is_away());
        p.update(120_000, 120_000);
        assert!(p.is_away());
        p.update(100, 120_000);
        assert!(!p.is_away());
    }

    #[test]
    fn resume_from_sleep_huge_idle_counts_as_away() {
        let mut p = Presence::default();
        assert_eq!(p.update(3_600_000, 120_000), Some(PresenceEvent::Away));
    }

    #[test]
    fn sleep_gap_while_active_then_wake_key_greets() {
        let mut p = Presence::default();
        assert_eq!(p.update(500, 120_000), None);
        // Se durmió el PC estando activo; al despertar con una tecla la inactividad ya es pequeña.
        assert_eq!(p.note_gap(3_600_000, 120_000), Some(PresenceEvent::Away));
        assert_eq!(p.update(200, 120_000), Some(PresenceEvent::Returned { away_ms: 3_600_000 }));
    }

    #[test]
    fn short_gap_is_ignored() {
        let mut p = Presence::default();
        assert_eq!(p.note_gap(5_000, 120_000), None);
        assert!(!p.is_away());
    }
}

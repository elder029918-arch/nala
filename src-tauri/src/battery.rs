//! Estado de la batería y sus cambios (enchufar, desenchufar, llena, baja, crítica).

use serde::Serialize;
use std::sync::Mutex;
use std::thread;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};

const LOW_PERCENT: u8 = 20;
const CRITICAL_PERCENT: u8 = 10;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PowerSample {
    pub ac: Option<bool>,
    pub percent: Option<u8>,
    pub has_battery: bool,
    pub saver: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum BatteryEvent {
    Plugged,
    Unplugged,
    Full,
    Low,
    Critical,
}

/// Convierte los campos crudos de `SYSTEM_POWER_STATUS`.
pub fn sample_from(ac_line: u8, flag: u8, percent: u8, status_flag: u8) -> PowerSample {
    PowerSample {
        ac: match ac_line {
            0 => Some(false),
            1 => Some(true),
            _ => None,
        },
        percent: if percent <= 100 { Some(percent) } else { None },
        has_battery: flag != 128 && flag != 255,
        saver: status_flag == 1,
    }
}

/// Eventos entre dos muestras. Sin batería o en la primera muestra no hay eventos.
pub fn diff(prev: Option<&PowerSample>, cur: &PowerSample) -> Vec<BatteryEvent> {
    let Some(prev) = prev else { return vec![] };
    if !cur.has_battery || !prev.has_battery {
        return vec![];
    }
    let mut out = Vec::new();
    match (prev.ac, cur.ac) {
        (Some(false), Some(true)) => out.push(BatteryEvent::Plugged),
        (Some(true), Some(false)) => out.push(BatteryEvent::Unplugged),
        _ => {}
    }
    if let (Some(p), Some(c)) = (prev.percent, cur.percent) {
        let crossed = |limit: u8| p > limit && c <= limit;
        if cur.ac != Some(true) {
            if crossed(CRITICAL_PERCENT) {
                out.push(BatteryEvent::Critical);
            } else if crossed(LOW_PERCENT) {
                out.push(BatteryEvent::Low);
            }
        }
        if cur.ac == Some(true) && p < 100 && c == 100 {
            out.push(BatteryEvent::Full);
        }
    }
    out
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PowerPayload {
    #[serde(flatten)]
    pub sample: PowerSample,
    pub events: Vec<BatteryEvent>,
}

#[derive(Default)]
pub struct PowerState(pub Mutex<Option<PowerSample>>);

fn read_sample() -> Option<PowerSample> {
    #[cfg(windows)]
    {
        let (ac, flag, pct, status) = crate::notch::win32::power_status()?;
        Some(sample_from(ac, flag, pct, status))
    }
    #[cfg(not(windows))]
    None
}

/// Última muestra conocida (para el frontend al arrancar).
#[tauri::command]
pub fn get_power(state: tauri::State<'_, PowerState>) -> Option<PowerPayload> {
    state.0.lock().unwrap().map(|sample| PowerPayload { sample, events: vec![] })
}

/// Cada 5 s lee la batería y emite `nala://battery` cuando algo cambia.
pub fn spawn(app: AppHandle) {
    thread::spawn(move || {
        loop {
            if let Some(cur) = read_sample() {
                let state = app.state::<PowerState>();
                let prev = *state.0.lock().unwrap();
                let events = diff(prev.as_ref(), &cur);
                if prev != Some(cur) || !events.is_empty() {
                    *state.0.lock().unwrap() = Some(cur);
                    #[cfg(debug_assertions)]
                    eprintln!("[nala] battery: {cur:?} {events:?}");
                    let _ = app.emit("nala://battery", PowerPayload { sample: cur, events });
                }
            }
            thread::sleep(Duration::from_secs(5));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn desktop_without_battery_no_events() {
        let s = sample_from(1, 128, 255, 0);
        assert!(!s.has_battery);
        assert!(diff(None, &s).is_empty());
        assert!(diff(Some(&s), &s).is_empty());
    }

    #[test]
    fn unknown_battery_no_events() {
        let s = sample_from(255, 255, 255, 0);
        assert!(diff(None, &s).is_empty());
    }

    #[test]
    fn plug_unplug() {
        let a = sample_from(0, 1, 50, 0);
        let b = sample_from(1, 8, 50, 0);
        assert_eq!(diff(Some(&a), &b), vec![BatteryEvent::Plugged]);
        assert_eq!(diff(Some(&b), &a), vec![BatteryEvent::Unplugged]);
    }

    #[test]
    fn low_and_critical_once_when_crossing() {
        let s = |p| sample_from(0, 0, p, 0);
        assert_eq!(diff(Some(&s(21)), &s(20)), vec![BatteryEvent::Low]);
        assert!(diff(Some(&s(20)), &s(19)).is_empty());
        assert_eq!(diff(Some(&s(11)), &s(10)), vec![BatteryEvent::Critical]);
    }

    #[test]
    fn full_when_reaching_100_on_ac() {
        assert_eq!(diff(Some(&sample_from(1, 8, 99, 0)), &sample_from(1, 0, 100, 0)), vec![BatteryEvent::Full]);
    }

    #[test]
    fn first_sample_emits_nothing() {
        assert!(diff(None, &sample_from(1, 8, 50, 0)).is_empty());
    }
}

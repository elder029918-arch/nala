//! Calendario: descarga del enlace iCal secreto y eventos para el notch.
//! La URL nunca se escribe en el log.

pub mod ics;

use chrono::{Duration as ChronoDuration, Utc};
use serde::Serialize;
use std::sync::Mutex;
use std::thread;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager};

use crate::settings::SettingsState;

const REFRESH: Duration = Duration::from_secs(15 * 60);
/// Esperas entre reintentos tras un fallo (min).
const RETRY_MIN: [u64; 4] = [1, 2, 5, 10];
const POLL: Duration = Duration::from_secs(5);

#[derive(Debug, Clone, Serialize, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CalendarPayload {
    pub events: Vec<ics::Event>,
    pub error: Option<String>,
    pub updated_at: i64,
}

#[derive(Default)]
pub struct CalendarState(pub Mutex<CalendarPayload>);

#[tauri::command]
pub fn calendar_events(state: tauri::State<'_, CalendarState>) -> CalendarPayload {
    state.0.lock().unwrap().clone()
}

/// `webcal://` es el mismo enlace por HTTPS.
pub fn normalize_url(url: &str) -> String {
    let u = url.trim();
    match u.strip_prefix("webcal://") {
        Some(rest) => format!("https://{rest}"),
        None => u.to_string(),
    }
}

fn fetch(url: &str) -> Result<Vec<ics::Event>, String> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(15)))
        .build()
        .into();
    let text = agent
        .get(url)
        .header("User-Agent", "Nala/0.6")
        .call()
        .map_err(|_| "No se pudo leer el calendario (sin conexión o enlace no válido)".to_string())?
        .body_mut()
        .with_config()
        .limit(10 * 1024 * 1024)
        .read_to_string()
        .map_err(|_| "No se pudo leer el calendario".to_string())?;
    let now = Utc::now();
    ics::parse(&text, now - ChronoDuration::days(7), now + ChronoDuration::days(42))
        .map_err(|_| "El enlace no es un calendario iCal".to_string())
}

/// Descarga cada 15 min o al cambiar la URL; reintenta con espera creciente si falla.
pub fn spawn(app: AppHandle) {
    thread::spawn(move || {
        let mut last_url = String::new();
        let mut next_at = Instant::now();
        let mut failures = 0usize;
        loop {
            let url = normalize_url(&app.state::<SettingsState>().0.lock().unwrap().calendar.ical_url);
            if url != last_url {
                last_url = url.clone();
                next_at = Instant::now();
                failures = 0;
            }
            if Instant::now() >= next_at {
                let payload = if url.is_empty() {
                    next_at = Instant::now() + REFRESH;
                    CalendarPayload::default()
                } else {
                    match fetch(&url) {
                        Ok(events) => {
                            failures = 0;
                            next_at = Instant::now() + REFRESH;
                            CalendarPayload { events, error: None, updated_at: Utc::now().timestamp_millis() }
                        }
                        Err(e) => {
                            let wait = RETRY_MIN[failures.min(RETRY_MIN.len() - 1)];
                            failures += 1;
                            next_at = Instant::now() + Duration::from_secs(wait * 60);
                            let prev = app.state::<CalendarState>().0.lock().unwrap().clone();
                            CalendarPayload { error: Some(e), ..prev }
                        }
                    }
                };
                let state = app.state::<CalendarState>();
                let mut cur = state.0.lock().unwrap();
                if *cur != payload {
                    *cur = payload.clone();
                    drop(cur);
                    let _ = app.emit("nala://calendar", payload);
                }
            }
            thread::sleep(POLL);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn webcal_becomes_https() {
        assert_eq!(normalize_url(" webcal://x.com/a.ics "), "https://x.com/a.ics");
        assert_eq!(normalize_url("https://x.com/a.ics"), "https://x.com/a.ics");
    }
}

/// Sonda manual con un calendario público real: `cargo test probe_public_ical -- --ignored --nocapture`.
#[cfg(test)]
mod probe {
    #[test]
    #[ignore]
    fn probe_public_ical() {
        let url = "https://calendar.google.com/calendar/ical/es.spain%23holiday%40group.v.calendar.google.com/public/basic.ics";
        let ev = super::fetch(url).expect("descarga");
        println!("eventos: {}", ev.len());
        for e in ev.iter().take(5) {
            println!("{} | {} | todo el día: {}", e.title, chrono::DateTime::from_timestamp_millis(e.start).unwrap(), e.all_day);
        }
        assert!(super::fetch("https://example.com/").is_err());
    }
}

//! Clima de Open-Meteo (gratis, sin clave): búsqueda de ciudades y pronóstico con caché de 30 min.
//! La ubicación se envía redondeada a 2 decimales y nunca se registra.
use std::collections::HashMap;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use tauri::Manager;

use crate::settings::{data_dir, Location, SettingsState};
use crate::store;

const STORE: &str = "weather";
const FRESH_MS: i64 = 30 * 60_000;
const UA: &str = "Nala/0.6";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Current {
    pub temp: f64,
    pub feels: f64,
    pub code: i64,
    pub is_day: bool,
    pub wind: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Day {
    pub date: String,
    pub code: i64,
    pub max: f64,
    pub min: f64,
    /// Hora local de la ubicación, `YYYY-MM-DDTHH:MM`.
    pub sunrise: String,
    pub sunset: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Forecast {
    pub current: Current,
    pub daily: Vec<Day>,
    pub unit: String,
    pub timezone: String,
    pub fetched_at: i64,
    /// Guardado de antes porque ahora no hay red.
    #[serde(default)]
    pub stale: bool,
}

pub fn round2(v: f64) -> f64 {
    let r = (v * 100.0).round() / 100.0;
    if r == 0.0 { 0.0 } else { r }
}

pub fn forecast_url(lat: f64, lon: f64, unit: &str) -> String {
    let mut u = format!(
        "https://api.open-meteo.com/v1/forecast?latitude={:.2}&longitude={:.2}\
         &current=temperature_2m,apparent_temperature,weather_code,is_day,wind_speed_10m\
         &daily=weather_code,temperature_2m_max,temperature_2m_min,sunrise,sunset&timezone=auto&forecast_days=4",
        round2(lat),
        round2(lon)
    );
    if unit == "f" {
        u.push_str("&temperature_unit=fahrenheit");
    }
    u
}

fn encode(q: &str) -> String {
    q.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => (b as char).to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

pub fn search_url(query: &str) -> String {
    format!("https://geocoding-api.open-meteo.com/v1/search?name={}&count=5&language=es&format=json", encode(query))
}

/// Resultados de la búsqueda; los que no traen zona horaria se descartan.
pub fn parse_search(v: &Value) -> Vec<Location> {
    let Some(list) = v.get("results").and_then(|r| r.as_array()) else { return Vec::new() };
    list.iter()
        .filter_map(|r| {
            Some(Location {
                name: r.get("name")?.as_str()?.to_string(),
                country: r.get("country").and_then(|c| c.as_str()).unwrap_or("").to_string(),
                lat: r.get("latitude")?.as_f64()?,
                lon: r.get("longitude")?.as_f64()?,
                timezone: r.get("timezone")?.as_str().filter(|t| !t.is_empty())?.to_string(),
            })
        })
        .collect()
}

pub fn parse_forecast(v: &Value, unit: &str, now: i64) -> Option<Forecast> {
    let c = v.get("current")?;
    let current = Current {
        temp: c.get("temperature_2m")?.as_f64()?,
        feels: c.get("apparent_temperature").and_then(|x| x.as_f64()).unwrap_or(f64::NAN),
        code: c.get("weather_code")?.as_i64()?,
        is_day: c.get("is_day").and_then(|x| x.as_i64()).unwrap_or(1) == 1,
        wind: c.get("wind_speed_10m").and_then(|x| x.as_f64()).unwrap_or(0.0),
    };
    let current = Current { feels: if current.feels.is_finite() { current.feels } else { current.temp }, ..current };
    let d = v.get("daily")?;
    let col = |k: &str| d.get(k).and_then(|x| x.as_array()).cloned().unwrap_or_default();
    let (time, code, max, min, rise, set) =
        (col("time"), col("weather_code"), col("temperature_2m_max"), col("temperature_2m_min"), col("sunrise"), col("sunset"));
    let daily = (0..time.len())
        .filter_map(|i| {
            Some(Day {
                date: time.get(i)?.as_str()?.to_string(),
                code: code.get(i)?.as_i64()?,
                max: max.get(i)?.as_f64()?,
                min: min.get(i)?.as_f64()?,
                sunrise: rise.get(i).and_then(|x| x.as_str()).unwrap_or("").to_string(),
                sunset: set.get(i).and_then(|x| x.as_str()).unwrap_or("").to_string(),
            })
        })
        .collect();
    Some(Forecast {
        current,
        daily,
        unit: unit.to_string(),
        timezone: v.get("timezone").and_then(|t| t.as_str()).unwrap_or("").to_string(),
        fetched_at: now,
        stale: false,
    })
}

pub fn cache_fresh(saved_at: i64, now: i64) -> bool {
    now - saved_at < FRESH_MS
}

pub fn cache_key(lat: f64, lon: f64, unit: &str) -> String {
    format!("{:.2},{:.2},{unit}", round2(lat), round2(lon))
}

fn get_json(url: &str) -> Result<Value, String> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(10)))
        .user_agent(UA)
        .build()
        .into();
    let mut resp = agent.get(url).call().map_err(|_| "Sin conexión; el clima se actualizará solo".to_string())?;
    resp.body_mut().read_json().map_err(|_| "Open-Meteo respondió algo raro; se reintentará".to_string())
}

#[tauri::command]
pub async fn weather_search(query: String) -> Result<Vec<Location>, String> {
    let q = query.trim().to_string();
    if q.chars().count() < 2 {
        return Ok(Vec::new());
    }
    tauri::async_runtime::spawn_blocking(move || get_json(&search_url(&q)).map(|v| parse_search(&v)))
        .await
        .map_err(|_| "No pude buscar la ciudad".to_string())?
}

/// Pronóstico de la ubicación de los ajustes. Usa la caché si es reciente (o si no hay red).
#[tauri::command]
pub async fn weather_get(app: tauri::AppHandle, force: bool) -> Result<Forecast, String> {
    let (loc, unit) = {
        let s = app.state::<SettingsState>().0.lock().unwrap().clone();
        (s.location, s.weather.unit)
    };
    let loc = loc.ok_or_else(|| "Elige tu ciudad en Ajustes → Clima".to_string())?;
    tauri::async_runtime::spawn_blocking(move || {
        let dir = data_dir().join("data");
        let now = chrono::Utc::now().timestamp_millis();
        let key = cache_key(loc.lat, loc.lon, &unit);
        let mut cache: HashMap<String, Forecast> =
            store::load(&dir, STORE).ok().and_then(|v| serde_json::from_value(v).ok()).unwrap_or_default();
        let cached = cache.get(&key).cloned();
        if let Some(c) = &cached {
            if !force && cache_fresh(c.fetched_at, now) {
                return Ok(c.clone());
            }
        }
        match get_json(&forecast_url(loc.lat, loc.lon, &unit)).and_then(|v| {
            parse_forecast(&v, &unit, now).ok_or_else(|| "Open-Meteo respondió algo raro; se reintentará".to_string())
        }) {
            Ok(f) => {
                // Solo se guarda la ubicación actual: no se acumula un historial de sitios.
                cache.clear();
                cache.insert(key, f.clone());
                let _ = store::save(&dir, STORE, &serde_json::to_value(&cache).unwrap_or_default());
                Ok(f)
            }
            Err(e) => cached.map(|c| Forecast { stale: true, ..c }).ok_or(e),
        }
    })
    .await
    .map_err(|_| "No pude obtener el clima".to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn forecast_url_rounds_coordinates_and_sets_unit() {
        let u = forecast_url(40.416775, -3.703790, "f");
        assert!(u.starts_with("https://api.open-meteo.com/v1/forecast?latitude=40.42&longitude=-3.70&"), "{u}");
        assert!(u.contains("&temperature_unit=fahrenheit"));
        assert!(u.contains("daily=weather_code,temperature_2m_max,temperature_2m_min,sunrise,sunset"));
        assert!(!forecast_url(1.0, 2.0, "c").contains("temperature_unit"));
        assert_eq!(round2(-0.004), 0.0);
    }

    #[test]
    fn search_url_encodes_the_query() {
        assert_eq!(
            search_url("São Paulo"),
            "https://geocoding-api.open-meteo.com/v1/search?name=S%C3%A3o%20Paulo&count=5&language=es&format=json"
        );
    }

    #[test]
    fn parses_search_results() {
        let v = json!({"results":[
            {"name":"Madrid","country":"España","latitude":40.41,"longitude":-3.70,"timezone":"Europe/Madrid"},
            {"name":"Sin zona","latitude":1.0,"longitude":2.0}
        ]});
        let r = parse_search(&v);
        assert_eq!(r.len(), 1);
        assert_eq!((r[0].name.as_str(), r[0].country.as_str(), r[0].timezone.as_str()), ("Madrid", "España", "Europe/Madrid"));
        assert!(parse_search(&json!({"generationtime_ms":0.1})).is_empty());
    }

    #[test]
    fn parses_forecast() {
        let v = json!({
            "timezone":"Europe/Madrid",
            "current":{"temperature_2m":21.4,"apparent_temperature":20.1,"weather_code":2,"is_day":1,"wind_speed_10m":11.0},
            "daily":{
                "time":["2026-12-08","2026-12-09","2026-12-10","2026-12-11"],
                "weather_code":[2,61,0,3],
                "temperature_2m_max":[22.0,18.0,19.5,20.0],
                "temperature_2m_min":[10.0,9.0,8.5,11.0],
                "sunrise":["2026-12-08T08:25","2026-12-09T08:26","2026-12-10T08:27","2026-12-11T08:28"],
                "sunset":["2026-12-08T17:49","2026-12-09T17:49","2026-12-10T17:49","2026-12-11T17:50"]
            }
        });
        let f = parse_forecast(&v, "c", 42).unwrap();
        assert_eq!((f.current.temp, f.current.code, f.current.is_day), (21.4, 2, true));
        assert_eq!(f.daily.len(), 4);
        assert_eq!((f.daily[1].date.as_str(), f.daily[1].code, f.daily[1].max), ("2026-12-09", 61, 18.0));
        assert_eq!(f.daily[0].sunrise, "2026-12-08T08:25");
        assert_eq!((f.unit.as_str(), f.fetched_at, f.stale, f.timezone.as_str()), ("c", 42, false, "Europe/Madrid"));
        assert!(parse_forecast(&json!({"current":{}}), "c", 0).is_none());
    }

    #[test]
    fn cache_lasts_thirty_minutes() {
        let min = 60_000;
        assert!(cache_fresh(0, 29 * min));
        assert!(!cache_fresh(0, 31 * min));
    }

    #[test]
    fn cache_key_depends_on_place_and_unit() {
        assert_eq!(cache_key(40.416, -3.703, "c"), "40.42,-3.70,c");
        assert_ne!(cache_key(40.416, -3.703, "c"), cache_key(40.416, -3.703, "f"));
    }
}

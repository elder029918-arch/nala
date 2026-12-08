//! Tasas de cambio para el chat ("100 usd a mxn ="): Frankfurter (BCE) y open.er-api.com de respaldo.
//! Se guardan en el store `rates` y se piden como mucho cada 12 h por moneda base.
use std::collections::HashMap;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::settings::data_dir;
use crate::store;

const FRESH_MS: i64 = 12 * 3_600_000;
const STORE: &str = "rates";
const UA: &str = "Nala/0.5";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Rates {
    pub base: String,
    pub date: String,
    pub rates: HashMap<String, f64>,
    pub source: String,
    pub saved_at: i64,
    /// Tasas guardadas de hace más de 12 h porque no hubo red.
    #[serde(default)]
    pub stale: bool,
}

pub fn is_fresh(saved_at: i64, now: i64) -> bool {
    now - saved_at < FRESH_MS
}

fn rates_map(v: Option<&Value>) -> Option<HashMap<String, f64>> {
    let obj = v?.as_object()?;
    let map: HashMap<String, f64> = obj.iter().filter_map(|(k, v)| Some((k.to_uppercase(), v.as_f64()?))).collect();
    (!map.is_empty()).then_some(map)
}

/// `{"base":"USD","date":"2026-12-08","rates":{"MXN":17.2}}`
pub fn parse_frankfurter(v: &Value, now: i64) -> Option<Rates> {
    Some(Rates {
        base: v.get("base")?.as_str()?.to_uppercase(),
        date: v.get("date")?.as_str()?.to_string(),
        rates: rates_map(v.get("rates"))?,
        source: "Frankfurter".into(),
        saved_at: now,
        stale: false,
    })
}

/// `{"result":"success","base_code":"USD","time_last_update_utc":"…","rates":{"COP":4100}}`
pub fn parse_er_api(v: &Value, now: i64) -> Option<Rates> {
    if v.get("result")?.as_str()? != "success" {
        return None;
    }
    let date = v.get("time_last_update_utc").and_then(|d| d.as_str()).unwrap_or("").to_string();
    Some(Rates {
        base: v.get("base_code")?.as_str()?.to_uppercase(),
        date,
        rates: rates_map(v.get("rates"))?,
        source: "open.er-api.com".into(),
        saved_at: now,
        stale: false,
    })
}

/// Frankfurter si tiene la moneda pedida; si no, open.er-api; si ninguna la tiene, la que haya.
pub fn choose(frank: Option<Rates>, er: Option<Rates>, want: &str) -> Option<Rates> {
    let has = |r: &Option<Rates>| r.as_ref().is_some_and(|r| r.rates.contains_key(want));
    if has(&frank) {
        frank
    } else if has(&er) {
        er
    } else {
        frank.or(er)
    }
}

fn get_json(url: &str) -> Option<Value> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(10)))
        .user_agent(UA)
        .build()
        .into();
    agent.get(url).call().ok()?.body_mut().read_json().ok()
}

fn fetch(base: &str, want: &str, now: i64) -> Option<Rates> {
    let frank = get_json(&format!("https://api.frankfurter.dev/v1/latest?base={base}")).and_then(|v| parse_frankfurter(&v, now));
    if frank.as_ref().is_some_and(|r| r.rates.contains_key(want)) {
        return frank;
    }
    let er = get_json(&format!("https://open.er-api.com/v6/latest/{base}")).and_then(|v| parse_er_api(&v, now));
    choose(frank, er, want)
}

fn valid_code(c: &str) -> bool {
    c.len() == 3 && c.chars().all(|ch| ch.is_ascii_alphabetic())
}

/// Tasas desde `base` que incluyan `want` si es posible. Sin red, usa las guardadas (marcadas `stale`).
#[tauri::command]
pub async fn fx_rates(base: String, want: String) -> Result<Rates, String> {
    let (base, want) = (base.to_uppercase(), want.to_uppercase());
    if !valid_code(&base) || !valid_code(&want) {
        return Err("Moneda no válida".into());
    }
    tauri::async_runtime::spawn_blocking(move || {
        let dir = data_dir().join("data");
        let now = chrono::Utc::now().timestamp_millis();
        let mut cache: HashMap<String, Rates> = store::load(&dir, STORE).ok().and_then(|v| serde_json::from_value(v).ok()).unwrap_or_default();
        let cached = cache.get(&base).cloned();
        if let Some(c) = &cached {
            if is_fresh(c.saved_at, now) && c.rates.contains_key(&want) {
                return Ok(c.clone());
            }
        }
        match fetch(&base, &want, now) {
            Some(r) => {
                cache.insert(base, r.clone());
                let _ = store::save(&dir, STORE, &serde_json::to_value(&cache).unwrap_or_default());
                Ok(r)
            }
            None => cached.map(|c| Rates { stale: true, ..c }).ok_or_else(|| "No pude obtener la tasa (sin conexión)".to_string()),
        }
    })
    .await
    .map_err(|_| "No pude obtener la tasa".to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parses_both_sources() {
        let f = parse_frankfurter(&json!({"amount":1.0,"base":"USD","date":"2026-12-08","rates":{"MXN":17.2,"EUR":0.92}}), 5).unwrap();
        assert_eq!((f.base.as_str(), f.rates["MXN"], f.saved_at), ("USD", 17.2, 5));
        let e = parse_er_api(&json!({"result":"success","base_code":"USD","time_last_update_utc":"Tue, 08 Dec 2026","rates":{"COP":4100.5}}), 5).unwrap();
        assert_eq!(e.rates["COP"], 4100.5);
        assert!(parse_er_api(&json!({"result":"error"}), 5).is_none());
        assert!(parse_frankfurter(&json!({"message":"not found"}), 5).is_none());
    }

    #[test]
    fn falls_back_when_currency_missing() {
        let f = parse_frankfurter(&json!({"base":"USD","date":"d","rates":{"MXN":17.2}}), 0);
        let e = parse_er_api(&json!({"result":"success","base_code":"USD","rates":{"COP":4100.0,"MXN":17.3}}), 0);
        assert_eq!(choose(f.clone(), e.clone(), "MXN").unwrap().source, "Frankfurter");
        assert_eq!(choose(f.clone(), e, "COP").unwrap().source, "open.er-api.com");
        assert_eq!(choose(f, None, "COP").unwrap().source, "Frankfurter");
        assert!(choose(None, None, "COP").is_none());
    }

    #[test]
    fn cache_is_fresh_for_twelve_hours() {
        assert!(is_fresh(0, FRESH_MS - 1));
        assert!(!is_fresh(0, FRESH_MS));
    }
}

//! Análisis de iCal (RFC 5545) suficiente para Google Calendar y similares.

use chrono::{DateTime, Datelike, Duration, Local, NaiveDate, NaiveDateTime, TimeZone, Utc, Weekday};
use chrono_tz::Tz;
use std::collections::{HashMap, HashSet};
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Event {
    pub uid: String,
    pub title: String,
    /// Unix ms.
    pub start: i64,
    pub end: i64,
    pub all_day: bool,
}

#[derive(Debug, PartialEq)]
pub enum IcsError {
    NotIcal,
}

/// Límite de repeticiones generadas por evento (protege contra reglas sin fin).
const MAX_OCCURRENCES: usize = 2000;
/// Pasos máximos de una regla (≈ 270 años diarios), para no girar sin fin.
const MAX_STEPS: i64 = 100_000;
const DAY_MS: i64 = 86_400_000;

/// Cómo se interpreta una fecha: UTC, una zona IANA o la hora local de Windows.
#[derive(Clone, Copy, Debug)]
enum Zone {
    Utc,
    Tz(Tz),
    Local,
}

#[derive(Clone, Copy, Debug)]
struct Stamp {
    naive: NaiveDateTime,
    zone: Zone,
    date_only: bool,
}

impl Stamp {
    fn at(&self, naive: NaiveDateTime) -> Stamp {
        Stamp { naive, ..*self }
    }

    fn ms(&self) -> Option<i64> {
        match self.zone {
            Zone::Utc => Some(Utc.from_utc_datetime(&self.naive).timestamp_millis()),
            Zone::Tz(tz) => tz.from_local_datetime(&self.naive).earliest().map(|d| d.timestamp_millis()),
            Zone::Local => Local.from_local_datetime(&self.naive).earliest().map(|d| d.timestamp_millis()),
        }
    }
}

#[derive(Default)]
struct RawEvent {
    uid: String,
    title: String,
    start: Option<Stamp>,
    end: Option<Stamp>,
    rrule: Option<String>,
    exdates: Vec<i64>,
    recurrence_id: Option<i64>,
}

/// Une las líneas plegadas (las que empiezan con espacio o tabulador continúan la anterior).
fn unfold(text: &str) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    for line in text.split('\n') {
        let line = line.strip_suffix('\r').unwrap_or(line);
        if let (Some(rest), Some(last)) = (line.strip_prefix([' ', '\t']), out.last_mut()) {
            last.push_str(rest);
        } else {
            out.push(line.to_string());
        }
    }
    out
}

/// `NOMBRE;PARAM=valor:VALOR` → (nombre, parámetros, valor).
fn split_prop(line: &str) -> Option<(String, Vec<(String, String)>, String)> {
    let (head, value) = line.split_once(':')?;
    let mut parts = head.split(';');
    let name = parts.next()?.to_ascii_uppercase();
    let params = parts
        .filter_map(|p| p.split_once('='))
        .map(|(k, v)| (k.to_ascii_uppercase(), v.trim_matches('"').to_string()))
        .collect();
    Some((name, params, value.to_string()))
}

fn param<'a>(params: &'a [(String, String)], key: &str) -> Option<&'a str> {
    params.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str())
}

/// Quita los escapes de texto de iCal; los saltos de línea pasan a espacios.
fn unescape(v: &str) -> String {
    let mut out = String::with_capacity(v.len());
    let mut chars = v.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('n' | 'N') => out.push(' '),
            Some(other) => out.push(other),
            None => {}
        }
    }
    out.trim().to_string()
}

fn parse_stamp(value: &str, params: &[(String, String)]) -> Option<Stamp> {
    let value = value.trim();
    if param(params, "VALUE") == Some("DATE") || value.len() == 8 {
        let d = NaiveDate::parse_from_str(value, "%Y%m%d").ok()?;
        return Some(Stamp { naive: d.and_hms_opt(0, 0, 0)?, zone: Zone::Local, date_only: true });
    }
    let (body, zone) = match value.strip_suffix('Z') {
        Some(b) => (b, Zone::Utc),
        None => (
            value,
            param(params, "TZID").and_then(|t| t.parse::<Tz>().ok()).map(Zone::Tz).unwrap_or(Zone::Local),
        ),
    };
    let naive = NaiveDateTime::parse_from_str(body, "%Y%m%dT%H%M%S").ok()?;
    Some(Stamp { naive, zone, date_only: false })
}

fn weekday(code: &str) -> Option<Weekday> {
    Some(match code {
        "MO" => Weekday::Mon,
        "TU" => Weekday::Tue,
        "WE" => Weekday::Wed,
        "TH" => Weekday::Thu,
        "FR" => Weekday::Fri,
        "SA" => Weekday::Sat,
        "SU" => Weekday::Sun,
        _ => return None,
    })
}

fn add_months(d: NaiveDate, months: i64) -> Option<NaiveDate> {
    let total = d.year() as i64 * 12 + d.month0() as i64 + months;
    NaiveDate::from_ymd_opt((total / 12) as i32, (total % 12) as u32 + 1, d.day())
}

/// Fechas (en la zona del evento) de cada repetición entre `min_ms` y `to_ms`.
/// COUNT cuenta desde DTSTART; el tope de seguridad solo cuenta las que caen en el rango.
fn expand(start: &Stamp, rrule: Option<&str>, min_ms: i64, to_ms: i64) -> Vec<NaiveDateTime> {
    let Some(rule) = rrule else { return vec![start.naive] };
    let mut freq = "";
    let mut interval: i64 = 1;
    let mut count: Option<usize> = None;
    let mut until: Option<i64> = None;
    let mut byday: Vec<Weekday> = vec![];
    for part in rule.split(';') {
        let Some((k, v)) = part.split_once('=') else { continue };
        match k.to_ascii_uppercase().as_str() {
            "FREQ" => freq = if v.eq_ignore_ascii_case("daily") { "D" } else if v.eq_ignore_ascii_case("weekly") { "W" } else if v.eq_ignore_ascii_case("monthly") { "M" } else if v.eq_ignore_ascii_case("yearly") { "Y" } else { "" },
            "INTERVAL" => interval = v.parse().unwrap_or(1).max(1),
            "COUNT" => count = v.parse().ok(),
            "UNTIL" => until = parse_stamp(v, &[]).and_then(|s| s.ms()),
            // Solo días simples (MO, TU…); reglas como "1MO" se ignoran.
            "BYDAY" => byday = v.split(',').filter_map(weekday).collect(),
            _ => {}
        }
    }
    if freq.is_empty() {
        return vec![start.naive];
    }
    byday.sort_by_key(|d| d.num_days_from_monday());
    let time = start.naive.time();
    let first = start.naive.date();
    let week_start = first - Duration::days(first.weekday().num_days_from_monday() as i64);
    let mut out = vec![];
    let mut emitted = 0usize;
    for k in 0..MAX_STEPS {
        let dates: Vec<NaiveDate> = match freq {
            "D" => vec![first + Duration::days(k * interval)],
            "W" if byday.is_empty() => vec![first + Duration::weeks(k * interval)],
            "W" => byday
                .iter()
                .map(|d| week_start + Duration::weeks(k * interval) + Duration::days(d.num_days_from_monday() as i64))
                .filter(|d| *d >= first)
                .collect(),
            "M" => add_months(first, k * interval).into_iter().collect(),
            _ => add_months(first, k * interval * 12).into_iter().collect(),
        };
        let mut past_end = false;
        for d in dates {
            let naive = d.and_time(time);
            let ms = start.at(naive).ms().unwrap_or(i64::MAX);
            if until.is_some_and(|u| ms > u) || ms > to_ms {
                past_end = true;
                break;
            }
            emitted += 1;
            if ms >= min_ms {
                out.push(naive);
            }
            if count.is_some_and(|c| emitted >= c) || out.len() >= MAX_OCCURRENCES {
                return out;
            }
        }
        if past_end {
            break;
        }
    }
    out
}

/// Eventos (con repeticiones expandidas) que se solapan con `[from, to]`, ordenados por inicio.
pub fn parse(text: &str, from: DateTime<Utc>, to: DateTime<Utc>) -> Result<Vec<Event>, IcsError> {
    if !text.contains("BEGIN:VCALENDAR") {
        return Err(IcsError::NotIcal);
    }
    let (from_ms, to_ms) = (from.timestamp_millis(), to.timestamp_millis());
    let mut raws: Vec<RawEvent> = vec![];
    let mut cur: Option<RawEvent> = None;
    for line in unfold(text) {
        match line.as_str() {
            "BEGIN:VEVENT" => cur = Some(RawEvent::default()),
            "END:VEVENT" => raws.extend(cur.take()),
            _ => {
                let (Some(ev), Some((name, params, value))) = (cur.as_mut(), split_prop(&line)) else { continue };
                match name.as_str() {
                    "UID" => ev.uid = value,
                    "SUMMARY" => ev.title = unescape(&value),
                    "DTSTART" => ev.start = parse_stamp(&value, &params),
                    "DTEND" => ev.end = parse_stamp(&value, &params),
                    "RRULE" => ev.rrule = Some(value),
                    "EXDATE" => ev.exdates.extend(value.split(',').filter_map(|v| parse_stamp(v, &params)?.ms())),
                    "RECURRENCE-ID" => ev.recurrence_id = parse_stamp(&value, &params).and_then(|s| s.ms()),
                    _ => {}
                }
            }
        }
    }
    let mut moved: HashMap<String, HashSet<i64>> = HashMap::new();
    for r in raws.iter().filter_map(|r| Some((r.uid.clone(), r.recurrence_id?))) {
        moved.entry(r.0).or_default().insert(r.1);
    }
    let mut out = vec![];
    for raw in &raws {
        let Some(start) = raw.start else { continue };
        let is_master = raw.recurrence_id.is_none();
        let rrule = if is_master { raw.rrule.as_deref() } else { None };
        // Margen de 32 días para eventos largos que empezaron antes del rango.
        for naive in expand(&start, rrule, from_ms - 32 * DAY_MS, to_ms) {
            let occ = start.at(naive);
            let Some(s_ms) = occ.ms() else { continue };
            if raw.exdates.contains(&s_ms) || (is_master && moved.get(&raw.uid).is_some_and(|m| m.contains(&s_ms))) {
                continue;
            }
            let e_ms = match raw.end {
                Some(end) if start.date_only => occ.at(naive + (end.naive - start.naive)).ms().unwrap_or(s_ms + DAY_MS),
                Some(end) => s_ms + (end.ms().unwrap_or(s_ms) - start.ms().unwrap_or(s_ms)).max(0),
                None if start.date_only => s_ms + DAY_MS,
                None => s_ms,
            };
            if e_ms >= from_ms && s_ms <= to_ms {
                out.push(Event { uid: raw.uid.clone(), title: raw.title.clone(), start: s_ms, end: e_ms, all_day: start.date_only });
            }
        }
    }
    out.sort_by_key(|e| e.start);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{Local, TimeZone};

    fn utc(y: i32, mo: u32, d: u32, h: u32, mi: u32) -> i64 {
        Utc.with_ymd_and_hms(y, mo, d, h, mi, 0).unwrap().timestamp_millis()
    }
    fn local(y: i32, mo: u32, d: u32) -> i64 {
        Local.with_ymd_and_hms(y, mo, d, 0, 0, 0).unwrap().timestamp_millis()
    }
    fn range() -> (DateTime<Utc>, DateTime<Utc>) {
        (Utc.with_ymd_and_hms(2026, 12, 1, 0, 0, 0).unwrap(), Utc.with_ymd_and_hms(2027, 1, 31, 0, 0, 0).unwrap())
    }
    fn cal(body: &str) -> String {
        format!("BEGIN:VCALENDAR\r\nVERSION:2.0\r\n{body}END:VCALENDAR\r\n")
    }

    #[test]
    fn utc_and_tzid_times() {
        let text = cal(concat!(
            "BEGIN:VEVENT\r\nUID:a\r\nSUMMARY:Reunión\r\nDTSTART:20261208T150000Z\r\nDTEND:20261208T160000Z\r\nEND:VEVENT\r\n",
            "BEGIN:VEVENT\r\nUID:b\r\nSUMMARY:Bogotá\r\nDTSTART;TZID=America/Bogota:20261209T090000\r\nDTEND;TZID=America/Bogota:20261209T100000\r\nEND:VEVENT\r\n",
        ));
        let (f, t) = range();
        let ev = parse(&text, f, t).unwrap();
        assert_eq!(ev.len(), 2);
        assert_eq!((ev[0].start, ev[0].end, ev[0].title.as_str()), (utc(2026, 12, 8, 15, 0), utc(2026, 12, 8, 16, 0), "Reunión"));
        assert_eq!(ev[1].start, utc(2026, 12, 9, 14, 0));
        assert!(!ev[1].all_day);
    }

    #[test]
    fn all_day_event() {
        let text = cal("BEGIN:VEVENT\r\nUID:c\r\nSUMMARY:Feriado\r\nDTSTART;VALUE=DATE:20261225\r\nDTEND;VALUE=DATE:20261226\r\nEND:VEVENT\r\n");
        let (f, t) = range();
        let ev = parse(&text, f, t).unwrap();
        assert_eq!(ev.len(), 1);
        assert!(ev[0].all_day);
        assert_eq!((ev[0].start, ev[0].end), (local(2026, 12, 25), local(2026, 12, 26)));
    }

    #[test]
    fn folded_lines_and_escapes() {
        let text = cal("BEGIN:VEVENT\r\nUID:d\r\nSUMMARY:Comprar pan\\, leche\r\n  y huevos\\nya\r\nDTSTART:20261210T120000Z\r\nEND:VEVENT\r\n");
        let (f, t) = range();
        let ev = parse(&text, f, t).unwrap();
        assert_eq!(ev[0].title, "Comprar pan, leche y huevos ya");
        assert_eq!(ev[0].end, ev[0].start);
    }

    #[test]
    fn weekly_rrule_with_byday_and_count() {
        // Lunes 7 dic 2026 10:00 UTC, lunes y miércoles, 4 veces.
        let text = cal("BEGIN:VEVENT\r\nUID:e\r\nSUMMARY:Gym\r\nDTSTART:20261207T100000Z\r\nDTEND:20261207T110000Z\r\nRRULE:FREQ=WEEKLY;BYDAY=MO,WE;COUNT=4\r\nEND:VEVENT\r\n");
        let (f, t) = range();
        let starts: Vec<i64> = parse(&text, f, t).unwrap().iter().map(|e| e.start).collect();
        assert_eq!(starts, vec![utc(2026, 12, 7, 10, 0), utc(2026, 12, 9, 10, 0), utc(2026, 12, 14, 10, 0), utc(2026, 12, 16, 10, 0)]);
    }

    #[test]
    fn daily_rrule_with_until_and_interval() {
        let text = cal("BEGIN:VEVENT\r\nUID:f\r\nSUMMARY:x\r\nDTSTART:20261201T080000Z\r\nRRULE:FREQ=DAILY;INTERVAL=2;UNTIL=20261207T235959Z\r\nEND:VEVENT\r\n");
        let (f, t) = range();
        assert_eq!(parse(&text, f, t).unwrap().len(), 4); // 1, 3, 5, 7
    }

    #[test]
    fn old_daily_rule_without_until_still_shows_today() {
        // Diario desde 2019: más de 2000 repeticiones antes del rango.
        let text = cal("BEGIN:VEVENT
UID:old
SUMMARY:Diario
DTSTART:20190101T090000Z
RRULE:FREQ=DAILY
END:VEVENT
");
        let (f, t) = range();
        let ev = parse(&text, f, t).unwrap();
        assert!(!ev.is_empty());
        assert!(ev.iter().all(|e| e.start >= f.timestamp_millis() && e.start <= t.timestamp_millis()));
    }

    #[test]
    fn old_rule_with_count_counts_from_dtstart() {
        // 10 veces desde 2019: ya terminó, no aparece en 2026.
        let text = cal("BEGIN:VEVENT
UID:c10
SUMMARY:x
DTSTART:20190101T090000Z
RRULE:FREQ=DAILY;COUNT=10
END:VEVENT
");
        let (f, t) = range();
        assert!(parse(&text, f, t).unwrap().is_empty());
    }

    #[test]
    fn exdate_skips() {
        let text = cal("BEGIN:VEVENT\r\nUID:g\r\nSUMMARY:x\r\nDTSTART:20261201T080000Z\r\nRRULE:FREQ=DAILY;COUNT=3\r\nEXDATE:20261202T080000Z\r\nEND:VEVENT\r\n");
        let (f, t) = range();
        let starts: Vec<i64> = parse(&text, f, t).unwrap().iter().map(|e| e.start).collect();
        assert_eq!(starts, vec![utc(2026, 12, 1, 8, 0), utc(2026, 12, 3, 8, 0)]);
    }

    #[test]
    fn recurrence_id_replaces_instance() {
        let text = cal(concat!(
            "BEGIN:VEVENT\r\nUID:h\r\nSUMMARY:Clase\r\nDTSTART:20261201T080000Z\r\nRRULE:FREQ=DAILY;COUNT=2\r\nEND:VEVENT\r\n",
            "BEGIN:VEVENT\r\nUID:h\r\nRECURRENCE-ID:20261202T080000Z\r\nSUMMARY:Clase movida\r\nDTSTART:20261202T100000Z\r\nEND:VEVENT\r\n",
        ));
        let (f, t) = range();
        let ev = parse(&text, f, t).unwrap();
        let titles: Vec<&str> = ev.iter().map(|e| e.title.as_str()).collect();
        assert_eq!(titles, vec!["Clase", "Clase movida"]);
        assert_eq!(ev[1].start, utc(2026, 12, 2, 10, 0));
    }

    #[test]
    fn outside_range_filtered() {
        let text = cal("BEGIN:VEVENT\r\nUID:i\r\nSUMMARY:x\r\nDTSTART:20250101T080000Z\r\nEND:VEVENT\r\n");
        let (f, t) = range();
        assert!(parse(&text, f, t).unwrap().is_empty());
    }

    #[test]
    fn html_is_not_ical() {
        let (f, t) = range();
        assert_eq!(parse("<!DOCTYPE html><html>Login</html>", f, t), Err(IcsError::NotIcal));
    }
}

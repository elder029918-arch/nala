# Nala fase 6 — Clima, horas de oración y widgets — Plan de implementación

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Tres páginas nuevas en el notch: **Clima** (Open-Meteo, ubicación de Windows o ciudad buscada), **Oración** (horas calculadas en el PC con 13 métodos, aviso con sonido y pausa de música; apagada por defecto) y **Widgets** (dos a elegir entre batería, agua, tareas, esta semana, próxima oración, foco, reloj mundial, luna, cuenta atrás y cielo).

**Architecture:** Todo el cálculo es TS puro y probado: horas de oración (algoritmo clásico de ángulos solares), fase lunar, cuenta atrás (Ramadán/Eid con el calendario `islamic-umalqura` de `Intl`), color del cielo y textos del clima por código WMO. Rust solo hace red y sistema: búsqueda de ciudades y pronóstico en Open-Meteo con caché de 30 min (store interno `weather`), y "usar mi ubicación" con `Windows.Devices.Geolocation`. Los avisos de oración entran en el bucle de recordatorios existente.

**Tech Stack:** Tauri 2, Svelte 5, `windows` 0.62 (+ `Devices_Geolocation`), `ureq` 3, `Intl` (ICU completo en WebView2 y Node).

**Spec:** `docs/superpowers/specs/2026-12-07-nala-design.md` (§5.10, §3 Clima y Horas de oración, §8 pruebas)

## Global Constraints

- Ubicación en ajustes: `location: { name, country, lat, lon, timezone } | null` (timezone IANA). La comparten clima, oración, cielo y "próxima oración". Sin ubicación, cada página muestra "Elige tu ciudad en Ajustes → Clima" con un botón que abre esa sección.
- "Usar mi ubicación": `Geolocator` con 10 s de espera; nombre "Mi ubicación", timezone = la del PC. Si Windows la niega: "Activa la ubicación en Configuración de Windows → Privacidad → Ubicación, o busca tu ciudad".
- Privacidad: lat/lon se redondean a 2 decimales antes de enviarlas; nunca se registran en logs. User-Agent `Nala/0.6`. Solo Open-Meteo recibe la ubicación.
- Open-Meteo: búsqueda `https://geocoding-api.open-meteo.com/v1/search?name=<q>&count=5&language=es&format=json`; pronóstico `https://api.open-meteo.com/v1/forecast?latitude=..&longitude=..&current=temperature_2m,apparent_temperature,weather_code,is_day,wind_speed_10m&daily=weather_code,temperature_2m_max,temperature_2m_min,sunrise,sunset&timezone=auto&forecast_days=4` (+ `&temperature_unit=fahrenheit` si la unidad es °F). Caché 30 min por ubicación+unidad; sin red se usa la caché con "Actualizado hace X"; sin red ni caché: "Sin conexión; el clima se actualizará solo".
- Clima en pantalla: icono + texto en español por código WMO (0 Despejado, 1–3 Poco/Parcial/Nublado, 45/48 Niebla, 51–57 Llovizna, 61–67 Lluvia, 71–77 Nieve, 80–82 Chubascos, 85–86 Chubascos de nieve, 95–99 Tormenta), temperatura actual y sensación, viento, y 3 días siguientes (máx/mín).
- Oración — métodos (fajr°/isha° o min tras maghrib): MWL 18/17 · ISNA 15/15 · Umm al-Qura 18.5/+90 min · Egipto 19.5/17.5 · Karachi 18/18 · Kemenag 20/18 · JAKIM 20/18 · MUIS 20/18 · Diyanet 18/17 · UOIF 12/12 · Teherán 17.7/14 (maghrib 4.5°) · Rusia 16/15 · Golfo/Dubái 18.2/18.2. Asr: Shafi (sombra 1, por defecto) o Hanafi (2). Latitudes altas sin ángulo alcanzable: regla de "séptimo de la noche" (nunca NaN).
- Oración — ajustes: `prayer: { method: 'mwl', asr: 'shafi', remind: 'atTime' | 'tenBefore' | 'off', sound: true, pauseMusic: false }`. Aviso "Es la hora de {nombre}" / "{nombre} en 10 min" (Fajr, Dhuhr, Asr, Maghrib, Isha; el amanecer se muestra pero no avisa). Pausar música solo si `media.playing`.
- Horas mostradas en la timezone de la ubicación (`Intl.DateTimeFormat` con `timeZone`), formato 24 h `HH:mm`.
- Páginas: `weather` 🌤️ "Clima", `prayer` 🕌 "Oración" (apagada por defecto), `widgets` 🧩 "Widgets". Orden por defecto: chat, music, pomodoro, todo, water, calendar, weather, widgets, prayer(off), shelf, home. Una instalación existente recibe las páginas nuevas al final **con su valor por defecto** (prayer sigue apagada).
- Widgets — ajustes: `widgets: { slots: [WidgetKind, WidgetKind], clocks: [tz, tz], countdown: { target: 'newYear' | 'christmas' | 'ramadan' | 'eidFitr' | 'eidAdha' | 'custom', date: 'YYYY-MM-DD', label } }`. Por defecto `['sky', 'battery']`, relojes `America/New_York` y `Europe/Madrid`, cuenta atrás `newYear`. `WidgetKind`: battery, water, tasks, week, prayer, focus, clocks, moon, countdown, sky.
- "Esta semana": eventos del calendario que quedan desde hoy hasta el fin de semana (según `calendar.weekStart`) y tareas hechas esta semana.
- Cuenta atrás: "{n} días" / "Mañana" / "¡Hoy!"; las fechas islámicas con `islamic-umalqura`.
- Cielo: fecha, icono y temperatura, y fondo degradado según la hora relativa al amanecer/atardecer de la ubicación (noche, alba, día, ocaso).

## Review Focus

- Latitudes altas en verano (Oslo 59.9° en junio, Reikiavik 64.1°): Fajr/Isha no alcanzan el ángulo → hora por la regla del séptimo, nunca "NaN" ni "Invalid Date".
- Ubicación en otra zona horaria que el PC (p. ej. PC en Madrid, ciudad Makkah): horas y avisos en el instante correcto; mostradas en la hora de la ciudad.
- Sin red al iniciar y sin caché: páginas con mensaje, sin bucles de reintento cada segundo (reintento a los 5 min o al volver la red).
- Día objetivo de la cuenta atrás = hoy, fecha propia ya pasada este año (salta al año siguiente) y 29 de febrero.
- Tras suspender el PC, avisos de oración vencidos hace más de 60 min no suenan (mismo `STALE_MS`); la música solo se pausa si sonaba.

---

### Task 1: Cálculos puros (oración, luna, cuenta atrás, cielo, clima)

**Files:** Create `src/features/prayer/times.ts` (+ `.test.ts`), `src/features/widgets/moon.ts`, `countdown.ts`, `sky.ts` (+ tests), `src/features/weather/codes.ts` (+ test).

**Interfaces (Produces):**
- `type PrayerMethod = 'mwl'|'isna'|'ummAlQura'|'egypt'|'karachi'|'kemenag'|'jakim'|'muis'|'diyanet'|'uoif'|'tehran'|'russia'|'gulf'`; `PRAYER_METHODS: { id, label }[]` (etiquetas en español).
- `prayerTimes(date: Date /* día civil en tz */, lat: number, lon: number, tz: string, method: PrayerMethod, asr: 'shafi'|'hanafi'): { fajr, sunrise, dhuhr, asr, maghrib, isha: number /* ms UTC */ }`.
- `nextPrayer(nowMs, lat, lon, tz, method, asr): { name: PrayerName, at: number }` (salta a Fajr de mañana tras Isha). `formatInTz(ms, tz): 'HH:mm'`.
- `moonPhase(ms): { fraction: number /* 0..1 */, name: string, icon: string }` (8 nombres: Luna nueva, Creciente, Cuarto creciente, Gibosa creciente, Luna llena, Gibosa menguante, Cuarto menguante, Menguante).
- `nextTarget(nowMs, cfg: CountdownCfg, tz): { date: string /* YYYY-MM-DD */, days: number, label: string }`; `countdownText(days): string`.
- `skyPhase(nowMs, sunrise, sunset): 'night'|'dawn'|'day'|'dusk'` (alba/ocaso = ±45 min) y `SKY_GRADIENT: Record<phase, string>`.
- `weatherInfo(code: number, isDay: boolean): { text: string, icon: string }`.

- [ ] Tests (fallan primero):
  - Makkah (21.4225, 39.8262, `Asia/Riyadh`) 2024-01-01 Umm al-Qura: dhuhr `12:24` ±3 min, maghrib `17:52` ±3 min, isha = maghrib + 90 min exacto.
  - Londres 2024-03-20 MWL: sunrise < dhuhr < maghrib y dhuhr ≈ punto medio de sunrise/sunset (±2 min); Hanafi asr > Shafi asr; ISNA fajr > MWL fajr.
  - Oslo (59.91, 10.75, `Europe/Oslo`) 2024-06-21 MWL y Reikiavik 2024-06-21: las 6 horas son números finitos y en orden.
  - Makkah con PC en otra zona: `formatInTz(dhuhr, 'Asia/Riyadh')` no depende de `process.env.TZ` (test con TZ distinto).
  - `nextPrayer` a las 23:00 tras Isha → `fajr` de mañana.
  - `moonPhase(Date.UTC(2024,3,8,18,21))` → 'Luna nueva'; `Date.UTC(2024,3,23,23,49)` → 'Luna llena'.
  - Cuenta atrás desde 2025-01-15: `ramadan` → `2025-03-01`, `eidFitr` → `2025-03-30`, `eidAdha` → `2025-06-06`; desde 2025-12-26 `christmas` → `2026-12-25`; `newYear` el 31-12 → `Mañana`; día objetivo hoy → `¡Hoy!`; `custom` 02-29 desde 2025-03-01 → `2028-02-29`.
  - `skyPhase` 20 min antes del amanecer → `dawn`; mediodía → `day`.
  - `weatherInfo(0,true)` → Despejado ☀️; `(0,false)` → Despejado 🌙; `(95,…)` → Tormenta; código desconocido → "—".
- [ ] Commit `feat: horas de oración, luna, cuenta atrás y cielo`.

### Task 2: Ubicación, clima y ajustes (Rust)

**Files:** Create `src-tauri/src/weather.rs`, `src-tauri/src/location.rs`; Modify `settings.rs`, `src/lib/settings.ts`, `store.rs` (INTERNAL += `weather`), `lib.rs`, `Cargo.toml` (`Devices_Geolocation`, `Foundation`).

**Interfaces (Produces):**
- Ajustes Rust/TS (camelCase): `location: Option<Location>`, `weather: { unit: 'c'|'f' }`, `prayer: PrayerSettings`, `widgets: WidgetSettings` (Global Constraints). `sanitize`: método/kind desconocido → defecto (serde con `#[serde(other)]` o validación), lat ∈ [-90,90], lon ∈ [-180,180] o `location = None`, timezone vacía → None; páginas registradas que falten se añaden al final con su `enabled` por defecto.
- `#[tauri::command] async fn weather_search(query: String) -> Result<Vec<Location>, String>` (vacío si < 2 letras).
- `#[tauri::command] async fn weather_get(force: bool) -> Result<Forecast, String>`; `Forecast { current: { temp, feels, code, isDay, wind }, daily: [{ date, code, max, min, sunrise, sunset }], unit, fetchedAt, stale: bool }`.
- `#[tauri::command] async fn locate_me() -> Result<Location, String>` (mensajes de Global Constraints).
- Puras con tests: `round2(f64)`, `forecast_url(lat, lon, unit)`, `parse_search(json) -> Vec<Location>`, `parse_forecast(json, unit, now) -> Forecast`, `cache_fresh(saved_at, now)` (30 min).

- [ ] Tests Rust (fallan primero): `forecast_url` con lat/lon redondeadas a 2 decimales y unidad °F; `parse_search` con JSON de ejemplo (nombre, país, timezone; resultados sin timezone se descartan; sin `results` → vacío); `parse_forecast` de ejemplo (4 días, sunrise/sunset); `cache_fresh` a 29 y 31 min; sanitize: `location` con lat 200 → None, `prayer.method` desconocido → `mwl`, ajustes antiguos sin `weather`/`prayer`/`widgets` cargan los defectos, páginas: lista antigua de 8 → recibe weather, widgets y prayer(enabled=false) al final; orden por defecto completo (11 ids).
- [ ] Commit `feat: ubicación y clima de Open-Meteo`.

### Task 3: Páginas Clima, Oración y Widgets, ajustes y avisos

**Files:** Create `src/features/weather/store.ts`, `src/pages/weather/WeatherPage.svelte`, `src/pages/prayer/PrayerPage.svelte`, `src/pages/widgets/WidgetsPage.svelte` + `src/pages/widgets/<Kind>.svelte` (uno por widget o un componente con `{#if}`), `src/settings/sections/WeatherSection.svelte`, `PrayerSection.svelte`, `WidgetsSection.svelte`; Modify `pages/meta.ts`, `pages/index.ts`, `features/reminders.ts` (+ test), `features/reminderLoop.ts`, `settings/SettingsApp.svelte`, `i18n/es.ts`, `pages/order.test.ts`.

**Interfaces:**
- Consumes: Task 1 (todas), Task 2 (`weather_get`, `weather_search`, `locate_me`, ajustes).
- `weather` store: `{ forecast: Forecast | null, error: string | null, loading }`, `refreshWeather(force)`: al iniciar, cada 30 min, al cambiar ubicación/unidad; tras error reintenta a los 5 min (nunca cada tick).
- `prayerReminders({ cfg, now, fired }): Reminder[]` en `reminders.ts` (id `prayer:<YYYY-MM-DD>:<name>:<at|pre>`), incluido en `dueReminders`; `kindOf` → sonido `event`; si `cfg.prayer.pauseMusic` y `media.playing` y es aviso "a la hora" → `mediaControl('playPause')`.
- Ajustes: "Clima" (buscar ciudad con resultados en lista, "Usar mi ubicación", ubicación actual, °C/°F); "Oración" (método, Asr, aviso: a la hora / 10 min antes / no avisar, sonido, pausar música); "Widgets" (dos selectores, dos zonas horarias de una lista corta con búsqueda en `Intl.supportedValuesOf('timeZone')`, cuenta atrás con fecha y nombre propios).
- [ ] Tests (fallan primero): `prayerReminders` avisa una vez a la hora de Dhuhr, "10 min antes" con `tenBefore`, nada con `off` o sin ubicación, no avisa el amanecer, ignora vencidos > 60 min; `orderedPages` con prayer desactivada no la muestra; `registry`/`order` incluyen las 11 páginas.
- [ ] Verificación manual en el PC: buscar ciudad, "usar mi ubicación", clima sin red, página Oración activada desde Ajustes → Páginas.
- [ ] Commit `feat: páginas de clima, oración y widgets`.

### Task 4: Release 0.6.0

- [ ] Versión 0.6.0 (package.json, Cargo.toml, tauri.conf.json, User-Agent), README (Fase 6; red: Open-Meteo recibe la ubicación redondeada; oración se calcula sin red; créditos Open-Meteo).
- [ ] `npm run release` verde. Commit `chore: release 0.6.0 (fase 6)`.

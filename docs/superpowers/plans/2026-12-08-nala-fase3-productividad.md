# Nala · Fase 3 (Pomodoro, tareas, agua y calendario) — Plan de implementación

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Un `NalaSetup.exe` 0.3.0 con páginas de Pomodoro, Tareas (con eventos del día) y Agua,
calendario iCal con vista de mes/semana y recordatorios, sonidos de recordatorio y anillo de estado
de agua o tareas.

**Architecture:** La lógica de cada función es TypeScript puro con tests (Vitest) y vive en la
webview permanente del notch, que dispara recordatorios con un único "reloj de recordatorios" de 1 s.
Rust aporta un almacén JSON genérico en `%APPDATA%\Nala\data\` y la descarga + análisis de iCal
(puro, con tests). Los avisos reutilizan la cola de toasts de la fase 2.

**Tech Stack:** lo de las fases 1–2 + `chrono` y `chrono-tz` (iCal con zonas horarias) en Rust;
WebAudio para los sonidos (sin archivos de audio).

**Spec:** `docs/superpowers/specs/2026-12-07-nala-design.md` (§5.1 anillo y sonidos, §5.3 Pomodoro,
§5.4 Tareas, §5.5 Agua, §5.6 Calendario, §6 fase 3).

## Global Constraints

- Todas las de las fases 1–2 siguen vigentes (datos en `%APPDATA%\Nala\`, textos en `es.ts`, nada
  de Nusa, sin telemetría, CPU ≈ 0 % en reposo, avisos nunca sobre pantalla completa).
- Rama `feat/fase3`, creada desde `feat/fase2`.
- Red nueva de esta fase: solo la URL iCal que pegue Elder (nunca se registra en logs).
- Pomodoro por defecto: foco 25, descanso corto 5, largo 15 min; 4 sesiones por ronda.
- Agua: meta 1500–3000 ml (por defecto 2000), botella por defecto 500 ml, horas activas por defecto 9–21.
- Tareas: aviso al empezar y X min antes de que acabe el tiempo, X ∈ {5, 10, 15} (por defecto 10).
- Calendario: semana empieza en lunes o domingo (por defecto lunes); refresco cada 15 min;
  reintento con espera 1, 2, 5, 10 min si falla; aviso por defecto 10 min antes.
- Un día "de hoy" se calcula en hora local.

## Review Focus

1. **El PC se suspende o Nala se cierra a mitad de un Pomodoro o con un recordatorio pendiente** →
   al volver, el Pomodoro sigue con el tiempo real transcurrido (basado en marcas de tiempo, no en
   ticks) y los recordatorios vencidos durante la suspensión se avisan una sola vez, no en ráfaga.
   Test en Task 2 (`resume_after_sleep_uses_wall_clock`) y Task 6 (`overdue_reminders_fire_once`).
2. **Cambio de día con la app abierta** (medianoche) → "tareas hechas hoy", "agua de hoy" y "foco de
   hoy" se reinician; los 7 días guardan el día anterior. Tests en Tasks 2–4 (`*_resets_at_midnight`).
3. **iCal con zona horaria, eventos de todo el día y repetición semanal** → se muestran a la hora
   local correcta; un evento repetido aparece en cada día que toca. Test en Task 5.
4. **URL iCal inválida, sin red o que devuelve HTML** → mensaje claro en Ajustes ("No se pudo leer
   el calendario"), reintento con espera, sin bloquear el notch. Test en Task 5 (`html_is_not_ical`).
5. **Datos guardados corruptos o de otra versión** → se arranca vacío para esa función con copia
   `.bak`, sin afectar a las demás. Test en Task 1 (`corrupt_data_backed_up`).

---

### Task 1: Almacén de datos y ajustes de la fase

**Files:**
- Create: `src-tauri/src/store.rs`, `src/lib/persisted.ts`
- Modify: `src-tauri/src/settings.rs`, `src/lib/settings.ts`, `src-tauri/src/lib.rs`

**Interfaces:**
- Produces:
  - Rust: `load_data(name: String) -> serde_json::Value` (`null` si no existe) y
    `save_data(name: String, value: serde_json::Value)`; `name` ∈ {`todos`, `water`, `pomodoro`,
    `calendar`} (otro nombre → error). Archivo `%APPDATA%\Nala\data\<name>.json`, escritura
    atómica, BOM tolerado, corrupto → `.bak` + `null`.
  - TS: `persisted<T>(name, initial: T, migrate?: (raw: unknown) => T): Writable<T> & { ready: Promise<void> }`
    que carga al crearse y guarda con 500 ms de retardo tras cada cambio.
  - Ajustes (Rust y TS, camelCase): `ring: 'battery' | 'water' | 'tasks' | 'none'`,
    `reminderSounds: bool` (true),
    `pomodoro: { focusMin: 25, shortMin: 5, longMin: 15, sessionsPerRound: 4 }` (1–120, 1–60, 1–60, 2–8),
    `water: { enabled: true, goalMl: 2000, bottleMl: 500, startHour: 9, endHour: 21 }`
    (goal 1500–3000, bottle 100–2000, horas 0–23 y `endHour > startHour`, si no 9–21),
    `todo: { reminderLeadMin: 10 }` (5/10/15, al más cercano),
    `calendar: { icalUrl: "", weekStart: "monday" | "sunday", reminderMin: 10 }` (0–120),
    `pages` por defecto añade `pomodoro`, `todo`, `water` y `calendar` tras `music`.

- [ ] **Step 1: Tests Rust** `store.rs`: `missing_is_null`, `roundtrip`, `corrupt_data_backed_up`,
  `unknown_name_rejected`. `settings.rs`: `pomodoro_clamped`, `water_hours_fixed_when_inverted`,
  `todo_lead_snaps`, `ring_accepts_water_and_tasks`.
- [ ] **Step 2: Correr** → FAIL; implementar; → PASS.
- [ ] **Step 3: Test TS** `persisted.test.ts` (con `invoke` simulado): `loads_initial_then_saved_value`,
  `debounces_saves`, `migrate_handles_garbage`. → FAIL; implementar; → PASS.
- [ ] **Step 4:** commit `feat: almacén de datos y ajustes de la fase 3`.

### Task 2: Pomodoro

**Files:** Create `src/features/pomodoro/model.ts`, `model.test.ts`, `src/pages/pomodoro/PomodoroPage.svelte`

**Interfaces:**
- Produces: `type Phase = 'idle' | 'focus' | 'short' | 'long'`;
  `PomoState { phase, endsAt: number | null, pausedLeftMs: number | null, session: number, focusLog: Record<string, number> /* 'YYYY-MM-DD' → ms */ }`;
  funciones puras `start(s, cfg, now)`, `pause(s, now)`, `resume(s, now)`, `stop(s)`,
  `tick(s, cfg, now): { state, finished: Phase | null }` (al acabar foco suma al `focusLog` del día
  y pasa a descanso corto, o largo cada `sessionsPerRound`; al acabar descanso queda en `idle` con
  la siguiente sesión preparada), `leftMs(s, now)`, `focusToday(s, now)`.

- [ ] **Step 1: Tests**: `start_sets_focus_end`, `pause_and_resume_keep_remaining`,
  `focus_end_goes_to_short_break`, `fourth_focus_goes_to_long_break`,
  `resume_after_sleep_uses_wall_clock` (un `tick` 2 h después termina el foco una sola vez),
  `focus_today_resets_at_midnight`.
- [ ] **Step 2:** FAIL → implementar → PASS.
- [ ] **Step 3:** Página: tiempo restante grande, fase, puntos de sesión, botones
  Empezar/Pausar/Reanudar/Parar, "Foco de hoy: 1 h 15 min". Estado en `persisted('pomodoro')`.
  Registrar página `pomodoro` (⏱️). Commit `feat: página de Pomodoro`.

### Task 3: Tareas

**Files:** Create `src/features/todo/model.ts`, `model.test.ts`, `src/pages/todo/TodoPage.svelte`

**Interfaces:**
- Produces: `Todo { id: string, text: string, done: boolean, doneAt: number | null, start: number | null /* ms */, end: number | null }`;
  `add(list, text, start?, end?)`, `edit(list, id, patch)`, `toggle(list, id, now)`, `remove(list, id)`,
  `doneToday(list, now): number`, `todayList(list, now)` (sin hora o de hoy, pendientes primero).

- [ ] **Step 1: Tests**: `add_trims_and_ignores_empty`, `toggle_sets_done_at`, `edit_changes_text_and_times`,
  `done_today_counts_only_today`, `done_today_resets_at_midnight`, `today_list_orders_pending_first`.
- [ ] **Step 2:** FAIL → implementar → PASS.
- [ ] **Step 3:** Página: campo para añadir (Enter), lista con casilla, editar al doble clic, hora
  opcional (inicio–fin), borrar; debajo "Eventos de hoy" del calendario (Task 5) si hay URL.
  Registrar `todo` (✅). Commit `feat: página de tareas`.

### Task 4: Agua

**Files:** Create `src/features/water/model.ts`, `model.test.ts`, `src/pages/water/WaterPage.svelte`

**Interfaces:**
- Produces: `WaterState { log: Record<string, number> /* día → ml */, snoozedUntil: number | null, lastReminder: number | null }`;
  `drink(s, ml, now)` ("Bebí" = media botella), `refill(s, bottleMl, now)` ("Rellené" = botella
  entera), `snooze(s, now)` (+30 min), `today(s, now)`, `last7(s, now): {day, ml}[]`,
  `bestDay(s, now)`, `nextReminder(s, cfg, now): number | null` (intervalo = horas activas ÷
  número de botellas para la meta; nada fuera de horas, con meta cumplida o pospuesto).

- [ ] **Step 1: Tests**: `drink_adds_today`, `water_resets_at_midnight`, `last7_fills_missing_days_with_zero`,
  `best_day_of_week`, `reminders_spread_over_active_hours` (meta 2000, botella 500, 9–21 → cada 3 h),
  `no_reminder_outside_hours_or_goal_met`, `snooze_delays_30_min`.
- [ ] **Step 2:** FAIL → implementar → PASS.
- [ ] **Step 3:** Página: vaso que se llena, "1,2 / 2 L", botones Bebí / Rellené / Posponer, barras
  de 7 días y mejor día. Registrar `water` (💧). Commit `feat: página de agua`.

### Task 5: Calendario iCal

**Files:** Create `src-tauri/src/calendar/mod.rs`, `src-tauri/src/calendar/ics.rs`,
`src/features/calendar/model.ts`, `model.test.ts`, `src/pages/calendar/CalendarPage.svelte`

**Interfaces:**
- Produces:
  - Rust puro `ics.rs`: `parse(text: &str, from: DateTime<Utc>, to: DateTime<Utc>) -> Result<Vec<Event>, IcsError>`
    con `Event { uid, title, start: i64 /* unix ms */, end: i64, all_day: bool }`; soporta
    `DTSTART`/`DTEND` con `TZID`, UTC (`Z`) y `VALUE=DATE`, líneas plegadas, escapes `\,` `\n`,
    `RRULE` con `FREQ=DAILY|WEEKLY|MONTHLY|YEARLY`, `INTERVAL`, `COUNT`, `UNTIL`, `BYDAY` (semanal)
    y `EXDATE`. Sin `BEGIN:VCALENDAR` → `IcsError::NotIcal`.
  - Comando `calendar_events() -> CalendarPayload { events: Vec<Event>, error: Option<String>, updatedAt: i64 }`
    (ventana: hoy −7 días a +42 días) y evento `nala://calendar`; hilo que descarga cada 15 min o
    al cambiar `icalUrl`, reintento 1/2/5/10 min; `webcal://` se cambia a `https://`.
  - TS: `monthGrid(year, month, weekStart): Date[][]`, `weekDays(date, weekStart): Date[]`,
    `eventsOn(events, day): Event[]`.

- [ ] **Step 1: Tests Rust**: `utc_and_tzid_times`, `all_day_event`, `folded_lines_and_escapes`,
  `weekly_rrule_with_byday_and_count`, `exdate_skips`, `html_is_not_ical`.
- [ ] **Step 2: Tests TS**: `month_grid_monday_start`, `month_grid_sunday_start`, `week_days`,
  `events_on_includes_multi_day`.
- [ ] **Step 3:** FAIL → implementar → PASS (ambos).
- [ ] **Step 4:** Página: mes o semana (alternar), día de hoy marcado, puntos en días con eventos,
  lista del día elegido. Registrar `calendar` (📅). Commit `feat: calendario iCal con vista de mes y semana`.

### Task 6: Recordatorios, sonidos, anillo y ajustes

**Files:** Create `src/features/reminders.ts`, `reminders.test.ts`, `src/lib/sound.ts`,
`src/settings/sections/{PomodoroSection,TodoSection,WaterSection,CalendarSection}.svelte`
Modify: `src/notch/Notch.svelte` (anillo), `src/pages/home/HomePage.svelte`, `src/notch/toastStore.ts`,
`src/App.svelte`, `src/settings/SettingsApp.svelte`, `src/settings/sections/General.svelte`, `src/pages/meta.ts`, `src/lib/i18n/es.ts`

**Interfaces:**
- Consumes: modelos de Tasks 2–5, `push` de toasts.
- Produces: `dueReminders(input: { todos, events, water, pomodoro, cfg, now, fired: Set<string> }): Reminder[]`
  con `Reminder { id: string /* único: "todo-start:<id>", "todo-end:<id>", "event:<uid>:<start>", "water:<hora>", "pomo:<fase>:<endsAt>" */, icon, text }`;
  cada `id` se avisa una vez (los ya avisados están en `fired`, guardado en `persisted`); los
  vencidos hace más de 1 h no se avisan (tras una suspensión larga solo el más reciente de cada
  tipo). `chime(kind)` con WebAudio si `reminderSounds`.

- [ ] **Step 1: Tests**: `todo_start_and_before_end`, `event_reminder_minutes_before`,
  `water_reminder_when_due`, `pomodoro_finish_reminder`, `overdue_reminders_fire_once`,
  `old_overdue_skipped`.
- [ ] **Step 2:** FAIL → implementar → PASS.
- [ ] **Step 3:** Reloj de 1 s en `App.svelte` que llama a `dueReminders` y empuja toasts
  ("¡Foco terminado! Toca descansar", "Descanso terminado", "Empieza: {tarea}", "Quedan {n} min:
  {tarea}", "Hora de beber agua", "{evento} en {n} min"). Anillo: `water` (agua de hoy / meta) y
  `tasks` (hechas hoy / total de hoy). Secciones de Ajustes con los campos de Task 1 y "Sonidos de
  recordatorio" en General. `npm run check` limpio. Commit `feat: recordatorios, sonidos y anillo de agua o tareas`.

### Task 7: Release 0.3.0

- [ ] **Step 1:** versión 0.3.0 en `package.json`, `tauri.conf.json`, `Cargo.toml`; README (funciones
  de la fase 3; red: URL iCal). `npm run release` → tests PASS y `release/NalaSetup.exe`.
- [ ] **Step 2:** commit `chore: release 0.3.0 (fase 3)`. Aceptación con Elder al final de la fase 5.

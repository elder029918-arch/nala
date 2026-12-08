# Nala · Fase 2 (música, letras, páginas, HUD y avisos) — Plan de implementación

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Un `NalaSetup.exe` donde el notch muestra lo que suena (carátula, título, progreso,
controles), letras sincronizadas con píldora en vivo, páginas ordenables con iconos, e indicadores
propios de volumen, brillo, Bloq Mayús, idioma de teclado, batería, Wi‑Fi y auriculares Bluetooth.

**Architecture:** Igual que la fase 1: servicios Rust que sondean Windows y emiten eventos
(`nala://media`, `nala://hud`, `nala://alert`); la decisión vive en funciones puras con tests; los
envoltorios de Windows son finos y se verifican a mano. El frontend añade la página de música, la
píldora de letra, la cola de avisos (toasts) y tres secciones de Ajustes.

**Tech Stack:** lo de la fase 1 + crate `windows` (WinRT `Media_Control`, `Networking_Connectivity`;
Win32 audio/COM) + `ureq` (HTTP bloqueante con rustls, para LRCLIB) + `wmi` (brillo) + `base64`.

**Spec:** `docs/superpowers/specs/2026-12-07-nala-design.md` (§5.1 páginas/iconos/fecha y hora,
§5.2 música y letras, §5.11 HUD y avisos, §6 fase 2, §6b HUD junto al de Windows).

## Global Constraints

- Todas las de la fase 1 siguen vigentes (Windows 10/11 x64, `com.elder.nala`, datos en
  `%APPDATA%\Nala\`, textos en `src/lib/i18n/es.ts`, nada de Nusa, sin telemetría, una sola webview
  permanente, CPU ≈ 0 % en reposo).
- Rama: `feat/fase2`, creada desde `feat/fase1`.
- Única red de esta fase: LRCLIB (`https://lrclib.net/api/get` y `/api/search`), con
  `User-Agent: Nala/0.2` (sin datos personales). Respuestas cacheadas en `%APPDATA%\Nala\lyrics\`.
- Sondeos: media 1 s (más los eventos de WinRT si están disponibles); HUD volumen/Bloq
  Mayús/idioma 250 ms; brillo 1 s; red 3 s; dispositivo de audio 2 s.
- "Mostrar letras antes": 0 / 300 / 600 / 1000 ms (cualquier otro valor se ajusta al más cercano).
- El HUD de Nala aparece junto al de Windows; no se intenta ocultar el nativo.
- Nada de avisos ni HUD mientras hay una app a pantalla completa y `hideInFullscreen` está activo.
- Commits terminan con `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.

## Fuera de esta fase (a propósito)

- Anillo de agua/tareas y sonidos de recordatorio: fase 3.
- Pausar la música a la hora de oración: fase 6.
- Notificaciones de Windows y página "Hoy": fase 7.

## Review Focus

1. **Nada suena, la app de música se cierra a mitad de canción o no informa progreso** (navegador
   sin timeline) → el notch cerrado vuelve al reloj/notch mínimo sin título viejo; la barra de
   progreso se oculta si `durationMs == 0`. Test en Task 2 (`snapshot_none_when_no_session`,
   `progress_hidden_without_duration`).
2. **LRCLIB sin red, 404, canción instrumental o solo letra sin sincronizar** → no hay píldora de
   letra, la página dice "Sin letra", y no se reintenta en bucle (resultado negativo cacheado por
   canción durante la sesión). Test en Task 3 (`negative_result_is_cached`, `plain_lyrics_ignored`).
3. **Tecla de volumen mantenida** (decenas de cambios por segundo) → un único HUD que se actualiza
   en su sitio, no una pila de avisos. Test en Task 6 (`same_kind_replaces_in_place`).
4. **PC sin control de brillo** (monitor externo, WMI falla) → el HUD de brillo se desactiva solo,
   sin errores repetidos en el log ni CPU extra (deja de consultar tras 3 fallos seguidos). Test en
   Task 5 (`brightness_disabled_after_three_failures`).
5. **Evento a pantalla completa o con el notch abierto** → a pantalla completa se descarta; con el
   notch abierto se muestra como franja arriba del contenido sin cerrar la página. Test en Task 6
   (`dropped_in_fullscreen`).

---

### Task 1: Páginas ordenables, iconos y ajustes nuevos

**Files:**
- Modify: `src-tauri/src/settings.rs`, `src/lib/settings.ts`, `src/pages/registry.ts`,
  `src/notch/Notch.svelte`, `src/settings/SettingsApp.svelte`, `src/settings/sections/General.svelte`,
  `src/lib/i18n/es.ts`
- Create: `src/pages/order.ts`, `src/pages/order.test.ts`, `src/settings/sections/PagesSection.svelte`

**Interfaces:**
- Produces (Rust y TS, camelCase):
  - `PageEntry { id: String, enabled: bool }`; `Settings.pages: Vec<PageEntry>` (por defecto
    `[{music,true},{home,true}]`), `Settings.pageIcons: bool` (true), `Settings.showClock: bool` (true).
  - `MusicSettings { enabled: true, lyrics: true, lyricsPill: true, lyricsLeadMs: 0 }` en `Settings.music`.
  - `HudSettings { volume, brightness, capsLock, keyboardLayout, battery, wifi, bluetooth }` todos
    `true`, en `Settings.hud`.
  - TS: `orderedPages(registered: NalaPage[], entries: PageEntry[]): NalaPage[]` (solo las
    activadas, en el orden de `entries`; las registradas que no estén en `entries` se añaden al
    final activadas; ids desconocidos se ignoran) y `moveEntry(entries, from, to): PageEntry[]`.

- [ ] **Step 1: Tests de Rust** en `settings.rs`: `lead_ms_snaps_to_allowed` (450 → 600, 5000 →
  1000, 0 → 0), `duplicate_pages_removed` (dos `music` → queda la primera), `old_file_gets_new_defaults`
  (un JSON de la fase 1 sin `music`/`hud`/`pages` carga con los valores por defecto de arriba).
- [ ] **Step 2: Correr** `cargo test --manifest-path src-tauri/Cargo.toml settings` → FAIL (campos no existen).
- [ ] **Step 3: Implementar** los tipos y su `sanitize` en `settings.rs` y el espejo en `settings.ts`.
- [ ] **Step 4: Correr** → PASS.
- [ ] **Step 5: Tests TS** en `order.test.ts`: `disabled_pages_hidden`, `unknown_ids_ignored`,
  `missing_registered_appended`, `move_entry_reorders` (`moveEntry([a,b,c],0,2)` → `[b,c,a]`).
- [ ] **Step 6: Correr** `npm test -- order` → FAIL; implementar `order.ts`; → PASS.
- [ ] **Step 7:** `Notch.svelte` usa `orderedPages`; los puntos muestran el icono de la página al
  pasar el ratón si `pageIcons`; el reloj del notch cerrado se oculta si `showClock` es false.
  `PagesSection.svelte`: lista con arrastrar y soltar (HTML5 drag) y flechas ↑/↓ de respaldo, más
  un interruptor por página. General: interruptores "Fecha y hora" e "Iconos de página".
- [ ] **Step 8:** `npm run check` limpio; commit `feat: páginas ordenables, iconos de página y ajustes de fase 2`.

### Task 2: Servicio de música (controles multimedia de Windows)

**Files:**
- Create: `src-tauri/src/media/mod.rs`, `src-tauri/src/media/model.rs`, `src-tauri/src/media/win.rs`
- Modify: `src-tauri/Cargo.toml` (features `Media_Control`, `Foundation`, `Foundation_Collections`,
  `Storage_Streams`; crate `base64`), `src-tauri/src/lib.rs`

**Interfaces:**
- Produces:
  - `MediaState { app: String, title: String, artist: String, album: String, playing: bool,
    durationMs: u64, positionMs: u64, sampledAt: u64 /* unix ms */, art: Option<String> /* data URL */ }`.
  - `model.rs` puro: `fn changed(prev: Option<&MediaState>, cur: Option<&MediaState>) -> bool`
    (ignora `positionMs`/`sampledAt` salvo saltos > 2 s respecto a lo esperado) y
    `fn position_at(s: &MediaState, now_ms: u64) -> u64` (avanza solo si `playing`, nunca pasa de `durationMs` cuando > 0).
  - Comandos `get_media() -> Option<MediaState>`, `media_control(action: String)` con
    `"playPause" | "next" | "previous"`. Evento `nala://media` con `Option<MediaState>`.
  - TS `src/lib/media.ts`: store `media` + `initMediaStore()`, `positionAt` espejo.
- Win: `GlobalSystemMediaTransportControlsSessionManager::RequestAsync()`, sesión actual,
  `TryGetMediaPropertiesAsync`, `GetTimelineProperties`, `GetPlaybackInfo`; carátula de
  `Thumbnail` leída a bytes y convertida a `data:image/...;base64,` solo cuando cambia la canción.
  Hilo propio con COM MTA, sondeo 1 s.

- [ ] **Step 1: Tests** en `model.rs`: `snapshot_none_when_no_session` (`changed(Some, None)` = true,
  `changed(None, None)` = false), `position_does_not_trigger_change`, `seek_triggers_change`,
  `position_advances_only_when_playing`, `progress_hidden_without_duration` (`position_at` con
  `durationMs == 0` no se limita y el TS oculta la barra).
- [ ] **Step 2: Correr** `cargo test ... media` → FAIL.
- [ ] **Step 3: Implementar** `model.rs`, luego `win.rs` y el hilo en `mod.rs`.
- [ ] **Step 4: Correr** → PASS. Verificar a mano con Spotify o YouTube en el navegador: el
  evento trae título, artista, carátula y estado; los comandos pausan y saltan.
- [ ] **Step 5:** commit `feat: servicio de música con controles multimedia de Windows`.

### Task 3: Letras sincronizadas (LRCLIB)

**Files:**
- Create: `src-tauri/src/lyrics.rs`, `src/lib/lrc.ts`, `src/lib/lrc.test.ts`
- Modify: `src-tauri/Cargo.toml` (`ureq` con rustls), `src-tauri/src/lib.rs`

**Interfaces:**
- Produces:
  - Rust: comando `fetch_lyrics(title, artist, album, durationMs) -> Option<String>` (texto LRC
    sincronizado o `None`). Orden: caché en disco → `/api/get` (con `duration` en segundos) →
    `/api/search?track_name=&artist_name=` eligiendo el resultado con `syncedLyrics` y duración
    más cercana (±3 s). Clave de caché: hash de `artist|title|duración redondeada`. Un `None` se
    guarda en memoria para no repetir en la sesión. Timeout 6 s.
  - Puro en Rust: `fn cache_key(artist, title, duration_ms) -> String`,
    `fn pick_synced(results: &[LrclibItem], duration_ms) -> Option<String>`.
  - TS: `parseLrc(text): LyricLine[]` (`{ timeMs, text }`, ordenadas; acepta `[mm:ss.xx]`,
    `[mm:ss.xxx]`, varias marcas por línea; ignora metadatos `[ar:]`, `[offset:]` lo aplica) y
    `lineAt(lines, positionMs, leadMs): number` (índice o -1).

- [ ] **Step 1: Tests Rust**: `negative_result_is_cached`, `plain_lyrics_ignored` (item sin
  `syncedLyrics` → None), `picks_closest_duration`, `cache_key_stable`.
- [ ] **Step 2: Tests TS**: `parses_two_and_three_digit_fractions`, `multiple_stamps_per_line`,
  `offset_tag_applied`, `line_at_respects_lead` (con `leadMs` 600 la línea cambia 600 ms antes),
  `line_at_before_first_is_minus_one`.
- [ ] **Step 3: Correr ambos** → FAIL; implementar; → PASS.
- [ ] **Step 4:** comprobar a mano una canción conocida (letra llega y se cachea en
  `%APPDATA%\Nala\lyrics\`); con el Wi‑Fi apagado no hay errores visibles.
- [ ] **Step 5:** commit `feat: letras sincronizadas desde LRCLIB con caché`.

### Task 4: Página de música, píldora de letra y notch mínimo real

**Files:**
- Create: `src/pages/music/MusicPage.svelte`, `src/notch/LyricPill.svelte`,
  `src/notch/compactMode.ts`, `src/notch/compactMode.test.ts`,
  `src/settings/sections/MusicSection.svelte`
- Modify: `src/pages/index.ts`, `src/notch/Notch.svelte`, `src/settings/SettingsApp.svelte`, `src/lib/i18n/es.ts`

**Interfaces:**
- Consumes: `media` store y `positionAt` (Task 2), `fetch_lyrics`/`parseLrc`/`lineAt` (Task 3),
  `Settings.music` (Task 1).
- Produces: `compactMode(s: { media: MediaState|null, minimalNotch: boolean, lyricsPill: boolean,
  hasLyricLine: boolean }): 'minimal' | 'clock' | 'music' | 'lyric'`.

- [ ] **Step 1: Tests** `compactMode.test.ts`: `minimal_only_when_nothing_plays`,
  `music_when_playing`, `lyric_when_line_and_enabled`, `paused_shows_music_not_lyric`.
- [ ] **Step 2: Correr** → FAIL; implementar; → PASS.
- [ ] **Step 3:** `MusicPage`: carátula, título, artista, barra de progreso (oculta si
  `durationMs == 0`), botones anterior/pausa/siguiente que llaman `media_control`, línea de letra
  actual y siguiente o "Sin letra". Notch cerrado: en modo `music` carátula mini + ecualizador
  animado; en modo `lyric` la píldora se ensancha a 360×34 base con la línea actual. Registrar la
  página `music` (icono 🎵). Sección de Ajustes "Música y letras" con los cuatro campos de `MusicSettings`.
- [ ] **Step 4:** `npm run check` limpio; prueba a mano con Spotify. Commit
  `feat: página de música, píldora de letra y notch mínimo cuando no suena nada`.

### Task 5: Servicios de HUD y avisos

**Files:**
- Create: `src-tauri/src/hud/mod.rs`, `src-tauri/src/hud/model.rs`, `src-tauri/src/hud/win.rs`,
  `src-tauri/src/alerts.rs`
- Modify: `src-tauri/Cargo.toml` (features `Win32_Media_Audio`, `Win32_Media_Audio_Endpoints`,
  `Win32_System_Com`, `Win32_UI_Shell_PropertiesSystem`, `Win32_Devices_FunctionDiscovery`,
  `Networking_Connectivity`, `Win32_Globalization`; crate `wmi`), `src-tauri/src/lib.rs`

**Interfaces:**
- Produces:
  - `HudSample { volume: Option<f32> /*0..1*/, muted: bool, caps: bool, layout: String /* "ES", "EN"... */, brightness: Option<u8> }`.
  - `HudEvent` (serde `tag = "kind"`, camelCase): `Volume { value: f32, muted: bool }`,
    `Brightness { value: u8 }`, `CapsLock { on: bool }`, `KeyboardLayout { label: String }`.
  - `model.rs`: `struct HudTracker` con `fn update(&mut self, s: &HudSample) -> Vec<HudEvent>`
    (la primera muestra no emite; cambio de volumen ≥ 0,01 o de mute emite) y
    `struct BrightnessProbe { failures: u8 }` con `fn record(&mut self, ok: bool) -> bool /* seguir consultando */`.
  - `alerts.rs`: `AlertEvent` (`tag = "kind"`): `WifiConnected { name: String }`, `NoInternet`,
    `InternetBack`, `BluetoothAudio { name: String }`; `struct NetTracker` y `struct AudioTracker`
    puros con `update(...) -> Option<AlertEvent>`; la primera muestra no emite.
  - Eventos `nala://hud` y `nala://alert`. Bluetooth = el nuevo dispositivo de salida por defecto
    tiene `PKEY_Device_EnumeratorName` `BTHENUM` o `BTHHFENUM`.

- [ ] **Step 1: Tests** `model.rs`: `first_sample_silent`, `volume_change_emits`,
  `tiny_volume_jitter_ignored`, `caps_toggle_emits`, `layout_change_emits`,
  `brightness_disabled_after_three_failures`. `alerts.rs`: `wifi_join_emits_name`,
  `internet_lost_then_back`, `bt_default_device_emits`, `non_bt_device_silent`.
- [ ] **Step 2: Correr** → FAIL; implementar trackers; → PASS.
- [ ] **Step 3:** envoltorios de Windows (`IAudioEndpointVolume`, `GetKeyState(VK_CAPITAL)`,
  `GetKeyboardLayout` del hilo en primer plano → nombre corto con `GetLocaleInfoEx`, WMI
  `WmiMonitorBrightness` en `root\WMI`, `NetworkInformation::GetInternetConnectionProfile`) y
  hilos con las cadencias de Global Constraints. Verificar a mano cada evento.
- [ ] **Step 4:** commit `feat: servicios de HUD (volumen, brillo, mayúsculas, idioma) y avisos de red y Bluetooth`.

### Task 6: Cola de avisos y HUD en el notch

**Files:**
- Create: `src/notch/toasts.ts`, `src/notch/toasts.test.ts`, `src/notch/ToastPill.svelte`,
  `src/settings/sections/HudSection.svelte`
- Modify: `src/App.svelte`, `src/notch/Notch.svelte`, `src/settings/SettingsApp.svelte`, `src/lib/i18n/es.ts`

**Interfaces:**
- Consumes: `nala://hud`, `nala://alert`, `nala://battery` (eventos de batería de la fase 1),
  `nala://fullscreen`, `Settings.hud`.
- Produces: `toasts.ts` puro: `type Toast = { kind: string; icon: string; text: string; value?: number; until: number }`;
  `push(queue: Toast[], t: Toast, ctx: { fullscreen: boolean; enabled: boolean }): Toast[]`
  (mismo `kind` reemplaza en su sitio y renueva `until`; descartado si `fullscreen` o desactivado;
  máximo 3), `expire(queue, now): Toast[]`. Duración: HUD 1,5 s; avisos 3 s.

- [ ] **Step 1: Tests**: `same_kind_replaces_in_place`, `dropped_in_fullscreen`,
  `disabled_kind_dropped`, `expire_removes_old`, `max_three`.
- [ ] **Step 2: Correr** → FAIL; implementar; → PASS.
- [ ] **Step 3:** `ToastPill`: con el notch cerrado la píldora se ensancha (≈ 300×34 base) con
  icono, texto y barra para volumen/brillo; con el notch abierto, franja arriba del contenido.
  Textos en `es.ts` ("Volumen", "Silencio", "Brillo", "Bloq Mayús activado/desactivado",
  "Teclado: {label}", "Conectado a {name}", "Sin internet", "Internet de vuelta",
  "{name} conectado", "Batería baja", "Batería crítica", "Cargador conectado",
  "Cargador desconectado", "Batería llena"). Sección "HUD y avisos" con un interruptor por tipo.
- [ ] **Step 4:** `npm run check` limpio; probar a mano cada aviso. Commit
  `feat: HUD y avisos en el notch con cola y ajustes`.

### Task 7: Release y aceptación de la fase 2

**Files:** Modify `README.md` (funciones de la fase 2, red usada: LRCLIB), `package.json` (`version` 0.2.0), `src-tauri/tauri.conf.json` (`version` 0.2.0)

- [ ] **Step 1:** `npm run release` → tests PASS y `release/NalaSetup.exe`.
- [ ] **Step 2: Aceptación con Elder** (Nusa cerrado): música de Spotify y del navegador; letras y
  píldora en vivo; "mostrar letras antes"; ordenar y ocultar páginas; iconos de página; volumen,
  brillo, Bloq Mayús, cambio de idioma (Win+Espacio); quitar y volver a poner el Wi‑Fi; conectar
  auriculares Bluetooth; desenchufar el cargador; todo oculto a pantalla completa.
- [ ] **Step 3:** commit `chore: release 0.2.0 (fase 2)`. Subir la rama solo cuando Elder lo confirme.

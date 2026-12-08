# Nala fase 9 — soltar archivos, notch rápido, Groq, voz y móvil — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Soltar archivos en el notch de verdad, notch inmediato con transiciones de muelle, Groq funcionando, voz (Ctrl+Espacio y "oye Nala", Groq con internet y Windows sin él) y control desde el móvil por la red local.

**Architecture:** Rust nuevo en módulos con núcleo puro y probado: `notch/droptarget.rs` (OLE), `ai/groq.rs`, `assistant/intent.rs` (intérprete), `assistant/apps.rs` (índice del menú Inicio), `assistant/actions.rs`, `voice/audio.rs` (WAV, remuestreo, silencio), `voice/stt.rs` (Groq Whisper), `voice/offline.rs` (WinRT SpeechRecognizer), `remote/` (servidor HTTP + página). Frontend: tienda de voz, píldora "Escuchando", secciones Voz y Móvil.

**Tech Stack:** Tauri 2, Rust (windows 0.62, ureq 3, cpal, tiny_http, qrcode), Svelte 5, Vitest.

**Spec:** `docs/superpowers/specs/2026-12-08-nala-fase9-design.md`

## Global Constraints

- Audio, transcripciones, textos del móvil y la clave de Groq: nunca en disco ni en logs; la clave nunca vuelve al frontend.
- User-Agent `Nala/0.9`; nada personal en peticiones.
- Solo se abren apps del menú Inicio; el móvil solo ejecuta órdenes del intérprete.
- Servidor del móvil: puerto 47470, token de 32 hex en ajustes, solo IPs privadas, 20 peticiones/s, apagado por defecto.
- Voz: atajo por defecto `Ctrl+Space` (opciones `Ctrl+Shift+Space`, `Ctrl+Alt+KeyV`), "oye Nala" activado por defecto, máximo 15 s, fin por 1,2 s de silencio; STT Groq `whisper-large-v3-turbo`, idioma `es`.
- Cursor: sondeo 30 ms cerca / 80 ms lejos; `OPEN_DELAY_MS` 80.
- Cargo: `export PATH="$HOME/.cargo/bin:$PATH"`; archivos en UTF-8. Versión final 0.9.0.

## Review Focus

- Arrastrar archivos y carpetas (uno y varios, rutas con tildes y espacios) al notch cerrado, oculto y abierto: se guardan en la Estantería; arrastrar texto o una imagen desde el navegador no rompe nada.
- Ctrl+Espacio pulsado muy brevemente, o mantenido más de 15 s, o sin micrófono: ni bloqueos ni grabaciones colgadas; mensaje claro.
- Sin internet a mitad de una transcripción o con la clave de Groq inválida: cae al reconocimiento sin conexión o avisa, sin quedarse "Escuchando…".
- Petición al servidor del móvil sin token, con token viejo, desde IP pública o con cuerpo enorme: rechazada sin ejecutar nada.
- "abre" con un nombre que no existe o ambiguo ("abre code" con VS Code y Code Insiders): mensaje "No encontré…" o elige la mejor coincidencia determinista.

---

### Task 1: Destino de arrastre nativo

**Files:** Create `src-tauri/src/notch/droptarget.rs`; Modify `src-tauri/src/notch/mod.rs`, `src-tauri/tauri.conf.json` (`"dragDropEnabled": false` en la ventana `notch`), `src-tauri/Cargo.toml` (features `Win32_System_SystemServices`, `Win32_System_Ole` ya está), `src/notch/Notch.svelte`.

**Interfaces:** Produces `pub fn effect_for(has_files: bool) -> u32` (DROPEFFECT_COPY=1 o NONE=0); `pub fn install(app: &AppHandle)` (registra en la ventana del notch y sus hijas; se repite cada 2 s en el hilo de pantalla completa si aparecen hijas sin registrar); eventos `nala://drop-enter` (sin datos), `nala://drop-leave`, `nala://drop` (`Vec<String>`).

- [ ] Test que falla: `effect_for(true) == 1`, `effect_for(false) == 0`.
- [ ] `cargo test --lib notch::droptarget` → FAIL.
- [ ] Implementar `#[implement(IDropTarget)]` (DragEnter mira `CF_HDROP` con `QueryGetData`; Drop lee rutas con `DragQueryFileW`), `RevokeDragDrop`+`RegisterDragDrop` en la ventana y cada hija (`EnumChildWindows`), en el hilo principal (`run_on_main_thread`). En `Notch.svelte` sustituir `onDragDropEvent` por `listen` de los tres eventos con el mismo comportamiento.
- [ ] Tests → PASS; `npm run check` limpio. Verificar con el diagnóstico de propiedades OLE (todas las hijas del notch con destino).
- [ ] Commit `fix: destino de arrastre nativo en el notch`.

### Task 2: Notch inmediato y transiciones de muelle

**Files:** Modify `src/notch/openState.ts`, `src/notch/Pill.svelte`, `src/notch/Notch.svelte`, `src-tauri/src/notch/mod.rs`; Create `src/notch/spring.ts`, `src/notch/spring.test.ts`.

**Interfaces:** Produces `springCurve(steps?: number): string` (valor CSS `linear(...)` de un muelle con un rebote ≤ 6 %, empieza en 0 y acaba en 1).

- [ ] Tests que fallan: `OPEN_DELAY_MS <= 80`; `springCurve()` empieza por `linear(0` y acaba en `1)`; el máximo de los puntos está entre 1.0 y 1.06.
- [ ] `npx vitest run src/notch` → FAIL.
- [ ] Implementar: `OPEN_DELAY_MS = 80`; sondeo Rust 30/80 ms; píldora con `transition` usando `springCurve()`; contenido con fundido+escala 0.96→1+desenfoque 4px→0 al abrir y salida en 60 % del tiempo.
- [ ] Tests y check → PASS. Commit `feat: notch más rápido y transiciones de muelle`.

### Task 3: Groq de verdad

**Files:** Modify `src-tauri/src/ai/groq.rs`, `src-tauri/src/ai/mod.rs` (construcción del proveedor), `src-tauri/Cargo.toml` (dev-dependency `tiny_http`).

**Interfaces:** `GroqProvider { key: String, base: String }` con `base` por defecto `https://api.groq.com/openai/v1`; `stream` y `validate_key` reales.

- [ ] Tests que fallan contra un `tiny_http` local: (a) SSE con dos deltas y `[DONE]` → `on_delta` recibe "Ho","la"; (b) `on_delta` devuelve false → para; (c) 401 → `AiError::InvalidKey` (vía `from_status`); (d) 429 → límite; (e) puerto cerrado → `AiError::Offline`; (f) `validate_key` 200 → Ok.
- [ ] `cargo test --lib ai::groq` → FAIL (`NotImplemented`).
- [ ] Implementar con ureq 3 (`header("Authorization", ...)`, `send_json`, lector por líneas + `parse_line`; `User-Agent: Nala/0.9`). Quitar los `TODO(Elder)` y actualizar el README ("Conectar Groq" ya no es tarea de Elder: solo pegar la clave).
- [ ] Tests → PASS. Commit `feat: conexión real con Groq`.

### Task 4: Intérprete de órdenes e índice de apps

**Files:** Create `src-tauri/src/assistant/mod.rs`, `intent.rs`, `apps.rs`; Modify `src-tauri/src/lib.rs`.

**Interfaces:** `enum Intent { OpenApp(String), Media(MediaAction), Volume(VolumeAction), PlayMusic(String), Chat(String) }`, `enum MediaAction { Toggle, Play, Pause, Next, Prev }`, `enum VolumeAction { Up, Down, Set(u8), Mute }`; `pub fn parse_intent(text: &str) -> Intent`; `pub struct AppEntry { name: String, path: PathBuf }`; `pub fn find_app<'a>(apps: &'a [AppEntry], query: &str) -> Option<&'a AppEntry>` (normaliza tildes/mayúsculas; exacto > empieza por > contiene; empate → nombre más corto, luego alfabético); `pub fn scan_start_menu() -> Vec<AppEntry>` (`.lnk` de `%ProgramData%` y `%AppData%\Microsoft\Windows\Start Menu\Programs`, sin "Uninstall"/"Desinstalar").

- [ ] Tests que fallan: "Abre Spotify"→OpenApp("spotify"); "abrir el bloc de notas"→OpenApp("bloc de notas"); "pausa"/"para la música"→Media(Pause); "reanuda"/"play"→Play; "siguiente canción"→Next; "anterior"→Prev; "sube el volumen"→Up; "volumen al 40"→Set(40); "volumen al 300"→Set(100); "silencio"→Mute; "pon música de bad bunny"→PlayMusic("bad bunny"); "reproduce despacito"→PlayMusic("despacito"); "¿qué tiempo hace?"→Chat; `find_app` con ["Visual Studio Code","Code Insiders","Spotify"]: "code"→"Code Insiders" (empieza por gana a contiene); "spoti"→Spotify; "xyz"→None.
- [ ] `cargo test --lib assistant` → FAIL. Implementar. → PASS.
- [ ] Commit `feat: intérprete de órdenes e índice de apps`.

### Task 5: Acciones

**Files:** Create `src-tauri/src/assistant/actions.rs`; Modify `src-tauri/src/hud/win.rs` (función `set_volume`), `src/features/chat/store.ts` o `src/App.svelte` (escuchar `nala://chat-ask`).

**Interfaces:** `pub fn run(app: &AppHandle, intent: Intent) -> Outcome` con `struct Outcome { ok: bool, text: String }` (texto en español para el notch/móvil, p. ej. "Abriendo Spotify", "No encontré «xyz»"); `pub fn music_target(query: &str, spotify_installed: bool) -> String` (URI `spotify:search:<q codificada>` o `https://music.youtube.com/search?q=<q>`); comando `assistant_run(text: String) -> Outcome`; evento `nala://chat-ask` con el texto para `Chat` (el frontend lo pasa a `chatRequest` modo `ask` y abre el notch en el chat).

- [ ] Tests que fallan: `music_target("bad bunny", true) == "spotify:search:bad%20bunny"`; `music_target("café", false) == "https://music.youtube.com/search?q=caf%C3%A9"`; `run` de `OpenApp` inexistente con índice vacío → `ok=false`, texto empieza por "No encontré".
- [ ] Implementar (abrir con `explorer.exe <ruta .lnk>`; volumen con `IAudioEndpointVolume::SetMasterVolumeLevelScalar`/`SetMute`; media vía la función existente).
- [ ] Tests → PASS; commit `feat: acciones del asistente`.

### Task 6: Captura de voz y Groq Whisper

**Files:** Create `src-tauri/src/voice/mod.rs`, `audio.rs`, `stt.rs`; Modify `src-tauri/Cargo.toml` (`cpal`), `src-tauri/src/lib.rs`, `src-tauri/src/settings.rs` + `src/lib/settings.ts` (`voice: { enabled: true, shortcut: 'Ctrl+Space', wakeWord: true }`).

**Interfaces:** `pub fn to_mono_16k(samples: &[f32], channels: u16, rate: u32) -> Vec<i16>`; `pub fn wav_bytes(pcm: &[i16], rate: u32) -> Vec<u8>`; `pub struct Silence` con `push(&[i16]) -> bool` (true tras 1,2 s bajo el umbral, solo después de haber oído voz); `pub fn transcribe(base: &str, key: &str, wav: Vec<u8>) -> Result<String, AiError>` (multipart a `{base}/audio/transcriptions`, `model=whisper-large-v3-turbo`, `language=es`); eventos `nala://voice` `{ state: 'listening'|'thinking'|'done'|'error', level?: f32, text?: String, result?: String }`. Atajo: `Pressed` empieza a grabar, `Released` termina (mínimo 300 ms; más corto se descarta sin enviar).

- [ ] Tests que fallan: estéreo 48 kHz de 4800 muestras → 1600 de 16 kHz; `wav_bytes` empieza por `RIFF`, `WAVE`, tamaño 44+2n; `Silence` no corta antes de oír voz y corta tras 1,2 s de silencio a 16 kHz; `transcribe` contra `tiny_http` devuelve el `text` del JSON y 401 → clave inválida; ajustes: `voice` por defecto en Rust y TS.
- [ ] Implementar con `cpal` (dispositivo de entrada por defecto, máx. 15 s). Tras transcribir: `actions::run(parse_intent(text))`. Sin internet o sin clave → Task 7.
- [ ] Tests → PASS; commit `feat: hablar con Nala (Ctrl+Espacio y Groq Whisper)`.

### Task 7: Sin conexión y "oye Nala"

**Files:** Create `src-tauri/src/voice/offline.rs`; Modify `src-tauri/Cargo.toml` (feature `Media_SpeechRecognition`), `src-tauri/src/voice/mod.rs`.

**Interfaces:** `pub fn offline_phrases(apps: &[String]) -> Vec<String>` (órdenes fijas + "abre <app>" para hasta 60 apps); `pub fn speech_status() -> SpeechStatus { Ok, NoSpanish, NoMic }`; escucha continua local de la frase "oye nala" (WinRT `SpeechRecognizer` con `SpeechRecognitionListConstraint`, idioma `es-*` instalado) que dispara la misma grabación que el atajo con fin por silencio; reconocimiento de órdenes sin conexión con la lista de `offline_phrases`.

- [ ] Tests que fallan: `offline_phrases(["Spotify"])` contiene "abre spotify", "pausa", "siguiente", "sube el volumen"; sin duplicados; máximo 60 apps.
- [ ] Implementar; la escucha "oye Nala" se pausa mientras se graba o con `voice.wakeWord` apagado; sin paquete de voz en español → `NoSpanish` (sin errores en bucle).
- [ ] Tests → PASS; commit `feat: voz sin conexión y "oye Nala"`.

### Task 8: Voz en el notch y Ajustes → Voz

**Files:** Create `src/features/voice/model.ts`, `model.test.ts`, `store.ts`, `src/notch/VoicePill.svelte`, `src/settings/sections/VoiceSection.svelte`; Modify `src/notch/Notch.svelte`, `src/notch/hideState.ts` (+test: voz activa muestra el notch), `src/settings/SettingsApp.svelte`, `src/App.svelte`.

**Interfaces:** `voiceStep(prev: VoiceView, ev: VoiceEvent, now: number): VoiceView` (oculta el resultado 4 s después de `done`/`error`); store `voice`; comando `voice_status() -> { speech: SpeechStatus, groq: bool }`.

- [ ] Tests que fallan: `listening` muestra nivel; `done` guarda texto y resultado y caduca a los 4 s; `notchHidden` con voz activa → false.
- [ ] Implementar la píldora (barras de nivel en el color de acento `#bf5af2`, texto entendido, resultado) y la sección Voz (activar, atajo con aviso de VS Code, "oye Nala", estado del paquete de voz con el enlace `ms-settings:speech`).
- [ ] Tests y check → PASS; commit `feat: voz en el notch y en Ajustes`.

### Task 9: Control desde el móvil

**Files:** Create `src-tauri/src/remote/mod.rs`, `auth.rs`, `page.html`; `src/settings/sections/RemoteSection.svelte`; Modify `src-tauri/Cargo.toml` (`tiny_http`, `qrcode`), settings (`remote: { enabled: false, token: '' }`), `src-tauri/src/lib.rs`, `src/settings/SettingsApp.svelte`.

**Interfaces:** `pub fn is_private(ip: IpAddr) -> bool`; `pub fn authorized(token_param: Option<&str>, token: &str) -> bool` (comparación en tiempo constante, token vacío → false); `pub struct RateLimit` (`allow(now_ms) -> bool`, 20/s); `pub fn new_token() -> String` (32 hex, `BCryptGenRandom`); rutas `GET /` (página), `GET /api/state`, `POST /api/media/{toggle|next|prev}`, `POST /api/volume {level}`, `POST /api/say {text ≤ 500}`, `GET /api/apps`; comandos `remote_info() -> { url, qr_svg }`, `remote_new_token()`.

- [ ] Tests que fallan: `is_private` (192.168.1.5 sí, 10.0.0.1 sí, 172.20.0.1 sí, 172.32.0.1 no, 8.8.8.8 no, 127.0.0.1 sí); `authorized` (bueno sí, viejo no, vacío no); `RateLimit` 21.ª petición en el mismo segundo → false; integración en puerto efímero: sin token 401, con token `GET /api/state` 200, cuerpo de 1 MB → 413.
- [ ] Implementar (servidor en su hilo, se arranca/para al cambiar el ajuste; página negra con el estilo de la fase 8; QR en SVG con la IP local de la interfaz con puerta de enlace).
- [ ] Tests → PASS; commit `feat: control desde el móvil`.

### Task 10: Release 0.9.0

- [ ] Versión 0.9.0 (package.json, Cargo.toml, tauri.conf.json); `CHANGELOG['0.9.0']` = `['Suelta archivos y carpetas en el notch', 'Habla con Nala: Ctrl+Espacio o "oye Nala"', 'Controla Nala desde el móvil', 'Notch más rápido y con animaciones nuevas']`; README Fase 9 (voz, paquete de voz en español, móvil y cortafuegos).
- [ ] `npx vitest run` (incluye el test de versión del changelog) y `cargo test --lib` → PASS; `npm run release` → `==> Listo`.
- [ ] Commit `chore: release 0.9.0 (fase 9)`.

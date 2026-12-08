# Nala fase 5 — Chat (estructura Groq), matemática, divisas y traducción — Plan de implementación

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** "Pregúntale a Nala" en el notch con `Ctrl+Alt+Space`: respuestas en streaming de un `AiProvider` (proveedor de prueba listo, `groq.rs` con el `TODO` para Elder), matemática sin conexión, divisas con la tasa del día y traducción lado a lado con Tab; los botones "Preguntar" y "Traducir" del OCR quedan conectados.

**Architecture:** Rust define el trait `AiProvider` (síncrono, entrega fragmentos por callback) con dos implementaciones: `mock` (sin red, para probar de punta a punta) y `groq` (estructura, endpoint y modelo; la petición queda `TODO`). Un hilo por petición emite `nala://ai` con fragmentos, fin o error, y se puede cancelar. La clave se guarda cifrada con DPAPI. Matemática y divisas son funciones puras de TS; las tasas las descarga Rust (Frankfurter → open.er-api.com) y se guardan como mucho dos veces al día.

**Tech Stack:** Tauri 2, Svelte 5, `windows` 0.62 (+ `Win32_Security_Cryptography`), `ureq` 3, `tauri-plugin-global-shortcut` 2.

**Spec:** `docs/superpowers/specs/2026-12-07-nala-design.md` (§5.9, §6b Groq y Traducción, §3 Divisas)

## Global Constraints

- Atajo `Ctrl+Alt+Space`: abre el notch en la página Chat con el campo listo para escribir (modo teclado).
- Groq: endpoint `https://api.groq.com/openai/v1/chat/completions`, modelo por defecto `llama-3.3-70b-versatile`; lista de modelos en ajustes: `llama-3.3-70b-versatile`, `llama-3.1-8b-instant`, `openai/gpt-oss-120b`, `openai/gpt-oss-20b`. `groq.rs` deja `stream()` y `validate_key()` con `TODO(Elder)` y un ejemplo comentado del formato OpenAI (cuerpo JSON y líneas SSE `data: {...}` / `data: [DONE]`). Mientras no esté hecho, devuelve `AiError::NotImplemented`.
- Mensajes de error (exactos): sin conexión "Sin conexión a internet"; límite "Has llegado al límite de Groq; prueba en un rato"; clave inválida "La clave de Groq no es válida"; red bloqueada "La red bloqueó la conexión con Groq"; sin clave "Pega tu clave de Groq en Ajustes → Pregúntale a Nala"; sin implementar "Falta completar groq.rs (TODO de Elder)"; otro "Algo salió mal; inténtalo de nuevo".
- Clave: cifrada con `CryptProtectData` (DPAPI, usuario actual) en `%APPDATA%\Nala\groq.key`; nunca se registra en logs ni vuelve al frontend (solo `hasKey`). Ajustes: pegar clave → "Comprobando tu clave…" → resultado; elegir modelo; quitar clave.
- Matemática: entrada que termina en `=` con números, `+ - * / × ÷ ^ %`, paréntesis y decimales con coma o punto; responde al instante sin red. Resultado con como mucho 10 decimales significativos y coma decimal.
- Divisas: `100 usd a mxn =` (también `en`/`to`, mayúsculas o minúsculas, códigos ISO de 3 letras). Tasas de Frankfurter (`https://api.frankfurter.dev/v1/latest?base=XXX`); si falla o no tiene la moneda, `https://open.er-api.com/v6/latest/XXX`. Se cachean en el store `rates` y se piden como mucho cada 12 h por base. User-Agent `Nala/0.5`.
- Traducción: Tab en el campo del chat alterna el modo traducción (dos columnas: origen con "Detectar idioma" y destino con lista: Español, Inglés, Portugués, Francés, Alemán, Italiano, Japonés, Chino, Coreano). Usa el mismo `AiProvider`; sin proveedor listo, Tab muestra "Configura el chat en Ajustes → Pregúntale a Nala".
- "Proveedor listo": `mock` siempre; `groq` si hay clave guardada.
- Historial del chat solo en memoria (se pierde al reiniciar); "Nuevo chat" lo vacía; "Copiar" copia la última respuesta.

## Review Focus

- Enviar otra pregunta (o "Nuevo chat") mientras llega una respuesta: la anterior se cancela y sus fragmentos tardíos no se mezclan con la nueva (cada petición tiene id).
- Expresiones raras en matemática (`5/0 =`, `2^999 =`, `(1+ =`, `1,5 + 2.5 =`, texto normal con `=` al final): o un resultado correcto o se trata como pregunta normal; nunca `NaN`/`Infinity` en pantalla ni un cuelgue.
- Divisas sin red y sin caché: "No pude obtener la tasa (sin conexión)" en vez de un número inventado; con caché vieja, se usa y se indica la fecha.
- Clave pegada con espacios o salto de línea al final: se recorta antes de guardar; quitar la clave borra el archivo.
- Abrir el chat con el atajo mientras hay pantalla completa o el notch está oculto: el notch se muestra igualmente (el usuario lo pidió).

---

### Task 1: Matemática y divisas (puro)

**Files:** Create `src/features/chat/math.ts`, `src/features/chat/math.test.ts`, `src/features/chat/fx.ts`, `src/features/chat/fx.test.ts`

**Interfaces:**
- `evalMath(input: string): string | null` — null si no es una expresión (se manda como pregunta).
- `parseFx(input: string): { amount: number; from: string; to: string } | null`; `convert(amount, rate): number`; `formatMoney(n: number, code: string): string` (es-ES, 2 decimales).
- [ ] Tests: `12 × 7 =` → `84`; `1,5 + 2.5 =` → `4`; `2^10 =` → `1024`; `(2+3)*4 =` → `20`; `10 % 3 =` → `1`; `5/0 =` → null; `hola =` → null; `(1+ =` → null; `0.1+0.2 =` → `0,3`. `parseFx('100 USD a mxn =')` → `{100,'USD','MXN'}`; `'50 eur en cop'` válido; `'100 usd a mx ='` → null.
- [ ] Commit `feat: matemática y divisas del chat`.

### Task 2: Proveedor de IA, clave DPAPI y tasas (Rust)

**Files:** Create `src-tauri/src/ai/mod.rs`, `ai/provider.rs` (trait, `AiError`, mensajes), `ai/mock.rs`, `ai/groq.rs`, `ai/key.rs` (DPAPI), `ai/sse.rs` (parser puro de líneas SSE con tests, para que Elder lo use), `src-tauri/src/fx.rs`; Modify `settings.rs`/`settings.ts` (`ai: { provider: 'groq'|'mock', model }`), `store.rs` (NAMES += `rates` solo para Rust: se usa `store::save` directo), `lib.rs`, `Cargo.toml`.

**Interfaces:**
- `pub struct ChatMsg { role: String, content: String }`; `pub trait AiProvider: Send + Sync { fn stream(&self, msgs: &[ChatMsg], model: &str, on_delta: &mut dyn FnMut(&str) -> bool) -> Result<(), AiError>; fn validate_key(&self) -> Result<(), AiError>; }` (`on_delta` devuelve false para cancelar).
- `AiError { Offline, RateLimited, InvalidKey, Blocked, NoKey, NotImplemented, Other }` con `message() -> &'static str` (textos de Global Constraints).
- `sse::parse_line(line: &str) -> SseLine { Delta(String) | Done | Skip }` para `data: {"choices":[{"delta":{"content":"…"}}]}`.
- Comandos: `ai_status() -> { provider, model, hasKey, ready }`, `ai_set_key(key) -> Result<(), String>` (recorta, guarda cifrada, valida; NotImplemented se guarda igualmente y se informa), `ai_clear_key()`, `ai_chat(id: u64, messages: Vec<ChatMsg>)` (hilo; emite `nala://ai` `{ id, delta?: string, done?: bool, error?: string }`), `ai_cancel(id)`, `fx_rates(base: String) -> Result<{ base, date, rates: HashMap<String,f64>, source }, String>`.
- Mock: responde "Soy la Nala de prueba. Me preguntaste: «…»" palabra a palabra cada 40 ms; para peticiones de traducción devuelve el texto entre corchetes.
- [ ] Tests Rust: `parse_line` (delta, `[DONE]`, comentario, JSON roto → Skip); `AiError::message`; DPAPI ida y vuelta (`protect`/`unprotect`, cfg windows); mock entrega fragmentos y se cancela si `on_delta` devuelve false; `fx::pick` elige Frankfurter y cae a open.er-api si falta la moneda (con JSON de ejemplo); caché de 12 h (`is_fresh(saved_at, now)`).
- [ ] Atajo `Ctrl+Alt+Space` registrado junto al del OCR: muestra el notch y emite `nala://chat-open`.
- [ ] Commit `feat: proveedor de IA, clave cifrada y tasas de cambio`.

### Task 3: Página Chat, traducción, ajustes y OCR conectado

**Files:** Create `src/features/chat/store.ts`, `src/pages/chat/ChatPage.svelte`, `src/pages/chat/Translate.svelte`, `src/settings/sections/AiSection.svelte`; Modify `pages/index.ts`, `pages/meta.ts`, `settings.rs`/`settings.ts` (página `chat` primera en `default_pages()`), `notch/Notch.svelte`, `notch/OcrCard.svelte`, `notch/typing.ts` (exportar `focusTyping(el)`), `i18n/es.ts`.

**Interfaces:**
- Store: `messages`, `pending`, `send(text)` (math → respuesta local; fx → `fx_rates` + `convert`; si no, `ai_chat` con id nuevo y cancela el anterior), `newChat()`, `translate(text, to)`; `chatRequest` store para abrir el chat desde OCR con texto (`ask` o `translate`).
- Página: lista de mensajes con scroll al final, campo `typingField` (Enter envía, Tab alterna traducción), botones Copiar y Nuevo chat; error en rojo con el texto de `AiError`.
- Ajustes "Pregúntale a Nala": proveedor (Groq / Prueba sin red), clave (password, Guardar → "Comprobando tu clave…"), Quitar clave, modelo.
- OCR: "Preguntar" y "Traducir" habilitados si `ready`; abren la página Chat con el texto.
- [ ] Commit `feat: chat en el notch con traducción`.

### Task 4: Release 0.5.0

- [ ] Versión 0.5.0, README (Fase 5; red: Groq solo con clave y cuando completes `groq.rs`, Frankfurter/open.er-api para divisas; dónde está el `TODO`).
- [ ] `npm run release` verde. Commit `chore: release 0.5.0 (fase 5)`.

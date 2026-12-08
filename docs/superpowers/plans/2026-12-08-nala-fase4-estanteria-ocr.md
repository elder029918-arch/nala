# Nala fase 4 — Estantería, portapapeles y OCR — Plan de implementación

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Estantería de archivos (arrastrar dentro y fuera, abrir, copiar, vaciar al iniciar), historial de portapapeles de texto (50, opcionalmente persistente) y OCR con `Ctrl+Alt+T` sobre un área elegida.

**Architecture:** Rust guarda y vigila (portapapeles por número de secuencia, OCR con `Windows.Media.Ocr`, arrastrar fuera con el crate `drag`, atajo con `tauri-plugin-global-shortcut`). La lógica pura (lista de estantería, historial, rectángulos de selección, unión de líneas) tiene tests. El notch muestra una página "Estantería" con pestañas Archivos / Portapapeles y una tarjeta de resultado OCR; la selección OCR es una ventana `ocr` transparente que se crea al usarla y se destruye al terminar.

**Tech Stack:** Tauri 2, Svelte 5, crate `windows` 0.62 (+ `Media_Ocr`, `Graphics_Imaging`, `Win32_System_DataExchange`, `Win32_System_Memory`, `Win32_System_Ole`, `Win32_UI_Shell`), `drag` 2, `tauri-plugin-global-shortcut` 2.

**Spec:** `docs/superpowers/specs/2026-12-07-nala-design.md` (§3 Arquitectura, §5.7, §5.8, §6b RAM y Traducción)

## Global Constraints

- Historial de portapapeles: solo texto, máximo **50** elementos; el más reciente arriba; un texto repetido sube arriba en vez de duplicarse.
- "Recordar tras reiniciar" apagado por defecto; si está apagado no se escribe nada a disco y al apagarlo se borra el archivo.
- Se ignora el contenido marcado con el formato `ExcludeClipboardContentFromMonitorProcessing` (gestores de contraseñas) y textos de más de 100 000 caracteres o solo espacios.
- Estantería: guardada en el store `shelf`; "Vaciar al iniciar" apagado por defecto.
- OCR: atajo fijo `Ctrl+Alt+T`; sin conexión; si no hay idioma OCR, el aviso explica cómo añadirlo: "Instala un idioma con reconocimiento de texto en Configuración → Hora e idioma → Idioma y región".
- El texto reconocido se copia al portapapeles y aparece en una tarjeta con "Copiar", "Preguntar" y "Traducir"; los dos últimos quedan deshabilitados con "Configura el chat en Ajustes → Pregúntale a Nala" hasta la fase 5.
- La ventana `ocr` solo existe mientras se selecciona (§6b RAM). `Esc` o clic derecho cancela. Selección mínima 8×8 px físicos.
- Nada de esto usa la red.

## Review Focus

- Archivo de la estantería borrado o movido después de añadirlo: se muestra atenuado como "No encontrado" y no se abre ni se arrastra; se puede quitar.
- Copiar desde el historial vuelve a disparar el vigilante: el elemento sube arriba, sin duplicarse ni hacer un bucle.
- Selección OCR en un segundo monitor o con escala 125–150 %: el área capturada coincide con la dibujada (coordenadas físicas = CSS × devicePixelRatio + origen del monitor).
- Selección OCR sin texto: aviso "No encontré texto" y el portapapeles queda como estaba.
- Soltar carpetas o el mismo archivo dos veces: carpetas se aceptan como un elemento; el mismo path no se duplica.

---

### Task 1: Ajustes y modelos puros (estantería, historial)

**Files:**
- Modify: `src-tauri/src/settings.rs`, `src/lib/settings.ts`, `src-tauri/src/store.rs` (NAMES += `shelf`, `clipboard`)
- Create: `src/features/shelf/model.ts`, `src/features/shelf/model.test.ts`
- Create: `src-tauri/src/clipboard/history.rs` (con tests)

**Interfaces:**
- Produces: ajustes `shelf: { clearOnStart: bool (false) }`, `clipboard: { enabled: bool (true), remember: bool (false) }`.
- Produces TS: `type ShelfItem = { path: string; name: string; isDir: boolean; addedAt: number }`; `addPaths(items: ShelfItem[], paths: {path, isDir}[], now): ShelfItem[]` (nuevos arriba, sin duplicar path, comparación sin mayúsculas), `removeItem(items, path)`, `migrateShelf(raw: unknown): ShelfItem[]`, `baseName(path)`.
- Produces Rust: `pub struct ClipItem { text: String, at: i64 }` (serde camelCase); `pub fn push(items: &mut Vec<ClipItem>, text: &str, at: i64) -> bool` (false si se ignora); `pub const MAX_ITEMS: usize = 50; pub const MAX_CHARS: usize = 100_000;`.

- [ ] Tests TS: `addPaths` añade arriba y no duplica `C:\a.txt` vs `c:\A.txt`; `baseName('C:\\x\\y.pdf') === 'y.pdf'` y carpetas con barra final; `migrateShelf` descarta entradas sin path.
- [ ] Tests Rust: `push` ignora vacío/espacios y > MAX_CHARS; repetido sube arriba sin duplicar; el 51.º descarta el más viejo.
- [ ] Ajustes: defaults y test `old_file_gets_new_defaults` sigue verde.
- [ ] Commit `feat: ajustes y modelos de estantería y portapapeles`.

### Task 2: Vigilante de portapapeles y página Estantería

**Files:**
- Create: `src-tauri/src/clipboard/mod.rs`, `src-tauri/src/clipboard/win.rs`
- Create: `src/features/shelf/store.ts`, `src/features/clipboard/store.ts`, `src/pages/shelf/ShelfPage.svelte`
- Modify: `src-tauri/src/lib.rs`, `src/pages/index.ts`, `src/pages/meta.ts`, `src-tauri/src/settings.rs` (página `shelf` en `default_pages()` antes de `home`), `src/lib/i18n/es.ts`

**Interfaces:**
- Produces Rust commands: `clipboard_history() -> Vec<ClipItem>`, `clipboard_copy(text)`, `clipboard_clear()`, `shelf_open(path)`, `shelf_copy(paths: Vec<String>)` (CF_HDROP), `shelf_drag_out(paths: Vec<String>)`, `path_exists(paths) -> Vec<bool>`. Evento `nala://clipboard` con la lista completa.
- Hilo: cada 500 ms compara `GetClipboardSequenceNumber`; si cambió y el ajuste está activo, lee `CF_UNICODETEXT` (salvo formato de exclusión), `push`, emite, y si `remember` guarda en store `clipboard`. Al arrancar carga el store solo si `remember`; al pasar `remember` a false borra el archivo.
- Drag out: `drag::start_drag` en el hilo principal (`run_on_main_thread`) con `DragItem::Files` y el icono de la app; ignora paths inexistentes.
- Drag in: `getCurrentWebview().onDragDropEvent` en el notch; `enter` abre el notch en la página `shelf`; `drop` llama a `addPaths` (isDir vía `path_exists` + comando `is_dir` incluido en `path_exists` → devuelve `{exists, isDir}[]`).
- Página: pestañas Archivos/Portapapeles; archivo = icono por extensión + nombre; clic abre, botón copiar, botón quitar, arrastrar con `pointerdown` + movimiento > 6 px → `shelf_drag_out`; "No encontrado" atenuado. Portapapeles: lista con hora, clic copia, "Borrar historial".
- [ ] Test Rust ignorado `probe_clipboard` (lee la secuencia y el texto actual sin imprimirlo, solo la longitud).
- [ ] Al arrancar: si `shelf.clearOnStart`, guardar `[]`.
- [ ] Commit `feat: estantería y portapapeles`.

### Task 3: OCR

**Files:**
- Create: `src-tauri/src/ocr/mod.rs` (comandos y ventana), `src-tauri/src/ocr/engine.rs` (Windows.Media.Ocr), `src-tauri/src/ocr/capture.rs` (BitBlt de región), `src-tauri/src/ocr/geom.rs` (tests)
- Create: `ocr.html`, `src/ocr/main.ts`, `src/ocr/Overlay.svelte`, `src/ocr/rect.ts`, `src/ocr/rect.test.ts`, `src/notch/OcrCard.svelte`
- Modify: `vite.config.ts` (entrada `ocr`), `capabilities/default.json` (ventana `ocr`), `src-tauri/src/lib.rs`, `src/notch/Notch.svelte`, `src/lib/i18n/es.ts`

**Interfaces:**
- TS `selectionRect(a: {x,y}, b: {x,y}, dpr: number, origin: {x,y}) -> {x,y,w,h}` en píxeles físicos (redondeo hacia fuera); `tooSmall(r) -> boolean` (< 8 px).
- Rust geom: `scale_for_ocr(w, h, max_dim: u32) -> f32` (× 2 si alto < 40, reduce si lado > max_dim, nunca > 4), `join_lines(lines: &[String]) -> String` (`\n`, sin líneas vacías, trim).
- Comandos: `ocr_start()` (crea ventana `ocr` sin bordes, transparente, siempre encima, en el monitor del cursor, toma foco), `ocr_finish(rect: Option<RectPx>)` (cierra la ventana, espera 120 ms, captura, reconoce, copia, emite `nala://ocr` `{ text: Option<String>, error: Option<"noLanguage"|"noText"|"failed"> }`), `ocr_languages() -> Vec<String>`.
- Atajo `Ctrl+Alt+T` registrado en Rust al iniciar; si falla, log y sigue.
- Tarjeta OCR en el notch: texto (máx. 4 líneas con scroll), Copiar / Preguntar / Traducir (deshabilitados en esta fase), se cierra al salir el cursor o tras 20 s.
- [ ] Tests TS de `selectionRect` con dpr 1.5 y origen (1920, 0); tests Rust de `scale_for_ocr` y `join_lines`.
- [ ] Test Rust ignorado `probe_ocr`: captura 400×200 de la esquina superior izquierda y reconoce sin fallar (imprime solo nº de caracteres e idioma).
- [ ] Sección de ajustes "Estantería y OCR": vaciar al iniciar, historial activado, recordar tras reiniciar, botón borrar historial, atajo y lista de idiomas OCR (o el aviso de cómo instalarlos).
- [ ] Commit `feat: OCR con Ctrl+Alt+T`.

### Task 4: Release 0.4.0

- [ ] Versión 0.4.0 en `package.json`, `Cargo.toml`, `tauri.conf.json`; README (Fase 4 y datos: `shelf`, `clipboard` solo si se recuerda).
- [ ] `npm run release` verde, `release/NalaSetup.exe`.
- [ ] Commit `chore: release 0.4.0 (fase 4)`.

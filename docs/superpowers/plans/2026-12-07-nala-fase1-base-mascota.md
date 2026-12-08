# Nala · Fase 1 (base + mascota) — Plan de implementación

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Un `NalaSetup.exe` instalable que pone el notch de Nala arriba de la pantalla, con ajustes,
arranque con Windows y la mascota completa (saludo al iniciar, asomarse tras inactividad, saludo al
volver, reacciones a carga/descarga de batería).

**Architecture:** App Tauri 2. Rust (`src-tauri/`) tiene servicios que sondean Windows (inactividad,
batería, pantalla completa, cursor) y emiten eventos; el frontend Svelte 5 (`src/`) dibuja el notch
y la mascota. La lógica de decisión vive en funciones puras con tests (Rust: `cargo test`;
TS: `vitest`). Las llamadas Win32 son envoltorios finos que se verifican a mano.

**Tech Stack:** Tauri 2 · Rust estable (MSVC) · crate `windows` · `serde`/`serde_json` ·
`tauri-plugin-autostart` · `tauri-plugin-single-instance` · `window-vibrancy` · Svelte 5 +
TypeScript + Vite · Vitest.

**Spec:** `docs/superpowers/specs/2026-12-07-nala-design.md` (§3 arquitectura, §4 mascota,
§5.1 notch, §5.13 general, §6 fase 1, §6b decisiones).

## Global Constraints

- Solo Windows 10/11 x64. Instalación por usuario, sin administrador (NSIS `installMode: currentUser`).
- Identificador: `com.elder.nala`. Producto: `Nala`. Ejecutable: `nala.exe`. Instalador final: `NalaSetup.exe`.
- Datos en `%APPDATA%\Nala\` (no en el `app_data_dir` de Tauri).
- Textos de UI en español; textos centralizados en `src/lib/i18n/es.ts` para traducir después.
- Nada de código, imágenes, nombre ni textos de Nusa. La carpeta `extraido/` nunca se toca ni se sube.
- Sin telemetría. La fase 1 no hace peticiones de red.
- Ventana del notch: sin bordes, transparente, siempre encima, sin icono en la barra de tareas, sin robar el foco.
- Una sola webview permanente (notch). La ventana de ajustes se crea al abrirse y se destruye al cerrarse.
- Rendimiento orientativo: < 80 MB de RAM total en reposo (incluido WebView2) y CPU ≈ 0 %. Sondeos: cursor 50 ms solo mientras el cursor está cerca del notch, si no 250 ms; inactividad 1 s; batería 5 s; pantalla completa 1 s.
- Tamaños del notch: pequeño, mediano, grande, extra grande = 100/115/130/150 %.
- Inactividad para la mascota: por defecto 2 min, configurable de 1 a 10 min.
- Commits terminan con `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`. Rama de trabajo: `feat/fase1`.

## Fuera de esta fase (a propósito)

- Ordenar páginas, iconos de página y opciones del anillo para agua o tareas: llegan cuando existan
  esas páginas (fases 2–3).
- Sonidos de recordatorio: fase 3.
- Firma del instalador y updater: fase 7.

## Review Focus

1. **Cambia el monitor** (se desconecta el elegido, cambia la resolución o el escalado DPI) → el notch se recoloca centrado arriba; si el monitor elegido no existe, va al principal. Test en Task 4.
2. **`settings.json` corrupto, vacío o de una versión vieja** con campos que faltan → se arranca con valores por defecto para lo que falte, se guarda una copia `settings.json.bak` del corrupto, sin cerrarse. Test en Task 3.
3. **El PC se suspende o pasa ~49 días encendido** (salto del contador de ticks u32 de `GetLastInputInfo`) → la inactividad se calcula con resta envolvente; al reanudar cuenta como "fuera" y la primera tecla dispara el saludo. Test en Task 7.
4. **PC sin batería o batería "desconocida"** (`BatteryFlag` 128 o 255, `ACLineStatus` 255) → no hay reacciones de batería ni errores. Test en Task 7.
5. **Eventos que se pisan** (conectas el cargador mientras la mascota está asomada; vuelves durante el saludo de inicio) → las reacciones cortas se encolan por prioridad y al terminar se vuelve al estado de fondo correcto (asomada si sigues fuera, oculta si estás). Test en Task 8.

---

### Task 1: Toolchain de compilación

**Files:** ninguno (entorno).

- [ ] **Step 1: Comprobar qué falta**

Run: `rustc --version; cargo --version; winget --version; Get-Command link.exe -ErrorAction SilentlyContinue`
Expected: se ve qué de Rust/MSVC falta (hoy faltan Rust y las Build Tools).

- [ ] **Step 2: Pedir permiso a Elder y luego instalar las Build Tools de VS con C++**

Antes de descargar, confirmar en el chat: "Visual Studio 2022 Build Tools, workload C++ (~5 GB), vía winget, de Microsoft". Tras su sí:
Run: `winget install --id Microsoft.VisualStudio.2022.BuildTools --override "--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended" --accept-package-agreements --accept-source-agreements`
Expected: termina con "Successfully installed". No aceptar acuerdos sin el sí de Elder.

- [ ] **Step 3: Instalar Rust (rustup) tras el mismo permiso**

Run: `winget install --id Rustlang.Rustup --accept-package-agreements --accept-source-agreements`, después en una terminal nueva `rustup default stable-x86_64-pc-windows-msvc`
Expected: `rustc --version` imprime una versión estable `x86_64-pc-windows-msvc`.

- [ ] **Step 4: Verificar**

Run: `cargo --version; rustup show active-toolchain`
Expected: toolchain `stable-x86_64-pc-windows-msvc`.

---

### Task 2: Esqueleto Tauri + Svelte con tests funcionando

**Files:**
- Create: `package.json`, `vite.config.ts`, `tsconfig.json`, `index.html`, `settings.html`, `src/main.ts`, `src/settings-main.ts`, `src/App.svelte`, `src/settings/SettingsApp.svelte`, `src/lib/i18n/es.ts`
- Create: `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json`, `src-tauri/build.rs`, `src-tauri/src/main.rs`, `src-tauri/src/lib.rs`, `src-tauri/capabilities/default.json`, `src-tauri/icons/*`
- Create: `README.md`
- Test: `src/lib/smoke.test.ts`, test `smoke` en `src-tauri/src/lib.rs`

**Interfaces:**
- Produces: `npm run dev` (Vite), `npm run tauri dev`, `npm test` (vitest run), `cargo test --manifest-path src-tauri/Cargo.toml`. Entradas Vite: `index.html` (notch) y `settings.html` (ajustes). `es.ts` exporta `const es = { ... } as const` y `t(key: keyof typeof es): string`.

- [ ] **Step 1: Crear rama**

Run: `git switch -c feat/fase1` (desde `docs/nala-design`, que ya tiene spec y plan).

- [ ] **Step 2: Generar plantilla en carpeta temporal y moverla al repo**

Run (scratch): `npm create tauri-app@latest nala-tmp -- --template svelte-ts --manager npm --identifier com.elder.nala --yes`, luego mover su contenido a la raíz del repo sin pisar `docs/`, `.gitignore`, `extraido/`.
Expected: `npm install` sin errores.

- [ ] **Step 3: Configurar `tauri.conf.json`**

`productName: "Nala"`, `mainBinaryName: "nala"`, `identifier: "com.elder.nala"`. Ventana `notch`: `url: "index.html"`, `transparent: true`, `decorations: false`, `alwaysOnTop: true`, `skipTaskbar: true`, `focus: false`, `shadow: false`, `resizable: false`, `visible: false` (Rust la muestra tras colocarla), `width: 640`, `height: 300`. Bundle: `targets: ["nsis"]`, `windows.nsis.installMode: "currentUser"`. Cargo feature `tauri` → `"tray-icon"`. Añadir entrada `settings.html` en `vite.config.ts` (`build.rollupOptions.input`). Añadir `vitest` como devDependency y script `"test": "vitest run"`.

- [ ] **Step 4: Escribir tests humo**

```ts
// src/lib/smoke.test.ts
import { t } from './i18n/es';
test('i18n devuelve texto en español', () => { expect(t('appName')).toBe('Nala'); });
```
```rust
#[cfg(test)] mod tests { #[test] fn smoke() { assert_eq!(2 + 2, 4); } }
```

- [ ] **Step 5: Ejecutar tests**

Run: `npm test; cargo test --manifest-path src-tauri/Cargo.toml`
Expected: ambos PASS.

- [ ] **Step 6: Ejecutar la app**

Run: `npm run tauri dev`
Expected: compila y se abre (aún sin colocar). Cerrar.

- [ ] **Step 7: README mínimo y commit**

README: qué es Nala, requisitos (Rust MSVC, Node), `npm install`, `npm run tauri dev`, `npm test`, `npm run release`.
```bash
git add -A ':!extraido' && git commit -m "feat: esqueleto Tauri 2 + Svelte 5 con tests"
```

---

### Task 3: Ajustes persistentes

**Files:**
- Create: `src-tauri/src/settings.rs`, `src/lib/settings.ts`
- Modify: `src-tauri/src/lib.rs` (registrar estado y comandos)
- Test: tests en `src-tauri/src/settings.rs`

**Interfaces:**
- Produces (Rust):
  - `#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)] #[serde(default, rename_all = "camelCase")] pub struct Settings`. Campos y valores por defecto:
    - `version: u32 = 1`, `user_name: String = "Elder"`, `start_with_windows: bool = false`, `autostart_prompted: bool = false`
    - `notch_size: NotchSize = Medium`; `pub enum NotchSize { Small, Medium, Large, ExtraLarge }` con `fn scale(&self) -> f64` → 1.0 / 1.15 / 1.30 / 1.50
    - `minimal_notch: bool = true`, `attach: Attach = Joined`; `pub enum Attach { Joined, Floating }`
    - `monitor_id: Option<String> = None`, `hide_in_fullscreen: bool = true`, `open_on: OpenOn = Hover`; `pub enum OpenOn { Hover, Click }`
    - `animation_speed: f64 = 1.0` (0.5–2.0), `motion_blur: bool = false`, `glass: bool = true`, `glass_tint: String = "#1a1a2e"`
    - `ring: Ring = Battery`; `pub enum Ring { Battery, None }`
    - `mascot: MascotSettings`; `pub struct MascotSettings { enabled = true, idle_minutes: u32 = 2, greet_on_start = true, peek_when_away = true, wave_on_return = true, sleep_when_long_away = true, battery_reactions = true }`
  - `pub fn load_from(dir: &Path) -> Settings`, `pub fn save_to(dir: &Path, s: &Settings) -> io::Result<()>` (escritura atómica: `settings.json.tmp` + rename), `pub fn data_dir() -> PathBuf` (= `%APPDATA%\Nala`, la crea), `pub fn sanitize(s: Settings) -> Settings` (aplica límites: `idle_minutes` 1..=10, `animation_speed` 0.5..=2.0, tinte `#rrggbb` o vuelve al defecto).
  - Estado `SettingsState(Mutex<Settings>)`. Comandos: `get_settings() -> Settings`, `set_settings(settings: Settings) -> Result<Settings, String>` (sanitiza, guarda y emite `nala://settings` con el valor nuevo).
- Produces (TS): `src/lib/settings.ts` exporta `type Settings` y `type MascotSettings` (espejo camelCase), `const defaultSettings: Settings` y `const defaultMascotSettings: MascotSettings` (mismos valores que en Rust), `getSettings(): Promise<Settings>`, `saveSettings(s: Settings): Promise<Settings>`, `onSettings(cb: (s: Settings) => void): Promise<UnlistenFn>`, y un store Svelte `settings` sincronizado.

- [ ] **Step 1: Escribir tests que fallan**

```rust
#[test] fn defaults_when_missing() { let d = tempdir(); assert_eq!(load_from(d.path()), Settings::default()); }
#[test] fn roundtrip() { let d = tempdir(); let mut s = Settings::default(); s.user_name = "Ana".into(); save_to(d.path(), &s).unwrap(); assert_eq!(load_from(d.path()), s); }
#[test] fn corrupt_file_backed_up_and_defaults() { let d = tempdir(); fs::write(d.path().join("settings.json"), "{no json").unwrap(); assert_eq!(load_from(d.path()), Settings::default()); assert!(d.path().join("settings.json.bak").exists()); }
#[test] fn old_version_missing_fields_get_defaults() { let d = tempdir(); fs::write(d.path().join("settings.json"), r#"{"version":1,"userName":"Ana"}"#).unwrap(); let s = load_from(d.path()); assert_eq!(s.user_name, "Ana"); assert_eq!(s.mascot.idle_minutes, 2); }
#[test] fn sanitize_clamps() { let mut s = Settings::default(); s.mascot.idle_minutes = 0; s.animation_speed = 9.0; s.glass_tint = "rojo".into(); let s = sanitize(s); assert_eq!((s.mascot.idle_minutes, s.animation_speed, s.glass_tint.as_str()), (1, 2.0, "#1a1a2e")); }
#[test] fn size_scales() { assert_eq!(NotchSize::ExtraLarge.scale(), 1.5); assert_eq!(NotchSize::Medium.scale(), 1.15); }
```
(`tempdir` de la dev-dependency `tempfile`.)

- [ ] **Step 2: Ejecutar y verificar que fallan**

Run: `cargo test --manifest-path src-tauri/Cargo.toml settings`
Expected: FAIL (no compila: `load_from` no existe).

- [ ] **Step 3: Implementar `settings.rs` y los comandos**

`serde(default)` en todas las structs da la migración de campos faltantes. Si el archivo es inválido: renombrarlo a `.bak` (sustituyendo un `.bak` previo) y devolver los valores por defecto.

- [ ] **Step 4: Ejecutar tests**

Run: `cargo test --manifest-path src-tauri/Cargo.toml settings`
Expected: PASS (6 tests).

- [ ] **Step 5: Commit**

```bash
git add src-tauri/src/settings.rs src-tauri/src/lib.rs src-tauri/Cargo.toml src/lib/settings.ts
git commit -m "feat: ajustes persistentes en %APPDATA%\\Nala con migración y respaldo"
```

---

### Task 4: Ventana del notch: colocación, clics que atraviesan y pantalla completa

**Files:**
- Create: `src-tauri/src/notch/mod.rs`, `src-tauri/src/notch/geometry.rs`, `src-tauri/src/notch/fullscreen.rs`, `src-tauri/src/notch/win32.rs`
- Modify: `src-tauri/src/lib.rs`
- Test: tests en `geometry.rs` y `fullscreen.rs`

**Interfaces:**
- Consumes: `Settings` (Task 3).
- Produces:
  - `geometry.rs`:
    - `pub struct Rect { pub x: i32, pub y: i32, pub w: i32, pub h: i32 }` con `fn contains(&self, px: i32, py: i32) -> bool`
    - `pub struct MonitorInfo { pub id: String, pub rect: Rect, pub scale: f64, pub primary: bool }`
    - `pub fn pick_monitor<'a>(monitors: &'a [MonitorInfo], wanted: Option<&str>) -> Option<&'a MonitorInfo>` (el elegido; si no existe, el principal; si no hay principal, el primero)
    - `pub fn window_rect(mon: &MonitorInfo, base_w: i32, base_h: i32, attach: Attach) -> Rect` (tamaño físico = base × `mon.scale`, centrado horizontal; `y` = arriba del monitor si `Joined`, + 8 px × scale si `Floating`)
    - Constantes: `NOTCH_WINDOW_BASE: (i32, i32) = (640, 300)` (cabe el notch expandido a 150 % más la zona de la mascota bajo la píldora)
  - `fullscreen.rs`: `pub fn is_fullscreen(fg: Option<&Rect>, fg_class: &str, monitor: &Rect) -> bool`. Verdadero si la ventana en primer plano cubre todo el monitor y su clase no es `Progman`, `WorkerW` ni `Shell_TrayWnd`.
  - `win32.rs` (envoltorios sin tests): `list_monitors() -> Vec<MonitorInfo>` (de `app.available_monitors()`), `foreground() -> Option<(Rect, String)>` (`GetForegroundWindow` + `GetWindowRect` + `GetClassNameW`), `cursor_pos() -> (i32, i32)` (`GetCursorPos`), `make_no_activate(hwnd)` (añade `WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW` con `SetWindowLongPtrW`).
  - `mod.rs`:
    - `pub fn place(app: &AppHandle)`: coloca y muestra la ventana `notch` según los ajustes; se llama al iniciar, al cambiar ajustes y cada 2 s si cambia la lista de monitores
    - comando `set_hit_rect(x: f64, y: f64, w: f64, h: f64)`: rect en px CSS relativo a la ventana, guardado en estado
    - hilo de cursor: `set_ignore_cursor_events(!hit.contains(cursor))`
    - hilo de pantalla completa: oculta o muestra el notch y emite `nala://fullscreen` (`bool`)

- [ ] **Step 1: Tests que fallan**

```rust
// geometry.rs
fn mon(id:&str,x:i32,w:i32,scale:f64,primary:bool)->MonitorInfo{MonitorInfo{id:id.into(),rect:Rect{x,y:0,w,h:1080},scale,primary}}
#[test] fn picks_wanted() { let m=[mon("A",0,1920,1.0,true),mon("B",1920,2560,1.5,false)]; assert_eq!(pick_monitor(&m,Some("B")).unwrap().id,"B"); }
#[test] fn missing_monitor_falls_back_to_primary() { let m=[mon("A",0,1920,1.0,false),mon("B",1920,1920,1.0,true)]; assert_eq!(pick_monitor(&m,Some("Z")).unwrap().id,"B"); }
#[test] fn no_monitors_none() { assert!(pick_monitor(&[],None).is_none()); }
#[test] fn centered_top_scaled() { let m=mon("B",1920,2560,1.5,true); let r=window_rect(&m,640,300,Attach::Joined); assert_eq!(r, Rect{x:1920+(2560-960)/2,y:0,w:960,h:450}); }
#[test] fn floating_offset() { let m=mon("A",0,1920,1.0,true); assert_eq!(window_rect(&m,640,300,Attach::Floating).y, 8); }
// fullscreen.rs
#[test] fn video_fullscreen() { let m=Rect{x:0,y:0,w:1920,h:1080}; assert!(is_fullscreen(Some(&m),"Chrome_WidgetWin_1",&m)); }
#[test] fn desktop_is_not_fullscreen() { let m=Rect{x:0,y:0,w:1920,h:1080}; assert!(!is_fullscreen(Some(&m),"WorkerW",&m)); assert!(!is_fullscreen(Some(&m),"Progman",&m)); }
#[test] fn maximized_window_is_not_fullscreen() { let m=Rect{x:0,y:0,w:1920,h:1080}; let r=Rect{x:0,y:0,w:1920,h:1032}; assert!(!is_fullscreen(Some(&r),"Notepad",&m)); }
#[test] fn none_foreground() { assert!(!is_fullscreen(None,"",&Rect{x:0,y:0,w:1,h:1})); }
```

- [ ] **Step 2: Verificar que fallan**

Run: `cargo test --manifest-path src-tauri/Cargo.toml notch`
Expected: FAIL (no compila).

- [ ] **Step 3: Implementar `geometry.rs` y `fullscreen.rs`**

- [ ] **Step 4: Verificar que pasan**

Run: `cargo test --manifest-path src-tauri/Cargo.toml notch`
Expected: PASS (9 tests).

- [ ] **Step 5: Implementar `win32.rs` y `mod.rs` y engancharlos en `lib.rs` `setup`**

Features del crate `windows`: `Win32_Foundation`, `Win32_UI_WindowsAndMessaging`, `Win32_Graphics_Gdi`. Id de monitor = `Monitor::name()`. Llamar a `make_no_activate` antes de mostrar la ventana.

- [ ] **Step 6: Verificar a mano**

Run: `npm run tauri dev`
Expected:
- La ventana aparece centrada arriba y no aparece en la barra de tareas.
- Al hacer clic en el escritorio fuera de la píldora el clic llega al escritorio.
- Al abrir un vídeo de YouTube a pantalla completa el notch se oculta, y vuelve al salir.

- [ ] **Step 7: Commit**

```bash
git add src-tauri/src/notch src-tauri/src/lib.rs src-tauri/Cargo.toml
git commit -m "feat: colocación del notch, clics que atraviesan y ocultar en pantalla completa"
```

---

### Task 5: Interfaz del notch (píldora, expandir, reloj, anillo, páginas)

**Files:**
- Create: `src/notch/Notch.svelte`, `src/notch/Pill.svelte`, `src/notch/StatusRing.svelte`, `src/notch/openState.ts`, `src/pages/registry.ts`, `src/pages/home/HomePage.svelte`
- Modify: `src/App.svelte`, `src/lib/i18n/es.ts`
- Test: `src/notch/openState.test.ts`, `src/pages/registry.test.ts`

**Interfaces:**
- Consumes: store `settings` (Task 3), comando `set_hit_rect` (Task 4), evento `nala://battery` (Task 7; hasta entonces el anillo muestra vacío).
- Produces:
  - `openState.ts`: `type OpenEvent = 'enter'|'leave'|'click'|'timeout'`; `function nextOpen(open: boolean, ev: OpenEvent, mode: 'hover'|'click'): boolean`; constantes `OPEN_DELAY_MS = 150`, `CLOSE_DELAY_MS = 400`.
  - `registry.ts`: `interface NalaPage { id: string; title: string; icon: string; component: Component; compact?: Component }`; `registerPage(p: NalaPage): void`; `pages(): NalaPage[]` (orden de registro); la página `home` se registra en `HomePage.svelte`.
  - Medidas base de la píldora (× escala del tamaño): cerrada 200×34; mínima 140×28 (si `minimalNotch` y no suena nada; en fase 1 siempre "no suena nada"); abierta 560×180; radio 17 cerrada y 28 abierta. `Notch.svelte` llama a `set_hit_rect` con el rect actual de la píldora más la zona de la mascota cuando esta es visible.
  - Página `home`: hora `HH:mm`, fecha larga en español (`Intl.DateTimeFormat('es', { dateStyle: 'full' })`) y `StatusRing` (porcentaje de batería o nada según `ring`).
  - Animación: la duración base de 280 ms se divide por `animationSpeed`; si `motionBlur`, el contenido entra con `filter: blur(6px)` → `0`.

- [ ] **Step 1: Tests que fallan**

```ts
// openState.test.ts
test('hover abre con enter y cierra con leave', () => { expect(nextOpen(false,'enter','hover')).toBe(true); expect(nextOpen(true,'leave','hover')).toBe(false); });
test('en modo click, enter no abre y click alterna', () => { expect(nextOpen(false,'enter','click')).toBe(false); expect(nextOpen(false,'click','click')).toBe(true); expect(nextOpen(true,'click','click')).toBe(false); });
test('leave en modo click cierra', () => { expect(nextOpen(true,'leave','click')).toBe(false); });
// registry.test.ts
test('mantiene orden de registro y rechaza ids duplicados', () => { registerPage(a); registerPage(b); expect(pages().map(p=>p.id)).toEqual(['a','b']); expect(()=>registerPage(a)).toThrow(); });
```

- [ ] **Step 2: Verificar que fallan**

Run: `npm test`
Expected: FAIL (módulos no existen).

- [ ] **Step 3: Implementar `openState.ts` y `registry.ts`**

- [ ] **Step 4: Verificar que pasan**

Run: `npm test`
Expected: PASS.

- [ ] **Step 5: Implementar los componentes**

Fondo de la píldora: `glassTint` con alfa 0.85 (Task 6 añade el vidrio real). Los retardos de apertura y cierre con `setTimeout` usando las constantes.

- [ ] **Step 6: Verificar a mano**

Run: `npm run tauri dev`
Expected:
- Píldora con la hora; al pasar el ratón se abre con animación y muestra la fecha.
- Al salir se cierra.
- Cambiar el tamaño en `settings.json` (con la app cerrada) a `extraLarge` se ve más grande.

- [ ] **Step 7: Commit**

```bash
git add src/notch src/pages src/App.svelte src/lib/i18n/es.ts
git commit -m "feat: píldora del notch con apertura, reloj, anillo y registro de páginas"
```

---

### Task 6: Vidrio esmerilado

**Files:**
- Create: `src-tauri/src/notch/glass.rs`
- Modify: `src-tauri/src/notch/mod.rs`, `src/notch/Pill.svelte`
- Test: tests en `glass.rs`

**Interfaces:**
- Consumes: `Settings.glass`, `Settings.glass_tint`; datos de batería (`SystemStatusFlag` de `GetSystemPowerStatus` = ahorro de batería).
- Produces:
  - `pub enum GlassMode { Acrylic, Fallback }`
  - `pub fn glass_mode(enabled: bool, transparency_on: bool, battery_saver: bool) -> GlassMode`
  - `fn transparency_on() -> bool`: lee `HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize\EnableTransparency`; si falta, `true`.
  - Evento `nala://glass` con `"acrylic" | "fallback"`. En `Fallback`, la píldora usa el tinte opaco 0.92.

- [ ] **Step 1: Tests que fallan**

```rust
#[test] fn acrylic_only_when_all_allow() { assert_eq!(glass_mode(true,true,false), GlassMode::Acrylic); }
#[test] fn fallback_cases() { for (e,t,b) in [(false,true,false),(true,false,false),(true,true,true)] { assert_eq!(glass_mode(e,t,b), GlassMode::Fallback); } }
```

- [ ] **Step 2: Verificar que fallan · Step 3: Implementar · Step 4: Verificar que pasan**

Run: `cargo test --manifest-path src-tauri/Cargo.toml glass` → FAIL, luego PASS.

- [ ] **Step 5: Aplicar acrylic (spike acotado)**

Aplicar `window_vibrancy::apply_acrylic(&window, Some(tint_rgba))` y recortar la ventana con `SetWindowRgn` / `CreateRoundRectRgn` al rect de la píldora (más la mascota si se ve). El recorte se actualiza con cada `set_hit_rect`.
- **Criterio de aceptación:** sin rectángulo borroso visible fuera de la píldora y sin parpadeo apreciable al abrir o cerrar.
- **Si no se cumple** tras un intento razonable: dejar `GlassMode::Fallback` siempre, anotarlo en el README como limitación conocida y seguir. No bloquear la fase.

- [ ] **Step 6: Verificar a mano y commit**

Expected:
- Con la transparencia de Windows activada se ve vidrio (o el fallback documentado).
- Al desactivar la transparencia en Configuración, la píldora pasa a opaca en ≤ 5 s.

```bash
git add src-tauri/src/notch src/notch/Pill.svelte && git commit -m "feat: vidrio esmerilado con fallback opaco"
```

---

### Task 7: Servicios de inactividad y batería

**Files:**
- Create: `src-tauri/src/presence.rs`, `src-tauri/src/battery.rs`
- Modify: `src-tauri/src/lib.rs`, `src-tauri/Cargo.toml`
- Test: tests en ambos archivos

**Interfaces:**
- Consumes: `Settings.mascot.idle_minutes`.
- Produces:
  - `presence.rs`:
    - `pub fn idle_ms(now_tick: u32, last_input_tick: u32) -> u32` (`now_tick.wrapping_sub(last_input_tick)`)
    - `pub struct Presence { away: bool }` con `pub fn update(&mut self, idle_ms: u32, threshold_ms: u32) -> Option<PresenceEvent>`
    - `pub enum PresenceEvent { Away, Returned { away_ms: u64 } }`
    - Va a "fuera" cuando `idle_ms >= threshold_ms`; vuelve cuando `idle_ms < 1500`.
    - Hilo cada 1 s con `GetLastInputInfo` + `GetTickCount`; emite `nala://presence` `{ "kind": "away" }` o `{ "kind": "returned", "awayMs": n }`.
  - `battery.rs`:
    - `pub struct PowerSample { pub ac: Option<bool>, pub percent: Option<u8>, pub has_battery: bool, pub saver: bool }`
    - `pub fn sample_from(ac_line: u8, flag: u8, percent: u8, status_flag: u8) -> PowerSample`: `ac_line` 0/1/255 → Some(false)/Some(true)/None; `has_battery = flag != 128 && flag != 255`; `percent` 255 → None; `saver = status_flag == 1`.
    - `pub fn diff(prev: Option<&PowerSample>, cur: &PowerSample) -> Vec<BatteryEvent>`
    - `pub enum BatteryEvent { Plugged, Unplugged, Full, Low, Critical }`: `Low` al cruzar hacia abajo el 20 %, `Critical` el 10 %, `Full` al llegar a 100 % con cargador. Sin batería → siempre vacío.
    - Hilo cada 5 s; emite `nala://battery` `{ ac, percent, hasBattery, saver, events: [...] }`.
  - Features del crate `windows`: `Win32_UI_Input_KeyboardAndMouse`, `Win32_System_SystemInformation`, `Win32_System_Power`.

- [ ] **Step 1: Tests que fallan**

```rust
// presence.rs
#[test] fn wraps_tick_counter() { assert_eq!(idle_ms(5, u32::MAX - 4), 10); }
#[test] fn away_then_returned_once() { let mut p=Presence::default(); assert_eq!(p.update(119_000,120_000),None); assert_eq!(p.update(120_000,120_000),Some(PresenceEvent::Away)); assert_eq!(p.update(300_000,120_000),None); assert!(matches!(p.update(200,120_000),Some(PresenceEvent::Returned{..}))); assert_eq!(p.update(200,120_000),None); }
#[test] fn resume_from_sleep_huge_idle_counts_as_away() { let mut p=Presence::default(); assert_eq!(p.update(3_600_000,120_000),Some(PresenceEvent::Away)); }
// battery.rs
#[test] fn desktop_without_battery_no_events() { let s=sample_from(1,128,255,0); assert!(!s.has_battery); assert!(diff(None,&s).is_empty()); assert!(diff(Some(&s),&s).is_empty()); }
#[test] fn unknown_battery_no_events() { let s=sample_from(255,255,255,0); assert!(diff(None,&s).is_empty()); }
#[test] fn plug_unplug() { let a=sample_from(0,1,50,0); let b=sample_from(1,8,50,0); assert_eq!(diff(Some(&a),&b),vec![BatteryEvent::Plugged]); assert_eq!(diff(Some(&b),&a),vec![BatteryEvent::Unplugged]); }
#[test] fn low_and_critical_once_when_crossing() { let s=|p| sample_from(0,0,p,0); assert_eq!(diff(Some(&s(21)),&s(20)),vec![BatteryEvent::Low]); assert!(diff(Some(&s(20)),&s(19)).is_empty()); assert_eq!(diff(Some(&s(11)),&s(10)),vec![BatteryEvent::Critical]); }
#[test] fn full_when_reaching_100_on_ac() { assert_eq!(diff(Some(&sample_from(1,8,99,0)),&sample_from(1,0,100,0)),vec![BatteryEvent::Full]); }
#[test] fn first_sample_emits_nothing() { assert!(diff(None,&sample_from(1,8,50,0)).is_empty()); }
```

- [ ] **Step 2: Verificar que fallan**

Run: `cargo test --manifest-path src-tauri/Cargo.toml presence battery`
Expected: FAIL.

- [ ] **Step 3: Implementar la lógica pura y los hilos**

- [ ] **Step 4: Verificar que pasan**

Run: `cargo test --manifest-path src-tauri/Cargo.toml`
Expected: PASS (todos).

- [ ] **Step 5: Verificar a mano**

Con `idle_minutes = 1`, en `npm run tauri dev`:
- Tras 1 min sin tocar nada aparece `away` en la consola de devtools.
- Al mover el ratón aparece `returned`.
- Desenchufar y enchufar el cargador produce `Unplugged` y `Plugged`.

- [ ] **Step 6: Commit**

```bash
git add src-tauri/src/presence.rs src-tauri/src/battery.rs src-tauri/src/lib.rs src-tauri/Cargo.toml
git commit -m "feat: servicios de inactividad y batería"
```

---

### Task 8: La mascota

**Files:**
- Create: `src/mascot/machine.ts`, `src/mascot/Mascot.svelte`, `src/mascot/mascot.css`
- Modify: `src/notch/Notch.svelte`, `src/lib/i18n/es.ts`
- Test: `src/mascot/machine.test.ts`

**Interfaces:**
- Consumes: eventos `nala://presence` y `nala://battery` (Task 7), `nala://fullscreen` (Task 4), `settings.mascot` y `settings.userName` (Task 3).
- Produces (`machine.ts`, puro, el tiempo entra como parámetro):
  - `type Background = 'hidden' | 'peek' | 'sleep'`
  - `type Reaction = 'greet' | 'wave' | 'charge' | 'discharge' | 'full'`
  - `type Mood = 'ok' | 'tired' | 'alert'`
  - `interface MascotState { background: Background; reaction: Reaction | null; reactionUntil: number; queue: Reaction[]; mood: Mood; awaySince: number | null }`
  - `type MascotEvent = { kind: 'start' } | { kind: 'away' } | { kind: 'returned' } | { kind: 'battery'; events: ('Plugged'|'Unplugged'|'Full'|'Low'|'Critical')[]; percent: number | null; ac: boolean | null } | { kind: 'tick' }`
  - `function initial(): MascotState`
  - `function step(s: MascotState, ev: MascotEvent, now: number, cfg: MascotSettings): MascotState`
  - Constantes:
    - `DURATION = { greet: 4000, wave: 3000, charge: 3500, discharge: 3000, full: 3000 }`
    - `SLEEP_AFTER_MS = 10 * 60_000`
    - `PRIORITY = { greet: 5, wave: 4, charge: 3, discharge: 3, full: 2 }`
  - Reglas:
    - Una reacción nueva con mayor prioridad que la actual la reemplaza (la actual se descarta).
    - Con menor o igual prioridad, se encola sin duplicados.
    - `tick` cierra la reacción vencida y saca la siguiente de la cola.
    - `away` → `background = 'peek'` (si `peekWhenAway`).
    - `tick` con `now - awaySince >= SLEEP_AFTER_MS` → `'sleep'` (si `sleepWhenLongAway`).
    - `returned` → `background = 'hidden'` + `wave` (si `waveOnReturn`).
    - `start` → `greet` (si `greetOnStart`).
    - Batería: `Plugged` → `charge`, `Unplugged` → `discharge`, `Full` → `full` (si `batteryReactions`).
    - `mood`: sin cargador y `percent < 10` → `'alert'`; `< 20` → `'tired'`; si no → `'ok'`.
    - `enabled = false` → todo oculto y sin reacciones.
- Textos (es.ts):
  - `mascot.greet = "¡Hola, {name}!"`, `mascot.wave = "¡Volviste!"`
  - `mascot.charge = "¡Energía!"`, `mascot.discharge = "¡Uy, a batería!"`, `mascot.full = "Puedes desconectar"`

- [ ] **Step 1: Tests que fallan**

```ts
const cfg = defaultMascotSettings; // todos true, idleMinutes 2
test('start saluda 4 s y luego se oculta', () => { let s = step(initial(), {kind:'start'}, 0, cfg); expect(s.reaction).toBe('greet'); s = step(s,{kind:'tick'},4001,cfg); expect(s.reaction).toBeNull(); expect(s.background).toBe('hidden'); });
test('away asoma, tras 10 min duerme, returned saluda y oculta', () => { let s = step(initial(),{kind:'away'},0,cfg); expect(s.background).toBe('peek'); s = step(s,{kind:'tick'},600_000,cfg); expect(s.background).toBe('sleep'); s = step(s,{kind:'returned'},600_500,cfg); expect(s.background).toBe('hidden'); expect(s.reaction).toBe('wave'); });
test('enchufar mientras está asomada: reacción y vuelve a asomarse', () => { let s = step(initial(),{kind:'away'},0,cfg); s = step(s,{kind:'battery',events:['Plugged'],percent:50,ac:true},1000,cfg); expect(s.reaction).toBe('charge'); s = step(s,{kind:'tick'},4600,cfg); expect(s.reaction).toBeNull(); expect(s.background).toBe('peek'); });
test('volver durante el saludo de inicio: wave se encola tras greet', () => { let s = step(initial(),{kind:'start'},0,cfg); s = step(s,{kind:'returned'},1000,cfg); expect(s.reaction).toBe('greet'); expect(s.queue).toEqual(['wave']); s = step(s,{kind:'tick'},4001,cfg); expect(s.reaction).toBe('wave'); });
test('mood por batería', () => { const b=(p:number,ac:boolean)=>step(initial(),{kind:'battery',events:[],percent:p,ac},0,cfg).mood; expect(b(9,false)).toBe('alert'); expect(b(15,false)).toBe('tired'); expect(b(15,true)).toBe('ok'); expect(b(80,false)).toBe('ok'); });
test('desactivada no reacciona', () => { const off={...cfg,enabled:false}; const s=step(initial(),{kind:'start'},0,off); expect(s.reaction).toBeNull(); expect(s.background).toBe('hidden'); });
test('sin peekWhenAway no se asoma', () => { const s=step(initial(),{kind:'away'},0,{...cfg,peekWhenAway:false}); expect(s.background).toBe('hidden'); });
```

- [ ] **Step 2: Verificar que fallan**

Run: `npm test`
Expected: FAIL.

- [ ] **Step 3: Implementar `machine.ts`**

- [ ] **Step 4: Verificar que pasan**

Run: `npm test`
Expected: PASS.

- [ ] **Step 5: Dibujar y animar `Mascot.svelte`**

Diseño original en SVG inline (~64×64 px base × escala):
- Cara redonda color crema `#FFE8C7`, contorno suave.
- Dos ojos grandes oscuros con brillo blanco; mejillas rosadas `#FF9EAA`; boca pequeña.
- Una manita para saludar.

Animaciones CSS por estado:
- `peek`: sube desde debajo de la píldora hasta asomar ojos y frente, mira a izquierda y derecha cada ~6 s, parpadea cada 3–5 s al azar.
- `sleep`: ojos cerrados (arcos) y "z" flotando.
- `greet`/`wave`: sale entera bajo la píldora, la mano oscila 3 veces y aparece un bocadillo con el texto.
- `charge`: rayo amarillo junto a la cara, ojos felices `^ ^`, pequeño rebote.
- `discharge`: ojos abiertos de sorpresa y boca en "o"; el rayo se apaga.
- `full`: sonrisa amplia y destello.

`mood`:
- `tired`: párpados a media altura.
- `alert`: gota de sudor y rojo suave en el contorno.

Mientras el cargador está conectado, un rayito fijo de 10 px junto a la píldora.

Todas las duraciones se dividen por `animationSpeed`. Oculta si `nala://fullscreen` es `true`. `Notch.svelte` despacha `{kind:'start'}` al montar, `tick` cada 250 ms solo si hay reacción activa o `awaySince` definido, y amplía `set_hit_rect` con la caja de la mascota cuando se ve.

- [ ] **Step 6: Verificar a mano (con `idle_minutes = 1`)**

Run: `npm run tauri dev`
Expected:
- Al iniciar saluda "¡Hola, Elder!".
- Tras 1 min sin tocar nada se asoma; al mover el ratón saluda "¡Volviste!".
- Enchufar el cargador muestra el rayo y la cara feliz; desenchufar muestra "¡Uy, a batería!".

- [ ] **Step 7: Commit**

```bash
git add src/mascot src/notch/Notch.svelte src/lib/i18n/es.ts
git commit -m "feat: mascota de Nala con saludo, asomarse, dormir y reacciones de batería"
```

---

### Task 9: Ajustes, bandeja, arranque con Windows y una sola instancia

**Files:**
- Create: `src-tauri/src/tray.rs`, `src-tauri/src/windows_mgr.rs`, `src/settings/sections/General.svelte`, `src/settings/sections/NotchSection.svelte`, `src/settings/sections/MascotSection.svelte`, `src/notch/StartupCard.svelte`
- Modify: `src-tauri/src/lib.rs`, `src-tauri/Cargo.toml`, `src-tauri/capabilities/default.json`, `src/settings/SettingsApp.svelte`, `src/notch/Notch.svelte`, `src/lib/i18n/es.ts`
- Test: `src/settings/sections/autostart.test.ts`

**Interfaces:**
- Consumes: `get_settings` / `set_settings` y `Settings` (Task 3); `place` (Task 4); lista de monitores (comando nuevo `list_monitors_cmd() -> Vec<MonitorInfo>` en `notch/mod.rs`).
- Produces:
  - `windows_mgr.rs`: `pub fn open_settings(app: &AppHandle)`. Crea la ventana `settings` (`settings.html`, 720×560, con bordes, centrada, título "Nala · Ajustes") o la enfoca si existe; al cerrarla se destruye.
  - `tray.rs`: icono de bandeja con menú "Ajustes" → `open_settings`, "Recolocar notch" → `place`, "Salir" → `app.exit(0)`. Clic izquierdo → `open_settings`.
  - Plugins registrados en `lib.rs`:
    - `tauri_plugin_single_instance::init(|app, _, _| open_settings(app))`, registrado el **primero**
    - `tauri_plugin_autostart::init(MacosLauncher::LaunchAgent, Some(vec!["--autostart"]))`
  - Al guardar ajustes, `start_with_windows` se sincroniza con `app.autolaunch().enable()/disable()`.
  - `src/settings/sections/autostart.ts`: `function shouldShowStartupCard(s: Settings): boolean` = `!s.autostartPrompted && !s.startWithWindows`.
  - `StartupCard.svelte`: tarjeta en el notch abierto con "¿Iniciar con Windows?" · "Listo cada vez que entras" · botones "Ahora no" / "Activar". Ambos ponen `autostartPrompted = true`; "Activar" además `startWithWindows = true`.
  - Secciones de ajustes:
    - **General:** iniciar con Windows; tu nombre.
    - **Notch:** tamaño; notch mínimo; pegado o flotando; monitor (esquema clicable de monitores); ocultar en pantalla completa; abrir con hover o clic; velocidad de animación; desenfoque de movimiento; vidrio y tinte; anillo junto al reloj.
    - **Mascota:** activada; minutos de inactividad (1–10); interruptores de saludo al iniciar, asomarse, dormirse, saludar al volver y reacciones de batería.
  - Notch: clic derecho en la píldora → `open_settings`.

- [ ] **Step 1: Test que falla**

```ts
test('tarjeta de inicio solo la primera vez y si no está activado', () => {
  expect(shouldShowStartupCard({...defaultSettings, autostartPrompted:false, startWithWindows:false})).toBe(true);
  expect(shouldShowStartupCard({...defaultSettings, autostartPrompted:true, startWithWindows:false})).toBe(false);
  expect(shouldShowStartupCard({...defaultSettings, autostartPrompted:false, startWithWindows:true})).toBe(false);
});
```

- [ ] **Step 2: Verificar que falla · Step 3: Implementar · Step 4: Verificar que pasa**

Run: `npm test` → FAIL, luego PASS.

- [ ] **Step 5: Implementar bandeja, ventana de ajustes, plugins y secciones**

Añadir a `capabilities/default.json` los permisos `autostart:default` y los de eventos y comandos propios para las ventanas `notch` y `settings`.

- [ ] **Step 6: Verificar a mano**

Expected:
- El icono de bandeja abre Ajustes.
- Cambiar el tamaño o el monitor recoloca el notch al instante.
- Activar "Iniciar con Windows" crea la entrada `Nala` en `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`; desactivarlo la borra.
- Abrir `nala.exe` otra vez no crea un segundo notch: abre Ajustes.
- La tarjeta aparece una sola vez.

- [ ] **Step 7: Commit**

```bash
git add -A ':!extraido' && git commit -m "feat: ajustes, bandeja, arranque con Windows e instancia única"
```

---

### Task 10: Instalador y aceptación de la fase

**Files:**
- Create: `scripts/release.ps1`
- Modify: `package.json` (script `"release": "powershell -ExecutionPolicy Bypass -File scripts/release.ps1"`), `README.md`

**Interfaces:**
- Produces: `release/NalaSetup.exe` (carpeta `release/` añadida a `.gitignore`).

- [ ] **Step 1: Escribir `scripts/release.ps1`**

Ejecuta `npm test`, `cargo test --manifest-path src-tauri/Cargo.toml` y `npm run tauri build`. Copia `src-tauri/target/release/bundle/nsis/Nala_*_x64-setup.exe` a `release/NalaSetup.exe`. Sale con error si algún paso falla.

- [ ] **Step 2: Ejecutar**

Run: `npm run release`
Expected: tests PASS y existe `release/NalaSetup.exe` (aprox. < 10 MB).

- [ ] **Step 3: Aceptación en el PC de Elder (manual, con él)**

1. Instalar con `NalaSetup.exe`: no pide administrador y se instala en `%LOCALAPPDATA%\Programs\Nala\nala.exe`.
2. Al abrir, la mascota saluda "¡Hola, Elder!" y la tarjeta pregunta por iniciar con Windows → Activar.
3. Reiniciar el PC: Nala arranca sola y saluda.
4. 2 minutos sin tocar nada: se asoma. 10 minutos más: se duerme. Mover el ratón: "¡Volviste!".
5. Desenchufar y enchufar el cargador: animaciones de descarga y carga.
6. Pantalla completa (vídeo o juego): el notch desaparece y vuelve.
7. RAM total de `nala.exe` y sus procesos `msedgewebview2.exe` en el Administrador de tareas tras 5 min de reposo; anotar la cifra en el README.
8. Desinstalar desde Configuración → Aplicaciones: se quita, y la entrada de arranque desaparece.

- [ ] **Step 4: Commit y subir la rama**

```bash
git add scripts/release.ps1 package.json README.md .gitignore
git commit -m "chore: script de release y aceptación de la fase 1"
git push -u origin feat/fase1
```
(El push necesita que Elder confirme; ver credenciales de git en su PC.)

# Nala fase 8 — arrastrar al notch, navegación, ocultar y estilo nuevo — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Soltar archivos en el notch, pasar de página con flechas y touchpad, ocultar el notch vacío, y el aspecto "Negro y color" en el notch y en Ajustes (barra lateral con buscador).

**Architecture:** Lógica nueva como funciones puras con tests (Rust `notch/drop.rs`; TS `notch/swipe.ts`, `notch/hideState.ts`, `mascot/visible.ts`, `settings/search.ts`); los componentes solo las conectan. El ocultar se hace en el frontend: el notch cerrado se vuelve transparente y el área clicable que se envía a Rust pasa a ser una franja fina arriba.

**Tech Stack:** Tauri 2, Rust (windows crate), Svelte 5, Vitest, cargo test.

**Spec:** `docs/superpowers/specs/2026-12-08-nala-fase8-design.md` (amplía `2026-12-07-nala-design.md`)

## Global Constraints

- Textos de la interfaz en español; nada de la marca Nusa ("Pro", nombres, iconos).
- Ajustes nuevos con valor por defecto en Rust (`settings.rs`) y TS (`lib/settings.ts`); ajustes antiguos siguen cargando.
- `version` de ajustes pasa de 1 a 2; la migración apaga `glass` una sola vez.
- Negro del notch `#000`; tarjetas `#141416` / `#1c1c1f`; Ajustes fondo `#0b0b0d`, barra lateral `#000`; interruptor encendido `#30d158`.
- Colores por página (hex exactos): home `#ffffff`, todo `#30d158`, water `#64d2ff`, pomodoro `#ff453a`, music `#ff375f`, calendar `#ff6b3d`, weather `#0a84ff`, prayer `#40c8c0`, shelf `#ffd60a`, widgets `#bf5af2`, chat `#ff9f0a`, today `#5e5ce6`.
- Sin teclas de flecha del teclado; sin dar la vuelta al llegar a la primera/última página.
- Cargo: `export PATH="$HOME/.cargo/bin:$PATH"`; escribir archivos siempre en UTF-8.
- Versión final 0.8.0.

## Review Focus

- Arrastrar un archivo hasta el notch con el notch oculto, pegado o flotante, a 150 % y en el segundo monitor: se despliega en la Estantería y el soltar funciona; al terminar, los clics fuera vuelven a pasar.
- Mantener pulsado el botón fuera de Nala (arrastrar una ventana por su barra de título cerca del borde superior): Nala no roba el arrastre ni se queda aceptando el ratón después.
- Touchpad con inercia (muchos eventos `wheel` tras soltar los dedos): una sola página por gesto; desplazamiento vertical en una lista larga no cambia de página.
- Notch oculto con música sonando, letra, mascota reaccionando o un toast: se ven; al terminar vuelve a ocultarse sin parpadeo y sin dejar un área clicable invisible grande.
- Búsqueda en Ajustes con tildes y mayúsculas ("notificacion", "PANTALLA") y sin resultados: filtra bien y muestra "Sin resultados" en vez de una lista vacía.

---

### Task 1: Soltar archivos en el notch

**Files:**
- Create: `src-tauri/src/notch/drop.rs`
- Modify: `src-tauri/src/notch/mod.rs` (hilo de cursor, `mod drop;`)

**Interfaces:**
- Produces: `pub fn accept_mouse(inside_hit: bool, in_drop_zone: bool, left_down: bool) -> bool` y `pub fn drop_zone(hit: Rect, scale: f64) -> Rect` (hit ampliado 48 px CSS × `scale` por cada lado).

- [ ] **Step 1: Confirmar la causa (systematic-debugging).** Leer `spawn_cursor_thread`: durante un arrastre OLE el cursor está fuera del rect clicable pequeño (o el cambio llega tarde), la ventana sigue con `WS_EX_TRANSPARENT` y Windows no la ofrece como destino. Anotar en el ledger lo confirmado y lo que queda sin poder reproducir (no se lanza la app).
- [ ] **Step 2: Tests que fallan** en `drop.rs`:

```rust
#[test] fn inside_always_accepts() { assert!(accept_mouse(true, false, false)); }
#[test] fn drag_near_the_notch_accepts() { assert!(accept_mouse(false, true, true)); }
#[test] fn hover_near_without_button_passes_through() { assert!(!accept_mouse(false, true, false)); }
#[test] fn button_down_far_away_passes_through() { assert!(!accept_mouse(false, false, true)); }
#[test] fn zone_grows_48_css_px_scaled() {
    let z = drop_zone(Rect { x: 100, y: 0, w: 200, h: 34 }, 1.5);
    assert_eq!((z.x, z.y, z.w, z.h), (28, -72, 344, 178));
}
```
- [ ] **Step 3:** `cargo test --lib notch::drop` → FAIL (no existen).
- [ ] **Step 4: Implementar** y usar en el hilo de cursor: `left_down` con `GetAsyncKeyState(VK_LBUTTON) < 0`; `ignoring = !accept_mouse(inside, drop_zone(hit, scale).contains(cx, cy), left_down)`. Con botón pulsado sondear cada 30 ms.
- [ ] **Step 5:** `cargo test --lib` → PASS.
- [ ] **Step 6: Commit** `fix: soltar archivos en el notch (acepta el ratón durante un arrastre cercano)`.

### Task 2: Flechas y gesto del touchpad

**Files:**
- Create: `src/notch/swipe.ts`, `src/notch/swipe.test.ts`
- Modify: `src/notch/Notch.svelte`

**Interfaces:**
- Produces: `type SwipeState = { acc: number; lockedUntil: number; lastT: number }`, `initialSwipe(): SwipeState`, `swipeStep(s: SwipeState, e: { dx: number; dy: number; t: number }): { state: SwipeState; step: -1 | 0 | 1 }`, `stepPage(index: number, count: number, step: -1 | 0 | 1): number`.
- Reglas: ignora eventos con `|dy| >= |dx|`; acumula `dx`; al pasar ±60 da un paso (dx positivo = página siguiente) y bloquea hasta que pasen 300 ms sin eventos (cada evento durante el bloqueo lo alarga); el acumulado se reinicia si pasan 300 ms entre eventos.

- [ ] **Step 1: Tests que fallan:**

```ts
it('un gesto largo con inercia da un solo paso', () => {
  let s = initialSwipe(); const steps: number[] = [];
  for (let i = 0; i < 40; i++) { const r = swipeStep(s, { dx: 15, dy: 1, t: i * 16 }); s = r.state; steps.push(r.step); }
  expect(steps.filter((x) => x !== 0)).toEqual([1]);
});
it('tras 300 ms de calma se puede volver a pasar', () => { /* gesto, pausa de 400 ms, gesto → dos pasos */ });
it('el desplazamiento vertical no cambia de página', () => { /* dx 5, dy 40 repetido → todos 0 */ });
it('hacia la izquierda es -1', () => { /* dx -20 ×5 → [-1] */ });
it('stepPage no da la vuelta', () => {
  expect(stepPage(0, 4, -1)).toBe(0); expect(stepPage(3, 4, 1)).toBe(3); expect(stepPage(1, 4, 1)).toBe(2);
});
```
- [ ] **Step 2:** `npx vitest run src/notch/swipe.test.ts` → FAIL.
- [ ] **Step 3: Implementar** `swipe.ts`. En `Notch.svelte`: `onwheel` en el contenido abierto (si `!$typing && !$ocr`, `preventDefault` solo cuando el evento es horizontal); botones `‹ ›` (`.arrow.l/.r`, círculos 26 px `#1c1c1f`, atenuados en los extremos, solo con >1 página); el punto activo pasa a barrita de 16 px.
- [ ] **Step 4:** `npx vitest run` y `npm run check` → PASS, 0 errores.
- [ ] **Step 5: Commit** `feat: flechas y gesto del touchpad para cambiar de página`.

### Task 3: Ajustes v2 (vidrio apagado una vez) y opción de ocultar

**Files:**
- Modify: `src-tauri/src/settings.rs`, `src/lib/settings.ts`, `src/lib/settings.test.ts`, `src/settings/sections/NotchSection.svelte`

**Interfaces:**
- Produces: campo `hide_when_idle: bool` / `hideWhenIdle: boolean` (default `false`); `version` default 2; `glass` default `false`; `fn migrate(s: Settings) -> Settings` llamado en `load_from` antes de `sanitize`.

- [ ] **Step 1: Tests que fallan** (Rust):

```rust
#[test] fn v1_with_glass_is_migrated_to_black_once() {
    // settings.json = {"version":1,"glass":true} → glass false, version 2
}
#[test] fn v2_keeps_glass_if_the_user_turned_it_on() {
    // {"version":2,"glass":true} → glass true
}
#[test] fn hide_when_idle_defaults_off() { assert!(!Settings::default().hide_when_idle); }
```
  y en TS: `DEFAULT_SETTINGS.hideWhenIdle === false`, `DEFAULT_SETTINGS.glass === false`, `DEFAULT_SETTINGS.version === 2`.
- [ ] **Step 2:** `cargo test --lib settings` y `npx vitest run src/lib/settings.test.ts` → FAIL.
- [ ] **Step 3: Implementar.** En `NotchSection.svelte`: interruptor "Ocultar el notch cuando no lo uso" (hint: "Se despliega al pasar el ratón por el borde de arriba"), "Fondo de vidrio", y el selector de tinte solo con `glass` encendido.
- [ ] **Step 4:** tests Rust y TS → PASS; `npm run check` limpio.
- [ ] **Step 5: Commit** `feat: ajustes v2 (negro por defecto) y opción de ocultar el notch`.

### Task 4: Ocultar el notch vacío

**Files:**
- Create: `src/notch/hideState.ts`, `src/notch/hideState.test.ts`, `src/mascot/visible.ts`, `src/mascot/visible.test.ts`
- Modify: `src/notch/Notch.svelte`, `src/mascot/Mascot.svelte`

**Interfaces:**
- Consumes: `hideWhenIdle` (Task 3); `MascotState` de `mascot/machine.ts`.
- Produces: `notchHidden(o: { hideWhenIdle: boolean; open: boolean; mode: 'minimal' | 'clock' | 'music' | 'lyric'; toast: boolean; ocr: boolean; mascotReacting: boolean }): boolean`; `mascotVisible(s: MascotState, hideWhenIdle: boolean): boolean`; store `mascotReacting: Writable<boolean>` en `mascot/visible.ts` (lo escribe `Mascot.svelte`).

- [ ] **Step 1: Tests que fallan:**

```ts
const base = { hideWhenIdle: true, open: false, mode: 'clock' as const, toast: false, ocr: false, mascotReacting: false };
it('oculto solo si está vacío', () => expect(notchHidden(base)).toBe(true));
it('música, letra, toast, OCR, abierto o mascota lo muestran', () => {
  for (const o of [{ mode: 'music' }, { mode: 'lyric' }, { toast: true }, { ocr: true }, { open: true }, { mascotReacting: true }])
    expect(notchHidden({ ...base, ...o } as typeof base)).toBe(false);
});
it('con la opción apagada nunca se oculta', () => expect(notchHidden({ ...base, hideWhenIdle: false })).toBe(false));
// mascotVisible: con hideWhenIdle solo con reacción; sin la opción, como hoy (background !== 'hidden' || reacción)
```
- [ ] **Step 2:** `npx vitest run src/notch/hideState.test.ts src/mascot/visible.test.ts` → FAIL.
- [ ] **Step 3: Implementar.** En `Notch.svelte`, con `hidden`: la píldora cerrada con `opacity: 0` (transición con la duración actual) y sin `use:hitArea`; un `<div class="wake" use:hitArea>` del ancho de la forma cerrada y 6 px de alto en `top: 0` que dispara el mismo evento de abrir (hover o clic según `openOn`). Con `hidden` falso la franja no existe. `Mascot.svelte` usa `mascotVisible` y publica `mascotReacting`.
- [ ] **Step 4:** `npx vitest run` y `npm run check` → PASS.
- [ ] **Step 5: Commit** `feat: ocultar el notch cuando está vacío`.

### Task 5: Estilo "Negro y color" en el notch

**Files:**
- Modify: `src/pages/meta.ts`, `src/pages/registry.test.ts`, `src/notch/Notch.svelte`, `src/notch/ToastPill.svelte`, `src/notch/Pill.svelte`, páginas en `src/pages/*/` (títulos, botón principal, número principal, anillos)

**Interfaces:**
- Produces: `PAGE_ACCENT: Record<string, string>` en `meta.ts` (valores de Global Constraints); CSS var `--accent` en `.content` según la página actual (y en el toast según su tipo: notif `#ff453a`, hud `#ffffff`, recordatorio `#ff9f0a`).

- [ ] **Step 1: Test que falla:** cada id de `PAGE_META` tiene un `PAGE_ACCENT` que cumple `/^#[0-9a-f]{6}$/i`.
- [ ] **Step 2:** `npx vitest run src/pages` → FAIL.
- [ ] **Step 3: Implementar** `PAGE_ACCENT` y el estilo: fondo `#000` cuando `glassMode !== 'acrylic'` o `glass` apagado; tarjetas `#141416`; título de página en `var(--accent)`; botón principal de cada página en píldora con fondo `var(--accent)` y texto negro; dato principal 40 px negrita; texto secundario `rgba(255,255,255,.6)`; toasts negros con el icono en `var(--accent)`.
- [ ] **Step 4:** `npx vitest run`, `npm run check` → PASS; `npm run build` sin errores.
- [ ] **Step 5: Commit** `feat: estilo negro y color en el notch`.

### Task 6: Ajustes con barra lateral y buscador

**Files:**
- Create: `src/settings/search.ts`, `src/settings/search.test.ts`, `src/settings/Toggle.svelte`
- Modify: `src/settings/SettingsApp.svelte`, `src/settings/Row.svelte`, todas las secciones en `src/settings/sections/*.svelte` (casillas → `Toggle`)

**Interfaces:**
- Produces: `type SectionInfo = { id: string; label: string; keywords: string[] }`; `normalize(s: string): string` (minúsculas, sin tildes); `filterSections<T extends SectionInfo>(list: T[], q: string): T[]` (vacío → todas; coincide en `label` o en cualquier `keyword`); `Toggle.svelte` con `bind:checked` y `onchange`.

- [ ] **Step 1: Tests que fallan:**

```ts
const list = [{ id: 'notify', label: 'Notificaciones', keywords: ['vista previa'] }, { id: 'notch', label: 'Pantalla', keywords: ['ocultar', 'vidrio'] }];
it('ignora tildes y mayúsculas', () => expect(filterSections(list, 'NOTIFICACION').map((s) => s.id)).toEqual(['notify']));
it('busca en los ajustes de cada sección', () => expect(filterSections(list, 'vídrio').map((s) => s.id)).toEqual(['notch']));
it('vacío devuelve todas', () => expect(filterSections(list, '  ')).toHaveLength(2));
it('sin coincidencias devuelve []', () => expect(filterSections(list, 'xyz')).toEqual([]));
```
- [ ] **Step 2:** `npx vitest run src/settings/search.test.ts` → FAIL.
- [ ] **Step 3: Implementar.** Cada sección con `icon` (emoji), `color` (el de su página si existe; General `#636366`, Pantalla `#0a84ff`, Páginas `#5e5ce6`, HUD `#ff9f0a`, Notificaciones `#ff453a`, Mascota `#ffd60a`, Acerca de `#8e8e93`) y `keywords` (etiquetas de sus filas). La sección `notch` se muestra como "Pantalla". Barra lateral negra 200 px con buscador arriba, "Sin resultados" si no hay; Acerca de al final separado por una línea. Contenido: título 22 px negrita, grupos en tarjetas `#161618` con radio 12 px y filas separadas por `#222`. `Toggle`: 34×20 px, `#30d158` encendido, `#3a3a3d` apagado.
- [ ] **Step 4:** `npx vitest run`, `npm run check` → PASS.
- [ ] **Step 5: Commit** `feat: Ajustes con barra lateral, buscador e interruptores`.

### Task 7: Release 0.8.0

**Files:**
- Modify: `package.json`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json`, `src/lib/changelog.ts`, `README.md`

- [ ] **Step 0: Test que falla** en `src/features/updates/model.test.ts`: `CHANGELOG` tiene una entrada para `version` de `package.json` (importado con `import pkg from '../../../package.json'`). Con 0.8.0 en `package.json` y sin entrada → FAIL.
- [ ] **Step 1:** versión 0.8.0 en los tres archivos; `CHANGELOG['0.8.0']` = `['Suelta archivos directamente en el notch', 'Flechas y gesto del touchpad para cambiar de página', 'Opción para ocultar el notch cuando no lo usas', 'Nuevo estilo negro y color, y Ajustes renovados']`; README con la Fase 8.
- [ ] **Step 2:** `npx vitest run` → PASS (incluido el test del Step 0).
- [ ] **Step 3:** `npm run release` → termina con `==> Listo: release/NalaSetup.exe`.
- [ ] **Step 4: Commit** `chore: release 0.8.0 (fase 8)`.

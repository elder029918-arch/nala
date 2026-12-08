# Nala fase 7 — Notificaciones, página "Hoy", actualizaciones y novedades — Plan de implementación

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Cerrar el diseño: actualizaciones desde las releases de GitHub con aviso, pantalla "Novedades" y "Acerca de"; píldora de notificaciones de Windows (si la identidad de paquete es viable) y página "Hoy" con notificaciones recientes y resumen de la semana.

**Architecture:** Actualizaciones con `tauri-plugin-updater` (firmas verificadas). La clave pública entra en tiempo de compilación por la variable `NALA_UPDATER_PUBKEY` (el script de release la lee de `src-tauri/updater.pub`); sin clave, la comprobación queda desactivada y Ajustes lo explica. Las notificaciones usan `UserNotificationListener`, que exige identidad de paquete: un paquete *sparse* (`AppxManifest.xml` con `AllowExternalContent` + manifiesto de la app con `<msix>`), firmado con un certificado autofirmado de confianza solo en el PC de Elder (§6b). Nala sondea cada 2 s, emite las nuevas por `nala://notification` y las guarda solo en memoria. Sin identidad, todo lo demás funciona y Ajustes muestra los pasos.

**Tech Stack:** Tauri 2, `tauri-plugin-updater` 2, `tauri-plugin-process` 2 (reinicio), Svelte 5, `windows` 0.62 (+ `UI_Notifications`, `UI_Notifications_Management`, `ApplicationModel`, `Win32_Storage_Packaging_Appx`), Windows SDK (`makeappx`, `signtool`), NSIS hooks.

**Spec:** `docs/superpowers/specs/2026-12-07-nala-design.md` (§5.12, §5.13, §6b Releases y "Solo para el PC de Elder")

## Global Constraints

- Acciones que el plan **no ejecuta** (las hace Elder, documentadas en README y Ajustes): generar la clave del updater (`npx tauri signer generate -w %USERPROFILE%\.tauri\nala.key`, con su contraseña), crear y confiar el certificado (`npm run notify-setup`, que pide permisos de administrador solo para importar el `.cer` en `LocalMachine\TrustedPeople`), subir releases a GitHub. El código y los scripts quedan listos.
- Updater: endpoint `https://github.com/elder029918-arch/nala/releases/latest/download/latest.json`. Comprueba al iniciar (tras 30 s) y cada 6 h. Aviso en el notch: "Nala {v} está lista" con botones "Actualizar ahora" (descarga, instala y reinicia) y "Después" (no vuelve a avisar de esa versión hasta el próximo inicio). Sin red: silencio. `release.ps1`: si existe `TAURI_SIGNING_PRIVATE_KEY_PATH`/`TAURI_SIGNING_PRIVATE_KEY` y `src-tauri/updater.pub`, genera artefactos firmados y `release/latest.json`; si no, compila igual y avisa "Actualizaciones sin firmar: ver README".
- Novedades: tarjeta en el notch al primer inicio tras actualizar ("Novedades de Nala {v}" + 3–5 puntos de `CHANGELOG` de esa versión, botón "Entendido"). No aparece en la primera instalación. Ajuste `lastSeenVersion: string` (vacío = primera vez).
- Acerca de (sección nueva en Ajustes): versión, "Buscar actualizaciones", estado del updater, créditos: LRCLIB (letras), Open-Meteo (clima), Frankfurter y open.er-api.com (divisas); "Hecha por y para Elder".
- Notificaciones — ajustes: `notifications: { enabled: true, preview: true }`. Con `preview: false` solo se muestra el remitente (app) — el texto ni se guarda en el store del frontend.
- Notificaciones — datos: `{ id, app, aumid, title, body, at }`, como mucho 50 en memoria, nunca en disco ni en logs. Píldora: icono 🔔 + app + título (+ cuerpo si preview), 6 s; clic → abre la app (`shell:AppsFolder\<AUMID>`, AUMID validado: letras, dígitos, `.`, `_`, `-`, `!`); retenidas en pantalla completa como los avisos. "Limpiar" vacía la lista de Nala (no borra nada en Windows).
- Estado de notificaciones (`notify_status`): `noIdentity` | `denied` | `ok` | `unsupported`, con texto en Ajustes → Notificaciones y en la página Hoy.
- Paquete: `Identity Name="Elder.Nala" Publisher="CN=Nala (Elder)"`, versión `X.Y.Z.0` de la app, `Application Id="Nala" Executable="nala.exe"`, capacidades `runFullTrust` y `uap3:userNotificationListener`. El instalador NSIS registra el paquete con `Add-AppxPackage -ExternalLocation` si el `.msix` firmado está en los recursos y lo quita al desinstalar.
- Página `today` 📰 "Hoy" (activada, después de `home` en el orden por defecto): notificaciones recientes (últimas 5, "Limpiar") y resumen de la semana: tareas hechas, eventos que quedan, agua media de 7 días, foco de la semana.

## Review Focus

- Sin identidad de paquete (lo normal hasta que Elder haga `notify-setup`): ningún error ni hilo en bucle; estado `noIdentity` y el resto de Nala intacto.
- Notificación con texto muy largo, emojis o sin título: la píldora recorta a una línea y nunca rompe el layout; sin título muestra la app.
- `preview: false` cambiado con notificaciones ya en la lista: el texto desaparece de la página Hoy al momento.
- Actualizar con el notch en uso (chat escribiendo, OCR abierto): el aviso no roba el foco ni tapa el chat; "Después" no repite el aviso de la misma versión en esa sesión.
- `lastSeenVersion` de una versión futura (bajada de versión) o vacía en una instalación existente: ni bloqueo ni tarjeta repetida en cada inicio.

---

### Task 1: Actualizaciones, Novedades y Acerca de

**Files:** Create `src-tauri/src/updates.rs`, `src/features/updates/{model.ts,model.test.ts,store.ts}`, `src/lib/changelog.ts`, `src/notch/UpdateCard.svelte`, `src/notch/NewsCard.svelte`, `src/settings/sections/AboutSection.svelte`; Modify `Cargo.toml` (updater, process), `lib.rs`, `capabilities/default.json`, `settings.rs`/`settings.ts` (`lastSeenVersion`), `Notch.svelte` (cartas), `SettingsApp.svelte`, `scripts/release.ps1`, `build.rs` (re-ejecutar si cambia `NALA_UPDATER_PUBKEY`).

**Interfaces (Produces):**
- Rust: `updates_status() -> { enabled: bool, current: String }`; `updates_check() -> Result<Option<{ version, notes }>, String>` (None si no hay o sin clave); `updates_install() -> Result<(), String>` (descarga + instala + reinicia). Pura: `pubkey() -> Option<&'static str>` desde `option_env!("NALA_UPDATER_PUBKEY")` (vacía = None).
- TS: `compareVersions(a, b): -1|0|1` (semver X.Y.Z, inválida = 0.0.0); `shouldShowNews(lastSeen: string, current: string): boolean` (vacía → false, menor → true, igual/mayor → false); `CHANGELOG: Record<string, string[]>` (0.1.0–0.7.0); `newsFor(v): string[]`.
- [ ] Tests: `compareVersions('0.10.0','0.9.9')` → 1; `('0.7.0','0.7.0')` → 0; `('x','0.1.0')` → -1. `shouldShowNews('', '0.7.0')` → false; `('0.6.0','0.7.0')` → true; `('0.7.0','0.7.0')` → false; `('0.9.0','0.7.0')` → false. `newsFor('0.7.0')` 3–5 puntos; versión desconocida → `[]`. Rust: `pubkey()` con variable vacía → None (test de la función auxiliar `parse_pubkey(Option<&str>)`); `lastSeenVersion` por defecto vacío y conservado por `sanitize`.
- [ ] Commit `feat: actualizaciones, novedades y acerca de`.

### Task 2: Notificaciones de Windows (identidad de paquete y escucha)

**Files:** Create `src-tauri/src/notify/{mod.rs,model.rs,win.rs}`, `src-tauri/packaging/AppxManifest.xml`, `src-tauri/packaging/nala.manifest` (manifiesto de la app con `<msix>` + controles comunes v6), `src-tauri/windows/hooks.nsh`, `scripts/notify-setup.ps1`, `scripts/notify-package.ps1`; Modify `build.rs` (`WindowsAttributes::app_manifest`), `tauri.conf.json` (hooks NSIS, recurso opcional `packaging/Nala.msix`), `Cargo.toml`, `lib.rs`, `settings.rs`/`settings.ts` (`notifications`).

**Interfaces (Produces):**
- `model.rs` (puro): `NotifItem { id: u32, app: String, aumid: String, title: String, body: String, at: i64 }`; `new_items(seen: &HashSet<u32>, current: Vec<NotifItem>) -> Vec<NotifItem>` (orden por `at`); `valid_aumid(s) -> bool`; `package_version("0.7.0") -> "0.7.0.0"`; `trim_text(s, max)` (recorta por caracteres, sin romper UTF-8, a 200).
- `win.rs`: `has_identity() -> bool` (`GetCurrentPackageFullName`); `request_access() -> Status`; `read_toasts() -> Vec<NotifItem>` (título = primer texto del binding `ToastGeneric`, cuerpo = el resto unido por " · ").
- Comandos: `notify_status() -> Status`; `notify_open(aumid: String)`. Hilo: si `notifications.enabled` y estado `ok`, sondea cada 2 s y emite `nala://notification` con las nuevas (sin cuerpo si `preview` está apagado); si no, duerme 10 s y re-comprueba ajustes. Sin identidad no crea el hilo de sondeo.
- `notify-package.ps1`: rellena la versión en el manifiesto, `makeappx pack /nv`, firma con el certificado `CN=Nala (Elder)` de `CurrentUser\My` si existe; deja `src-tauri/packaging/Nala.msix`. `notify-setup.ps1` (lo ejecuta Elder): crea el certificado si falta, exporta el `.cer` y pide elevación solo para importarlo en `LocalMachine\TrustedPeople`; después `npm run release` incluye el `.msix`.
- [ ] Tests Rust: `new_items` devuelve solo ids no vistos y ordenados; `valid_aumid` acepta `Microsoft.WindowsTerminal_8wekyb3d8bbwe!App` y rechaza `a b`, `..\x`, `cmd&calc`; `package_version`; `trim_text` con emojis no corta un carácter; ajustes `notifications` por defecto `{enabled: true, preview: true}`.
- [ ] Verificación sin cambiar el sistema: `makeappx pack /nv` del manifiesto sin firmar termina con código 0 (valida el XML); `cargo build` con el manifiesto embebido arranca (la app sin identidad informa `noIdentity`).
- [ ] Commit `feat: notificaciones de Windows con identidad de paquete`.

### Task 3: Píldora de notificaciones, página Hoy y ajustes

**Files:** Create `src/features/notify/{model.ts,model.test.ts,store.ts}`, `src/notch/NotifPill.svelte`, `src/pages/today/TodayPage.svelte`, `src/features/today/{summary.ts,summary.test.ts}`, `src/settings/sections/NotifySection.svelte`; Modify `pages/meta.ts`, `pages/index.ts`, `settings.rs`/`settings.ts` (página `today` en `KNOWN_PAGES` tras `home`), `Notch.svelte`, `SettingsApp.svelte`, `App.svelte`, `i18n/es.ts`.

**Interfaces:**
- Consumes: Task 2 (`nala://notification`, `notify_status`, `notify_open`), `weekSummary` (fase 6), `last7` (agua), `focusLog` (Pomodoro).
- `addNotif(list, n, max = 50)`: sin duplicados por id, más reciente primero; `notifLine(n, preview): { who, text }` (sin título → app; sin preview → text vacío).
- `weekStats({ todos, events, water, pomo, now, weekStart }): { tasksDone, eventsLeft, waterAvgMl, focusMs }`.
- [ ] Tests: `addNotif` recorta a 50 y no duplica; `notifLine` sin preview no expone el cuerpo y sin título usa la app; `weekStats` con datos de ejemplo (agua media de 7 días con días vacíos = 0; foco suma solo los días de esta semana); orden por defecto incluye `today` tras `home`.
- [ ] Commit `feat: píldora de notificaciones y página Hoy`.

### Task 4: Release 0.7.0

- [ ] Versión 0.7.0, `CHANGELOG` y README (Fase 7; pasos: clave del updater, `notify-setup`, publicar `NalaSetup.exe` + `latest.json` en la release de GitHub).
- [ ] `npm run release` verde (sin clave: avisa y compila sin firmar). Commit `chore: release 0.7.0 (fase 7)`.

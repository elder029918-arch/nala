# Traspaso: notch abierto con el acabado de Nusa

Escrito el 9 dic 2026 a las 23:40 para que otra IA (u otra sesión) termine el trabajo.
Responde a Elder en español.

## Estado del repositorio

- Repo: `C:\Users\Elder\Documents\nala`, rama `feat/fase9`, remoto `elder029918-arch/nala`.
- La versión **0.9.3** está publicada (etiqueta `v0.9.3`; GitHub Actions compila, firma y publica sola cuando se sube una etiqueta `vX.Y.Z`).
- Hay un commit local con la versión **0.9.4**, sin subir: tamaño «Auto», icono en la ventana de Ajustes y «Notch mínimo» que se esconde.
  - **Subir solo con permiso explícito de Elder**: `git push origin feat/fase9`, luego `git tag v0.9.4` y `git push origin v0.9.4`.
  - Antes de etiquetar, la versión debe coincidir en `package.json`, `src-tauri/tauri.conf.json` y `src-tauri/Cargo.toml`, más una entrada en `src/lib/changelog.ts`.
- Pruebas: `npx vitest run`, `npx svelte-check --threshold error` y `cd src-tauri && cargo test --lib` (en Bash: `export PATH="$HOME/.cargo/bin:$PATH"`).
- `arreglos.md` es solo local: no se sube nunca.

## Lo que pidió Elder y falta

Elder comparó el notch abierto de Nala con el de Nusa (capturas en la conversación) y dijo que el de Nusa «se sigue viendo mucho mejor». Hay que conseguir ese acabado sin copiar la marca ni los textos de Nusa; un estilo Mac genérico está bien.

1. **Vista de música del notch abierto** (`src/pages/music/`, más `src/notch/Notch.svelte`):
   - Carátula grande y redondeada a la izquierda (unos 76 px a escala 1, radio de unos 14 px). Si no hay carátula, un cuadro gris oscuro con una nota musical.
   - A la derecha, una fila con el anillo de estado (`StatusRing`), la fecha en gris y la hora en negrita, por ejemplo «mié 9 dic. 2026 **11:25** p. m.». Debajo, el título en blanco y negrita («Nada sonando» cuando no suena nada).
   - Barra de progreso fina con los tiempos `00:00` / `-00:00` a cada lado, en gris.
   - Controles: anterior / reproducir / siguiente, centrados y grandes; a la izquierda un botón de letra (bocadillo) y a la derecha el volumen.
   - Flechas `‹` `›` tenues en los bordes laterales para cambiar de página.
2. **Barra de páginas**: hoy hay puntos y, con «Iconos de página», un icono al pasar por ellos. Nusa enseña una píldora oscura abajo, centrada, con los iconos de cada página (música en rosa cuando está activa; estantería, tareas, pomodoro, oración) y, tras un separador, un engranaje que abre Ajustes. Se ve al pasar el ratón por la zona de los puntos; si no, solo los puntos. Las páginas y sus iconos y colores ya existen en `src/pages/meta.ts` (`PAGE_ACCENT`) y en `registry.ts` / `order.ts`.
3. **Iconos de Ajustes**: la barra lateral usa emojis sobre cuadros de color (`src/settings/SettingsApp.svelte`, lista `sections`). Nusa usa glifos blancos lisos sobre el cuadro de color, que es probablemente lo que Elder echa en falta («aún sigue sin verse el icono en los ajustes»). Cambiar los emojis por SVG blancos sencillos de 14 px (engranaje, monitor, páginas, nota, reloj, check, gota, calendario, nube, luna, piezas, cajón, bocadillo, micrófono, móvil, altavoz, campana, pata, «i»).
   - En la 0.9.4 ya se añadió el icono de la cachorrita a la ventana de Ajustes (`src-tauri/src/windows_mgr.rs`). La tarjeta de Nala arriba de la barra lateral usa `src/settings/nala-icon.png`; comprobar en la app instalada que se ve.
   - Si no era eso a lo que se refería Elder, preguntarle con una captura.
4. **Comprobar en la app real** el «Notch mínimo» nuevo: sin nada sonando, el notch debe desaparecer y volver con un aviso (toast), al enchufar el cargador (aviso de batería), con música, al hablar con Nala o al pasar el ratón por el borde de arriba. Si el aviso de batería no existe como toast, añadirlo en `src/notch/toastMap.ts` / `toastStore.ts`.

## Cómo probar sin Tauri

- `.claude/launch.json` tiene `dev` (Vite en `http://127.0.0.1:1420`; abre `/settings.html` o `/index.html`) y `movil-mock`.
- Sin Tauri, los ajustes usan los valores por defecto; las llamadas `invoke` fallan sin romper la página.

## Reglas que no se rompen

- No subir a GitHub ni crear etiquetas sin un «sí» de Elder para esa vez.
- No cerrar el proceso de Nala: pedir a Elder que la cierre desde la bandeja.
- No leer claves de firma (`%USERPROFILE%\.tauri\nala.key`), contraseñas ni el `.pfx`.
- Las pruebas no tocan ni cierran ventanas de Elder.
- Nada de audio, transcripciones ni capturas de pantalla guardadas en disco o logs.

# Nala

Un notch con mascota para Windows: una píldora arriba de la pantalla con música, Pomodoro, tareas,
agua, calendario y una carita que se asoma cuando te levantas del PC y te saluda al volver.

Diseño: [docs/superpowers/specs/2026-12-07-nala-design.md](docs/superpowers/specs/2026-12-07-nala-design.md)

## Requisitos

- Windows 10/11 x64
- [Rust](https://rustup.rs) (toolchain `stable-x86_64-pc-windows-msvc`) y Visual Studio Build Tools con C++
- Node.js 20+ y WebView2 (ya viene en Windows 11)

## Desarrollo

```powershell
npm install
npm run tauri dev      # abre Nala en modo desarrollo
npm test               # tests del frontend (Vitest)
cargo test --manifest-path src-tauri/Cargo.toml   # tests de Rust
npm run release        # tests + build + release/NalaSetup.exe
```

## Funciones

- **Fase 1:** notch arriba de la pantalla (tamaños, monitor, pegado o flotante, oculto a pantalla
  completa), mascota que saluda al iniciar, se asoma cuando te levantas, se duerme y te saluda al
  volver, reacciones de batería, arranque con Windows.
- **Fase 2:** música de cualquier app con controles multimedia de Windows (carátula, progreso,
  anterior/pausa/siguiente), letras sincronizadas con píldora en vivo, páginas ordenables con
  iconos, HUD de volumen, brillo, Bloq Mayús e idioma del teclado, y avisos de batería, Wi‑Fi e
  internet y auriculares Bluetooth.
- **Fase 3:** Pomodoro con rondas y descansos, tareas con hora de inicio y fin (se escriben desde el
  notch), agua con meta diaria, botella y avisos repartidos en el día, calendario iCal (vista de mes
  y semana, eventos de hoy), recordatorios con sonido opcional y anillo de batería, agua o tareas.
- **Fase 4:** estantería (arrastra archivos al notch, sácalos arrastrando, ábrelos o cópialos),
  historial de portapapeles de texto (50 elementos; ignora gestores de contraseñas) y OCR sin
  conexión con `Ctrl + Alt + T` (eliges un área y su texto se copia).
- **Fase 5:** "Pregúntale a Nala" con `Ctrl + Alt + Space`: chat en el notch con respuestas a trozos,
  matemática sin conexión (`12 × 7 =`), divisas con la tasa del día (`100 usd a mxn =`) y
  traducción lado a lado con Tab. Desde el OCR se puede preguntar o traducir el texto.
- **Fase 6:** clima ([Open-Meteo](https://open-meteo.com): ubicación de Windows o ciudad buscada,
  pronóstico de 3 días), horas de oración calculadas en el PC (13 métodos, aviso a la hora o 10 min
  antes, opción de pausar la música; página apagada por defecto, se activa en Ajustes → Páginas) y
  página de widgets (dos a elegir: batería, agua, tareas, esta semana, próxima oración, foco, reloj
  mundial, fase lunar, cuenta atrás y cielo).

## Conectar Groq (tu parte)

Todo lo que rodea a la API está hecho: clave cifrada con DPAPI, modelo en Ajustes, errores claros y
streaming en el notch. Falta la petición HTTP: abre
[`src-tauri/src/ai/groq.rs`](src-tauri/src/ai/groq.rs) y completa los dos `TODO(Elder)` (`stream` y
`validate_key`); el comentario trae el formato de la petición y de las líneas SSE, y
`ai/sse.rs::parse_line` ya las interpreta. Mientras tanto, elige el proveedor "Prueba (sin red)" en
Ajustes → Pregúntale a Nala para probar el chat de punta a punta.

## Instalar

`npm run release` deja el instalador en `release/NalaSetup.exe`. Se instala solo para tu usuario
(sin pedir administrador) en `%LOCALAPPDATA%\Nala\nala.exe`. El arranque con Windows se activa
desde la tarjeta inicial o en Ajustes → General (clic derecho en el notch o icono de la bandeja).

## Datos

Nala guarda sus ajustes y datos en `%APPDATA%\Nala\` (tareas, agua, Pomodoro y estantería en
`data\`, letras descargadas en `lyrics\`). El historial del portapapeles vive solo en memoria salvo
que actives "Recordar tras reiniciar" (entonces se guarda en `data\clipboard.json`). El OCR funciona
sin conexión. No envía telemetría. Solo usa la red para
[LRCLIB](https://lrclib.net) (letras, con título, artista, disco y duración de la canción) y para
descargar el enlace iCal que pegues en Ajustes → Calendario (cada 15 minutos; el enlace no se
guarda en ningún log), para las tasas de cambio ([Frankfurter](https://frankfurter.dev) y, de
respaldo, [open.er-api.com](https://open.er-api.com); como mucho cada 12 h por moneda, guardadas en
`data\rates.json`) y para Groq, solo cuando completes `groq.rs` y guardes tu clave (cifrada en
`groq.key`), y para el clima en [Open-Meteo](https://open-meteo.com) (la ubicación se envía
redondeada a ~1 km, cada 30 min; solo se guarda el último pronóstico en `data\weather.json`). Las
horas de oración se calculan sin conexión.

## Limitaciones conocidas

- **Vidrio:** la píldora se dibuja translúcida (si Windows tiene la transparencia activada y no hay
  ahorro de batería) u opaca, pero sin el desenfoque *acrylic* de Windows. Ese desenfoque se aplica a
  toda la zona visible de la ventana y difuminaría también el área de la mascota bajo la píldora.

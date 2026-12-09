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
- **Fase 7:** notificaciones de Windows en el notch (píldora de 6 s, clic para abrir la app, vista
  previa opcional; nunca se guardan), página **Hoy** (últimas notificaciones y resumen de la semana),
  actualizaciones automáticas firmadas, tarjeta de **Novedades** y sección **Acerca de**.
- **Fase 8:** soltar archivos directamente en el notch, flechas y gesto de dos dedos en el touchpad
  para cambiar de página, opción para ocultar el notch cuando está vacío (se despliega al pasar el
  ratón por el borde de arriba), estilo nuevo **negro y color** y Ajustes con barra lateral y
  buscador.
- **Fase 9:** soltar archivos y carpetas en el notch (destino de arrastre nativo), notch más rápido
  con animación de muelle, **hablar con Nala** (mantén `Ctrl + Espacio`, habla y suelta, o di
  "oye Nala"): abre apps del menú Inicio, controla la música y el volumen, pone música de lo que
  pidas o pregunta en el chat; y **control desde el móvil** (Ajustes → Móvil, con código QR).
- **Fase 9.1:** el móvil como mouse y teclado, micrófono en la página del móvil (ahora HTTPS), y
  Nala abre carpetas, Configuración, webs y archivos, busca en la web y controla el equipo.
- **Fase 9.2:** Nala entiende el español costeño y se entrena con tu voz (Ajustes → Voz), y la
  mascota es ahora un perrito golden que reacciona a todo lo que hace Nala.
- **Fase 9.3:** Nala te contesta en voz alta, cierra apps («cierra Chrome»), pone música en
  YouTube Music, el chat escrito también hace órdenes, y «oye Nala» acepta más formas de llamarla.
- **Fase 9.4:** los ajustes y las correcciones de voz ya no se pierden al reiniciar ni al actualizar
  (el paquete de identidad desviaba lo que Nala escribía), y Whisper recibe un audio más limpio
  (filtro antes de bajar a 16 kHz, volumen ajustado) con el modelo completo `whisper-large-v3`.

## Hablar con Nala (voz)

- **Con clave de Groq e internet:** lo que dices se transcribe con Groq Whisper; el audio solo vive
  en memoria y nunca se guarda ni se escribe en registros.
- **Sin internet o sin clave:** Windows entiende una lista fija de órdenes en el propio PC ("abre
  Spotify", "pausa", "siguiente", "sube el volumen"…). Necesita el **paquete de voz en español**:
  Configuración → Hora e idioma → Voz → Agregar idiomas → Español (Ajustes → Voz te lleva ahí).
- **"Nala"** a secas (o «oye Nala», «ey Nala», «oe Nala», «hey Nala») escucha solo esa frase, en el PC y sin
  internet. Con duda solo empieza a escucharte; una orden de una tirada («oye Nala, pausa») exige que
  la haya oído claro. Ajustes → Voz muestra en vivo qué oyó la última vez. Se apaga ahí mismo.
- **Nala te contesta en voz alta** lo que hizo o la respuesta a tu pregunta, con las voces de Windows
  (sin internet; se calla en cuanto vuelves a hablar). Con el paquete «Español (México)» habla con
  acento latino. Se apaga en Ajustes → Voz.
- **Cerrar apps:** «cierra Chrome», «ciérrame el wasap» le piden a cada ventana de esa app que se
  cierre, como su X. Si la app solo se escondió en la bandeja (WhatsApp, Spotify, Discord), Nala la
  termina; si muestra una ventana («¿guardar cambios?»), la deja y te avisa. Nunca termina el
  Explorador, el escritorio, WebView2 ni procesos de Windows.
- **El chat escrito** también hace órdenes: «cierra Spotify» o «pon La gota fría en YouTube Music»
  se hacen en vez de explicarse; lo demás se le pregunta a la IA.
- `Ctrl + Espacio` es el autocompletado de VS Code y en algunos teclados cambia de idioma: Ajustes →
  Voz permite usar `Ctrl + Mayús + Espacio` o `Ctrl + Alt + V`.
- Windows debe permitir el micrófono a las apps de escritorio (Configuración → Privacidad →
  Micrófono).
- **Acento costeño:** Nala entiende «ábreme el wasap», «bájale», «súbele», «pásala», «quítala»,
  «dale play», formas de usted («abra», «ponga») y muletillas («ey», «eche», «porfa», «pues»).
  Whisper recibe pistas de acento colombiano, tus palabras y tus apps. Sin internet se prefiere el
  reconocimiento en español latino (Colombia, EE. UU. o México) antes que el de España.
- **Entrenar a Nala** (Ajustes → Voz): lee frases en voz alta; Nala enseña lo que oyó y, si se
  equivocó, guardas la corrección («cuando oigas X, entiende Y»). Solo se guardan las correcciones
  que confirmas y las de «Mis palabras»; el audio nunca se guarda. Necesita la clave de Groq.

## Control desde el móvil

Ajustes → Móvil → "Permitir el control desde el móvil" (apagado por defecto). Escanea el código QR
con el móvil conectado a la misma Wi‑Fi (o con el PC conectado a la zona Wi‑Fi del móvil, que no
necesita datos). La página tiene tres pestañas:

- **Nala:** "Dile algo a Nala" escrito o hablado (🎤), lo que suena, volumen, apps y botones de
  equipo (bloquear, escritorio, captura, apagar con 60 s para cancelar).
- **Mouse:** un dedo mueve el puntero y un toque hace clic; dos dedos desplazan y un toque con dos
  dedos es clic derecho; botón "Mantener" para arrastrar.
- **Teclado:** escribe texto en la ventana activa y teclas/atajos (Enter, flechas, copiar, pegar,
  cambiar de app…).

Mouse y teclado tienen su propio interruptor en Ajustes → Móvil, también apagado por defecto.
Windows no deja escribir en ventanas abiertas como administrador.

La conexión es **HTTPS** con un certificado propio de este PC (su clave se guarda cifrada con
DPAPI). Como no lo firma nadie, el móvil avisa la primera vez: Configuración avanzada → Acceder. Es
lo que permite usar el micrófono del móvil (los navegadores solo lo dejan en páginas seguras). El
dictado del 🎤 lo hace el navegador del móvil y necesita internet en el móvil; sin internet, usa el
micrófono del teclado.

La primera vez Windows pide permiso en el **cortafuegos**: permite las **redes privadas**. Solo
responde a equipos de tu red local, con un token secreto (botón para generar uno nuevo) y límite de
peticiones; usa el puerto 47470.

## Qué puede abrir y hacer Nala

"Abre …" busca, por este orden: una app con ese nombre, carpetas (Descargas, Documentos,
Escritorio, Imágenes, Papelera…), páginas de Configuración (Bluetooth, Wi‑Fi, pantalla, sonido,
Windows Update…), herramientas de Windows (Administrador de tareas, Panel de control, símbolo del
sistema…), webs conocidas (YouTube, Gmail, Netflix, WhatsApp Web…), una dirección ("google punto
com"), y archivos recientes o del Escritorio, Documentos y Descargas. Por seguridad, nunca abre por
voz instaladores ni scripts (.exe, .bat, .ps1, .msi…) de esas carpetas.

También: "busca … (en YouTube)", "bloquea el PC", "apaga / reinicia el PC" (60 s de margen; "cancela
el apagado"), "haz una captura de pantalla", "muestra el escritorio", "cierra la ventana" y "teclea
…" / "escribe aquí …" para escribir en la ventana activa.

## Activar las notificaciones (una vez por PC)

Windows solo deja leer las notificaciones a apps con identidad de paquete. Nala la obtiene con un
paquete "sparse" firmado con un certificado tuyo:

1. En una terminal: `npm run notify-setup` (crea el certificado `CN=Nala Elder` y lo marca como de
   confianza; Windows pide permiso de administrador).
2. Vuelve a generar e instalar Nala (`npm run release` y ejecuta `NalaSetup.exe`).
3. Abre Ajustes → Notificaciones y pulsa **Pedir permiso**.

## Activar las actualizaciones (tu parte)

1. Genera la clave: `npx tauri signer generate -w %USERPROFILE%\.tauri\nala.key` (guarda la
   contraseña; sin ella no podrás publicar más versiones).
2. Copia la clave pública (el contenido de `nala.key.pub`) en `src-tauri/updater.pub`.
3. Antes de `npm run release`, define `TAURI_SIGNING_PRIVATE_KEY` (ruta o contenido de `nala.key`) y
   `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`. Sin ellas el release compila igual, pero sin firmar y sin
   actualizaciones.
4. Crea una release en GitHub con la etiqueta `v0.7.0` y sube `release/NalaSetup.exe` y
   `release/latest.json`. Las versiones instaladas buscan ahí cada 6 h.

## Publicar versiones automáticamente (GitHub Actions)

`.github/workflows/release.yml` compila, prueba, firma y publica la release cuando subes una etiqueta.
Las copias instaladas la encuentran en Acerca de → «Buscar actualizaciones» (o solas cada 6 h).

**Una sola vez — los secretos** (GitHub → tu repositorio → Settings → Secrets and variables →
Actions → New repository secret):

| Secreto | Valor |
|---|---|
| `TAURI_SIGNING_PRIVATE_KEY` | el contenido de `%USERPROFILE%\.tauri\nala.key` (ábrelo con el Bloc de notas y copia todo) |
| `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` | la contraseña de esa clave |
| `NALA_CERT_PFX` | el certificado del paquete de notificaciones en base64 (abajo) |
| `NALA_CERT_PASSWORD` | la contraseña que le pongas al exportarlo |

Para `NALA_CERT_PFX`, en PowerShell (pide una contraseña nueva y deja el texto en el portapapeles):

```powershell
$c = Get-ChildItem Cert:\CurrentUser\My | Where-Object { $_.Subject -eq 'CN=Nala Elder' -and $_.HasPrivateKey }
Export-PfxCertificate -Cert $c -FilePath "$env:TEMP\nala-cert.pfx" -Password (Read-Host -AsSecureString 'Contraseña del .pfx')
[Convert]::ToBase64String([IO.File]::ReadAllBytes("$env:TEMP\nala-cert.pfx")) | Set-Clipboard
Remove-Item "$env:TEMP\nala-cert.pfx"
```

**Cada versión:** sube la versión en `package.json`, `src-tauri/tauri.conf.json` y
`src-tauri/Cargo.toml` (y su línea en `src/lib/changelog.ts`), haz commit y sube la etiqueta:

```powershell
git tag v0.9.2
git push origin v0.9.2
```

En la pestaña **Actions** del repositorio ves cómo va (unos 15–20 min la primera vez). Si falla,
no se publica nada. La etiqueta debe coincidir con la versión de `package.json`.

## Conectar Groq

Pega tu clave de Groq en Ajustes → Pregúntale a Nala: Nala la comprueba, la guarda cifrada con DPAPI
y ya puedes preguntar en el chat y hablarle por voz. La clave nunca sale de la parte nativa de Nala
ni se escribe en ningún registro.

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
`data\rates.json`) y para Groq (chat y transcripción de voz), solo cuando guardes tu clave (cifrada
en `groq.key`), y para el clima en [Open-Meteo](https://open-meteo.com) (la ubicación se envía
redondeada a ~1 km, cada 30 min; solo se guarda el último pronóstico en `data\weather.json`). Las
horas de oración se calculan sin conexión.

## Limitaciones conocidas

- **Vidrio:** la píldora se dibuja translúcida (si Windows tiene la transparencia activada y no hay
  ahorro de batería) u opaca, pero sin el desenfoque *acrylic* de Windows. Ese desenfoque se aplica a
  toda la zona visible de la ventana y difuminaría también el área de la mascota bajo la píldora.

# Nala — documento de diseño

Fecha: 2026-12-07 · Repo: https://github.com/elder029918-arch/nala

## 1. Qué es y por qué

Nala es una app de escritorio para Windows 10/11 que vive como un **notch** (una píldora) pegado al
borde superior de la pantalla. Se expande al pasar el ratón o al hacer clic y muestra páginas:
música con letras, Pomodoro, tareas, agua, calendario, estantería de archivos y más.

Su dueño, Elder, la quiere como **app propia (100 % suya)**. Toma como referencia de funciones a
Nusa (otra app del mismo género que analizamos sin ejecutarla), pero con **todas las funciones
incluidas, sin versión Pro**, y con una **mascota propia** que le da personalidad: una carita que se
asoma cuando él se levanta del PC y lo saluda al volver o al encender el equipo.

Se distribuye como `nala.exe` con instalador `NalaSetup.exe`.

## 2. Objetivos, no-objetivos y anti-objetivos

**Objetivos**
- Igualar todas las funciones de Nusa (lista completa en §5), incluidas las que Nusa reserva a Pro.
- La mascota de Nala, con sus reacciones (§4).
- Chat con IA usando **Groq**. Elder conecta la API él mismo; Nala deja el espacio listo (§5.9).
- Ligera: vive todo el día encendida. Objetivo orientativo: < 80 MB de RAM y CPU ≈ 0 % en reposo.
- Arrancar con Windows de forma opcional.
- Base fácil de ampliar con funciones nuevas (páginas y widgets como módulos).

**No-objetivos (por ahora)**
- macOS/Linux.
- Publicar en Microsoft Store.
- Sistema de licencias o pagos: no existe en Nala.

**Anti-objetivos (sería un fracaso aunque funcione)**
- Copiar código, binario, imágenes, nombre, textos o mascota de Nusa. Todo se escribe y se dibuja
  desde cero; de Nusa solo se toma *qué* funciones existen.
- Que el notch moleste: tapar juegos o vídeos a pantalla completa, robar el foco o gastar batería.
- Telemetría o enviar datos de Elder a cualquier sitio que no sea el servicio que él configuró.

## 3. Enfoque técnico

### Enfoques considerados
| Enfoque | Ventajas | Coste |
|---|---|---|
| **Tauri 2 (Rust + HTML/CSS/TS)** — *elegido por Elder* | Animaciones ricas con CSS/SVG para la mascota y el vidrio; Rust accede a todas las APIs de Windows; exe ~10 MB, poca RAM | Instalar Rust + Build Tools de VS (~5 GB, una vez) |
| C# / WPF | Acceso directo a WinRT; solo requiere el SDK de .NET | Pulir animaciones y vidrio cuesta más; exe autocontenido ~70 MB |
| Electron | Ya funciona con el Node instalado | ~150 MB de RAM permanentes; la música del sistema necesita módulos nativos frágiles |

### Decisiones de Elder
- Tauri 2.
- La carita aparece tras unos **2 minutos sin teclado ni ratón**.
- Saluda al volver y **al encender el PC**.
- Opción de **arrancar con Windows**.
- Una animación al **descargarse** la batería y otra al **cargarse**.
- Chat con **Groq**; la API la implementa él.

### Decisiones mías (corregibles)
- **Frontend:** Svelte 5 + TypeScript + Vite. Es pequeño, rápido y trae buenas transiciones.
- **Backend:** Rust con el crate `windows` para las APIs nativas y los plugins oficiales de Tauri
  (autostart, global-shortcut, single-instance, notification, updater, fs, store).
- **Idioma:** español por defecto, con textos preparados para traducir (inglés como segundo idioma).
- **Datos:** JSON en `%APPDATA%\Nala\` (ajustes, tareas, agua, estantería, portapapeles). La clave
  de Groq se guarda cifrada con DPAPI de Windows. Nada sale del PC salvo las peticiones a los
  servicios de cada función.
- **Instalador:** el bundler NSIS de Tauri genera `NalaSetup.exe`. Instala por usuario, sin pedir
  administrador.
- **Clima:** Open-Meteo (gratis, sin clave) para pronóstico y búsqueda de ciudades.
- **Divisas:** Frankfurter (BCE), con open.er-api.com de respaldo. Se actualizan como mucho dos
  veces al día.
- **Letras:** LRCLIB (letras sincronizadas, gratis).
- **Horas de oración:** se calculan en el propio PC con un método elegible por país. La página
  viene **apagada** por defecto.

### Arquitectura
- **Ventana del notch:** sin bordes, transparente, siempre encima, sin icono en la barra de tareas
  y sin robar el foco. Se coloca centrada arriba en el monitor elegido.
  - En reposo, la zona transparente deja pasar los clics a lo que hay debajo; solo la píldora los
    recibe.
  - Se oculta si una app ocupa la pantalla completa.
- **Ventana de ajustes:** una ventana normal aparte.
- **Ventana de selección para OCR:** superposición a pantalla completa, solo mientras se usa.
- **Servicios Rust en segundo plano:** cada uno emite eventos al frontend.
  - Inactividad: `GetLastInputInfo`.
  - Batería y energía: `GetSystemPowerStatus` y notificaciones de energía.
  - Medios: SMTC, `GlobalSystemMediaTransportControlsSessionManager`.
  - Volumen y brillo, Bluetooth y Wi-Fi, portapapeles, OCR (`Windows.Media.Ocr`), atajos globales.
- **Frontend:** cada página y cada widget es un módulo con un contrato común: nombre, icono,
  vista compacta, vista expandida y ajustes. Añadir una función nueva = añadir un módulo.

## 4. La mascota de Nala (la estrella)

Una carita **original**: redonda, con dos ojos grandes que parpadean y mejillas sonrosadas.
Dibujada en SVG y animada con CSS. Su diseño final es mío y se puede iterar con Elder viendo
prototipos.

| Situación | Reacción |
|---|---|
| Al encender el PC / iniciar Nala | Sale del notch, saluda con la mano y dice "¡Hola, Elder!" (el nombre se configura); luego se esconde |
| ~2 min sin teclado ni ratón (configurable 1–10 min) | Se **asoma** por debajo de la píldora y mira alrededor; si pasa mucho rato, se duerme ("zzz") |
| Vuelves (primer movimiento o tecla tras estar inactivo, o desbloqueo de sesión) | Se despierta y **saluda**: "¡Volviste!"; luego se esconde |
| Conectas el cargador | Animación de **carga**: rayo y cara contenta; mientras carga, un rayito junto a la píldora |
| Desconectas el cargador | Animación de **descarga**: un pequeño "¡uy!"; mientras va a batería, su energía baja con el porcentaje (ojos cansados por debajo del 20 %, alerta por debajo del 10 %) |
| Batería llena | Cara orgullosa y aviso "Puedes desconectar" |

Reglas:
- Nunca aparece sobre apps a pantalla completa.
- Respeta "velocidad de animación" y el modo ahorro de batería.
- Se puede apagar en Ajustes; cada reacción se activa o desactiva por separado.

## 5. Funciones (todas incluidas)

### 5.1 Notch y apariencia
- Tamaño: pequeño, mediano, grande o extra grande (100/115/130/150 %).
- Notch mínimo: una píldora más pequeña cuando no suena nada.
- Pegado al borde superior o flotando justo debajo.
- Monitor donde aparece (se elige con un clic en un esquema de pantallas).
- Estilo vidrio esmerilado (acrylic/mica) con tinte de color. Se desactiva solo si Windows tiene
  apagada la transparencia o está en ahorro de batería.
- Velocidad de animación y desenfoque de movimiento al abrir.
- Fecha y hora junto a un anillo de estado; el anillo muestra a elegir batería, agua, tareas de hoy
  o nada.
- Páginas: orden por arrastre, activar o desactivar cada una, iconos de página al pasar por los
  puntos.
- Sonidos de recordatorio (Pomodoro, tareas, agua).
- Ocultar en pantalla completa (juegos, vídeos, presentaciones).
- Abrir el notch al pasar el ratón o con clic.

### 5.2 Música y letras
- Muestra lo que suena en cualquier app compatible con los controles multimedia de Windows
  (Spotify, navegadores, etc.): carátula, título, artista, progreso y botones
  anterior/pausa/siguiente.
- Letras sincronizadas de LRCLIB, con una píldora de letra en vivo cuando el notch está cerrado.
- Ajuste "mostrar letras antes" (0 / 0,3 / 0,6 / 1 s).

### 5.3 Pomodoro
- Duraciones configurables de foco, descanso corto y descanso largo; 4 sesiones por ronda.
- Pausar y reanudar; mensajes al terminar.
- Estadística de "foco de hoy".

### 5.4 Tareas (To-do)
- Añadir, editar, completar y borrar tareas, con hora opcional.
- Recordatorio al empezar la tarea y al acabarse el tiempo (5/10/15 min antes).
- Contador de "tareas hechas hoy".
- Muestra los eventos del calendario del día.

### 5.5 Agua
- Meta diaria (1,5–3 L), tamaño de botella y horas activas.
- Recordatorios repartidos en esas horas; botones "Bebí", "Rellené" y "Posponer".
- Progreso de hoy, últimos 7 días y mejor día de la semana.

### 5.6 Calendario
- Se pega un enlace iCal secreto (de Google Calendar u otro).
- Vista de mes o semana; la semana empieza en domingo o lunes.
- Recordatorios antes de cada evento; reintento automático si falla la red.

### 5.7 Estantería (Shelf) y portapapeles
- Arrastrar archivos a la estantería; sacarlos arrastrando en cualquier momento; clic para abrir o
  copiar.
- Opción de vaciarla al iniciar.
- Historial de portapapeles de texto de hasta 50 elementos, con opción de recordarlos tras
  reiniciar (guardado solo en este PC).

### 5.8 OCR inteligente
- `Ctrl + Alt + T`: seleccionas un área de la pantalla y su texto se copia. Funciona sin conexión
  con el OCR de Windows.
- Si no hay idioma de OCR instalado, explica cómo añadirlo.
- Desde el resultado se puede "preguntar sobre este texto" al chat o traducirlo.

### 5.9 Chat "Pregúntale a Nala" (Groq)
- `Ctrl + Alt + Space` abre el chat desde cualquier sitio; la respuesta aparece en el notch frase
  a frase (streaming).
- Seguimiento con Enter, botones copiar y nuevo chat.
- **Matemática rápida sin conexión:** `12 × 7 =` responde al instante.
- **Divisas:** `100 usd a mxn =` usa la tasa del día.
- **Traducción:** Tab abre una traducción lado a lado con detección de idioma y una lista de
  idiomas.
- **Proveedor de IA como interfaz** (`AiProvider`): un módulo `groq` con la estructura lista
  (endpoint compatible con OpenAI, modelo configurable, streaming) y un `TODO` claro donde Elder
  pega su implementación o su clave.
  - Ajustes: pegar clave con validación ("Comprobando tu clave…"), elegir modelo y quitar clave.
  - Mensajes claros para sin conexión, límite alcanzado, clave inválida o red bloqueada.

### 5.10 Clima, horas de oración y widgets
- **Clima:** ubicación por Windows o por búsqueda de ciudad. Muestra estado, temperatura y
  pronóstico breve.
- **Horas de oración:** cálculo local por coordenadas y método (MWL, ISNA, Umm al-Qura, Egipto,
  Karachi, Kemenag, JAKIM, MUIS, Diyanet, UOIF, Teherán, Rusia, Golfo/Dubái).
  - Aviso a la hora o 10 min antes, con sonido.
  - Opción de pausar la música a la hora de oración.
- **Página de widgets:** dos widgets a elegir entre:
  - batería, agua de hoy, tareas de hoy, esta semana, próxima oración, foco de hoy
  - reloj mundial (dos ciudades), fase lunar, cuenta atrás (Año Nuevo, Navidad, Ramadán, Eid o
    fecha propia)
  - widget de cielo: fecha, clima y una luz suave del color del cielo según la hora

### 5.11 HUD y avisos
- Indicadores propios al cambiar volumen, brillo, Bloq Mayús o idioma del teclado.
- Avisos de batería (baja, crítica, cargador conectado o desconectado, llena), Wi-Fi
  (conectado / sin internet) y auriculares Bluetooth conectados.

### 5.12 Notificaciones
- Píldora de notificaciones más limpia: quién envió, qué dijo y clic para abrir la app; botón
  "Limpiar".
- Ajuste "mostrar vista previa del mensaje" (apagado = solo el remitente, por privacidad).
- **Página "Hoy":** notificaciones recientes y resumen de esta semana (añadida tras ver las capturas
  de Elder el 2026-12-08).
- **Riesgo técnico:** leer las notificaciones de Windows (`UserNotificationListener`) exige que la
  app tenga *identidad de paquete*.
  - Para una app instalada con NSIS eso implica registrar un paquete "sparse" firmado.
  - Va en la última fase; si no resulta viable, se documenta y la función queda fuera.

### 5.13 General
- Iniciar con Windows: una tarjeta en el notch lo pregunta la primera vez; también está en Ajustes.
- Una sola instancia.
- Comprobación de actualizaciones contra las releases del repo de GitHub, con aviso "Nala x.y
  está lista · Actualizar ahora o después".
- Pantalla "Novedades" al actualizar y "Acerca de" con créditos (LRCLIB, Open-Meteo).

## 6. Orden de construcción (fases)

Cada fase termina con un `NalaSetup.exe` instalable y probado en el PC de Elder.

1. **Base + mascota:** notch (ventana, expandir y contraer, tamaños, monitor, pantalla completa,
   vidrio), ajustes, persistencia, arranque con Windows, una instancia, instalador. Mascota
   completa (§4) con inactividad y batería.
2. **Música, letras y HUD/avisos.**
3. **Pomodoro, tareas, agua y calendario.**
4. **Estantería, portapapeles y OCR.**
5. **Chat con Groq (estructura), matemática, divisas y traducción.**
6. **Clima, horas de oración, widgets, reloj mundial, luna y cuenta atrás.**
7. **Notificaciones (si es viable), página "Hoy", actualizaciones y novedades.**

## 6b. Decisiones tras la revisión (mías salvo que se indique)

- **Solo para el PC de Elder** (él lo dijo: "es 100 % mío").
  - Basta un certificado autofirmado de confianza solo en su PC; sirve para el paquete "sparse" de
    notificaciones (§5.12) y para firmar el instalador.
  - No hay que preocuparse por SmartScreen en otros equipos.
  - El español y "¡Hola, Elder!" son lo principal; el inglés es secundario.
- **Groq:** el constructor deja hecho todo lo que rodea a la API.
  - Hecho: interfaz `AiProvider`, UI del chat con streaming, gestión de errores, ajustes de clave
    y modelo, guardado con DPAPI y un proveedor *mock* para probar el chat de punta a punta sin red.
  - Queda para Elder: el archivo `groq.rs`, con la función de petición/streaming marcada `TODO`
    y un ejemplo comentado del formato compatible con OpenAI. Ahí Elder escribe su implementación.
- **Traducción** (Tab en el chat y "traducir" desde OCR): usa el mismo `AiProvider`. Sin proveedor
  configurado, se muestra deshabilitada con un mensaje. No se añade otro servicio externo.
- **HUD de volumen y brillo:** el indicador de Nala aparece **junto** al de Windows, sin intentar
  ocultar el nativo (no hay API soportada).
- **Releases:** el repo es público (se clona sin autenticación).
  - Se compila en local y se sube la release a mano a GitHub.
  - La clave de firma del updater de Tauri se genera en el PC de Elder y no se sube al repo.
  - Más adelante se puede automatizar con GitHub Actions.
- **RAM:** una sola webview permanente para el notch. Ajustes y OCR se crean al abrirse y se
  destruyen al cerrarse. Los ~80 MB incluyen los procesos de WebView2 en reposo; es orientativo,
  no un requisito estricto.

## 7. Restricciones y entorno
- PC de Elder: Windows 11, portátil ASUS con batería, Node 26 y WebView2 instalados.
- Hay que instalar Rust (rustup) y las Build Tools de Visual Studio con el componente C++ antes de
  la fase 1.
- No hay `gh` CLI; git sí, con identidad configurada.

## 8. Lo que queda a criterio del constructor
- Estructura interna de carpetas y nombres de módulos.
- Diseño visual exacto de la mascota y del vidrio, iterado con prototipos.
- Elección de crates concretos para el cálculo de horas de oración, parseo de iCal y DPAPI.
- Estrategia de pruebas: lógica pura (matemática, divisas, recordatorios de agua, horas de
  oración, parseo de iCal y LRC) con tests unitarios; las APIs de Windows se verifican a mano en
  el PC.

# Nala — Fase 9: soltar archivos, notch más rápido y bonito, voz, IA y control desde el móvil

Amplía `2026-12-07-nala-design.md` y `2026-12-08-nala-fase8-design.md`. Elder pidió "todo
entregado" y aprobó seguir sin más preguntas; lo marcado **(mi decisión)** es criterio mío.

## Intención

Que Nala haga lo que Elder espera de ella a diario: soltar archivos en el notch como en Nusa, que
reaccione al ratón al instante con animaciones cuidadas, y que pueda hablarle ("oye Nala, abre
Spotify", "pon música de Bad Bunny", "¿qué tiempo hace en Madrid?") desde el PC o desde el móvil.

**Anti-objetivos:** que el micrófono envíe audio fuera sin que Elder lo pida (la escucha de "oye
Nala" es siempre local); que el móvil o cualquiera en la red pueda ejecutar comandos arbitrarios en
el PC; romper el autocompletado de editores más de lo necesario.

## 1. Soltar archivos (bug de la fase 8, diagnosticado)

Diagnóstico con las propiedades OLE de las ventanas de Nala: en el notch, las ventanas internas de
WebView2 donde cae el cursor (`Chrome_WidgetWin_1`, `Chrome_RenderWidgetHostHWND`) **no tienen
destino de arrastre registrado**, mientras que en Ajustes sí. Windows pide el destino a una ventana
que no lo acepta → cursor de prohibido.

Arreglo: Nala registra su propio destino OLE nativo (IDropTarget) en la ventana del notch y en todas
sus ventanas hijas (revocando lo que hubiera), y lo vuelve a aplicar cuando aparecen hijas nuevas.
El de Tauri se desactiva (`dragDropEnabled: false`) en el notch. Entrar con archivos → evento
`nala://drop-enter` (el notch se abre en la Estantería); soltar → `nala://drop` con las rutas.
Se mantiene lo de la fase 8 (aceptar el ratón cerca durante un arrastre).

## 2. Respuesta al ratón y transiciones

- El hilo de cursor sondea cada 30 ms cerca del notch y cada 80 ms lejos (antes 50/250).
- Retraso de apertura al pasar el ratón ≤ 80 ms (mi decisión).
- La píldora cambia de tamaño con un muelle suave (curva `linear()` con un pequeño rebote) y el
  contenido entra con fundido + ligera escala y desenfoque; al cerrar, sale más rápido de lo que
  entra. Respeta la velocidad de animación de Ajustes.

## 3. IA con Groq (antes `TODO(Elder)`)

`groq.rs` hace la petición en streaming y la validación de la clave tal como describía el
comentario (ureq, SSE, errores 401/403/429, sin conexión, TLS cortado). La URL base es
inyectable para poder probarlo contra un servidor local en los tests.

## 4. Voz

- **Atajo: Ctrl+Espacio, mantener para hablar** (elegido por Elder). Aviso: en editores como VS Code
  Ctrl+Espacio es el autocompletado; Nala lo captura en todo el sistema. Ajustes → Voz permite
  cambiarlo a **Ctrl+Mayús+Espacio** o **Ctrl+Alt+V** (mi decisión: tres opciones, Ctrl+Espacio
  por defecto; Ctrl+Alt+Espacio sigue siendo el chat).
- **"Oye Nala"** (pedido por Elder; activado por defecto): reconocimiento de Windows **local**, solo
  la frase "oye Nala". Al oírla, Nala graba lo que digas hasta 1,2 s de silencio (máx. 15 s).
- **Con internet y clave de Groq:** el audio grabado (en memoria, nunca en disco ni en logs) se
  transcribe con Groq `whisper-large-v3-turbo` en español.
- **Sin internet o sin clave:** reconocimiento de Windows sin conexión con una lista cerrada de
  órdenes (las de abajo, con los nombres de las apps del menú Inicio). Si falta el paquete de voz
  en español, Ajustes lo dice y explica cómo instalarlo.
- El notch muestra "Escuchando…" con barras de nivel, luego el texto entendido y el resultado.

## 5. Órdenes (voz, chat y móvil comparten el mismo intérprete)

Intérprete local en español (mi decisión: sin "tool calling", más rápido y predecible):

| Frase (ejemplos) | Acción |
|---|---|
| "abre / abrir / lanza Spotify" | abre la app del menú Inicio que mejor coincida |
| "pausa", "para la música", "reanuda", "play" | pausa/reanuda lo que suena |
| "siguiente", "anterior" | pista siguiente/anterior |
| "sube/baja el volumen", "volumen al 40", "silencio" | volumen del sistema |
| "pon / reproduce <algo>" | busca y reproduce: Spotify si está instalado (`spotify:search:`), si no YouTube Music en el navegador |
| cualquier otra cosa | pregunta a Groq y la respuesta sale en el chat del notch (sin conexión: "Necesito internet para eso") |

Solo se abren apps del menú Inicio (accesos directos de `ProgramData` y `AppData`); nunca rutas ni
comandos dictados.

## 6. Control desde el móvil

- Ajustes → Móvil: "Permitir el control desde el móvil" (apagado por defecto). Encendido, Nala
  sirve una página en la red local (puerto 47470) y Ajustes muestra un **código QR** con la
  dirección y un **token** secreto; botón para generar uno nuevo (invalida el anterior).
- La página (sin instalar nada): lo que suena con carátula, anterior/play-pausa/siguiente, volumen,
  botones de apps favoritas (las 8 más usadas del menú Inicio, mi decisión) y un cuadro "Dile algo a
  Nala" que usa el mismo intérprete (se puede dictar con el micrófono del teclado del móvil; el
  micrófono del navegador exige HTTPS y no está disponible en red local).
- Seguridad: cada petición necesita el token; solo se aceptan clientes de redes privadas
  (192.168/16, 10/8, 172.16/12, 127/8); límite de 20 peticiones/s; solo las órdenes del
  intérprete. Windows pedirá permiso del cortafuegos la primera vez (redes privadas).

## Restricciones

- Las del diseño general (privacidad: audio, transcripciones y textos del móvil nunca en disco ni
  logs; User-Agent genérico; la clave de Groq nunca sale de Rust).
- Lógica nueva con tests (intérprete, búsqueda de apps, WAV/remuestreo/silencio, Groq contra
  servidor local, autorización del móvil, curva de animación).
- Versión 0.9.0 con su entrada en Novedades.

## A criterio del constructor

Bibliotecas (captura de audio, servidor HTTP, QR), diseño exacto de la página del móvil, umbrales
de silencio, curvas de animación dentro de lo descrito.

# Nala — Fase 8: arrastrar al notch, navegación, ocultar y estilo nuevo

Amplía el diseño general (`2026-12-07-nala-design.md`). Lo que no se dice aquí sigue igual.

## Intención

Elder usa Nala a diario y la compara con Nusa (la app de Mac en la que se inspira). Le faltan cinco
cosas que sí espera de un notch moderno: soltar archivos en él, pasar de página con flechas o el
touchpad, poder esconderlo del todo, y un aspecto más actual tanto en el notch como en Ajustes.
Éxito = Elder lo usa sin echar en falta nada de eso y le parece "moderno, con estilo".

**No-objetivos:** voz, abrir programas, control desde el móvil (fase 9). Funciones nuevas en las
páginas: esta fase cambia cómo se ven y cómo se navega, no lo que hacen.

**Anti-objetivos:** copiar la marca o los textos de Nusa (nada de "Pro", nombres ni iconos suyos);
que el notch oculto se coma clics en la parte de arriba de la pantalla; perder avisos por tenerlo
oculto.

## 1. Soltar archivos en el notch (bug)

Hoy, al arrastrar un archivo desde el Explorador sobre el notch sale el cursor de prohibido.

- Hipótesis (por confirmar con systematic-debugging antes de tocar nada): la ventana tiene
  `set_ignore_cursor_events(true)` salvo cuando el cursor está dentro del rect clicable, y durante
  un arrastre OLE Windows decide el destino antes de que el hilo de cursor (50–250 ms) lo
  cambie, o el rect cerrado es demasiado pequeño para acertar.
- Comportamiento esperado: arrastrar un archivo o carpeta cerca del notch (cerrado o abierto) lo
  abre en la Estantería; soltarlo lo guarda (lo que ya hace `dropPaths`). Al terminar el arrastre
  el notch vuelve a dejar pasar los clics fuera de la píldora.
- Debe funcionar con el notch pegado o flotante, a cualquier tamaño y en cualquier monitor.

## 2. Flechas y gesto del touchpad

- Solo flechas en pantalla; las teclas de flecha del teclado no (mi propuesta: el notch no toma el
  foco y no se quiere robar foco).
- Flechas ‹ › a izquierda y derecha del notch abierto (círculos oscuros como en el boceto B).
  Solo cuando hay más de una página. En la primera/última página la flecha de ese lado se atenúa
  (no da la vuelta).
- Deslizar con dos dedos en horizontal en el touchpad cambia de página: un gesto = una página,
  aunque el gesto genere muchos eventos de rueda. El desplazamiento vertical no cambia de página
  (las listas siguen desplazándose).
- Los puntos de abajo se quedan; el activo es una barrita más larga.
- No cambia de página mientras se escribe (chat, tareas) ni con el OCR abierto.

## 3. Ocultar el notch

- Nueva opción en Ajustes → Pantalla: **"Ocultar el notch cuando no lo uso"** (apagada por
  defecto).
- Encendida: el notch cerrado no se ve en absoluto. Una franja invisible en el borde superior, del
  ancho del notch y de pocos píxeles de alto, lo despliega al pasar el ratón (o con clic si
  "Abrir con clic" está elegido). Al salir el ratón se cierra y vuelve a ocultarse.
- La franja no debe bloquear clics fuera de su área (pestañas de navegador, barras de título).
- **Decidido por Elder:** solo se oculta cuando el notch está "vacío". Si suena música (forma de
  música, ecualizador, letra) o la mascota tiene algo que hacer o decir (asomar, saludar, "Puedes
  desconectar"), se ven como siempre y el notch vuelve a ocultarse cuando terminan. El anillo de
  estado y la fecha se ocultan con el resto.
- Los avisos siguen saliendo con el notch oculto: notificaciones, HUD de volumen/brillo,
  recordatorios, actualización. Aparecen como la píldora de siempre y se vuelven a ocultar al
  terminar.
- Arrastrar un archivo hasta el borde de arriba también lo despliega (sección 1).
- El atajo Ctrl+Alt+Espacio sigue abriéndolo.

## 4. Estilo "Negro y color" (elegido por Elder: propuesta B)

Referencia: boceto B del brainstorming (negro puro, números grandes, anillos, color por página).

- Fondo negro puro (#000) en el notch, sin tinte azulado; tarjetas internas gris muy oscuro
  (≈ #141416 / #1c1c1f); esquinas inferiores muy redondeadas; sombra suave.
- **Color por página** (mi propuesta): Tareas verde, Agua azul claro, Pomodoro rojo, Música rosa,
  Calendario rojo-naranja, Clima azul, Oración turquesa, Estantería amarillo, Widgets violeta,
  Chat naranja, Hoy índigo, Inicio blanco. El título de la página y su botón principal usan ese
  color; los anillos de progreso también.
- Números grandes y en negrita para el dato principal de cada página; botones en píldora; textos
  secundarios con opacidad, no en gris azulado.
- Las píldoras de aviso (toasts, HUD) usan el mismo negro y el color de su tipo.
- El vidrio esmerilado actual (acrylic) deja de ser el aspecto por defecto (mi propuesta): queda
  como opción "Fondo de vidrio" en Ajustes → Pantalla, apagada por defecto. Al actualizar a 0.8.0
  se apaga una sola vez (migración de ajustes), porque Elder eligió el negro; si luego la enciende,
  se respeta. El selector de tinte solo se muestra con el vidrio encendido y solo tiñe el vidrio.
- Todo con la fuente del sistema (Segoe UI Variable).

## 5. Ajustes con barra lateral (elegido por Elder: propuesta 1)

- La sección "Notch" actual pasa a llamarse **Pantalla** (mi propuesta) y recibe las opciones de
  ocultar y de vidrio.
- Ventana oscura (#0b0b0d) con barra lateral negra a la izquierda.
- Cada sección con un icono en un cuadrado redondeado de su color (el mismo de su página cuando
  existe).
- Buscador arriba de la barra: filtra las secciones cuyo nombre o alguno de sus ajustes coincide
  con el texto (sin distinguir mayúsculas ni tildes).
- A la derecha: título grande de la sección y los ajustes en tarjetas agrupadas con subtítulos
  pequeños en mayúsculas; filas separadas por una línea fina.
- Interruptores tipo píldora (verde encendido) en lugar de casillas; los desplegables y campos con
  el mismo estilo oscuro.
- Orden (mi propuesta): General, Pantalla, Páginas, y después una sección por función como hoy,
  con Acerca de al final separado.

## Enfoques considerados

- **Navegación por touchpad:** (a) eventos `wheel` con `deltaX` en el webview, agrupados por
  gesto; (b) API de gestos de Windows (Precision Touchpad) desde Rust. Elegido (a): funciona en
  el webview sin código nativo y basta para "una página por gesto".
- **Ocultar:** (a) ventana a opacidad 0 con zona sensible en la franja; (b) mover la ventana fuera
  de pantalla; (c) ventana aparte solo para la franja. Queda a criterio del constructor; el
  resultado exigido está en la sección 3.
- **Estilo:** tres propuestas (Cristal, Negro y color, Aurora). Elder eligió Negro y color.
- **Ajustes:** barra lateral o pestañas arriba. Elder eligió barra lateral (con 16 secciones las
  pestañas obligan a desplazar).

## Restricciones

- Las mismas del diseño general: Windows 10/11, Tauri 2 + Svelte 5, sin datos personales en
  peticiones, ajustes nuevos con valor por defecto y migración (ajustes antiguos siguen cargando).
- Tests: cada lógica nueva con test (agrupado de gestos, filtro del buscador, estados del
  ocultar). El bug de arrastre necesita un test que falle antes del arreglo en la parte que sea
  lógica pura.
- Versión 0.8.0 al terminar, con su entrada en Novedades.

## A criterio del constructor

- Medidas exactas (alto de la franja, tamaño de flechas, umbrales del gesto), animaciones y
  colores exactos dentro de la paleta descrita.
- Cómo se implementa el ocultar y la detección del arrastre, siempre que se cumpla lo exigido.
- Iconos de las secciones de Ajustes (emoji o SVG propios, nunca los de Nusa).

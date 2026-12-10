// Novedades de cada versión (se muestran una vez tras actualizar).
export const CHANGELOG: Record<string, string[]> = {
  '0.1.0': ['El notch de Nala arriba de la pantalla', 'La mascota se asoma, se duerme y te saluda', 'Ajustes, arranque con Windows e instalador'],
  '0.2.0': ['Música con carátula y controles', 'Letras sincronizadas y píldora de letra en vivo', 'Indicadores de volumen, brillo y avisos de batería'],
  '0.3.0': ['Pomodoro con foco de hoy', 'Tareas con recordatorios', 'Agua con metas y avisos', 'Calendario con tu enlace iCal'],
  '0.4.0': ['Estantería: arrastra archivos al notch', 'Historial del portapapeles', 'OCR con Ctrl + Alt + T'],
  '0.5.0': ['Pregúntale a Nala con Ctrl + Alt + Space', 'Matemática y divisas en el chat', 'Traducción con Tab'],
  '0.6.0': ['Clima de tu ciudad', 'Horas de oración calculadas en tu PC', 'Página de widgets: reloj mundial, luna, cuenta atrás y más'],
  '0.9.10': ['Elige tu mascota en Ajustes → Mascota: perrita, gato, lorito o perrito robot', 'La mascota vive solo dentro del notch: habla contigo, baila con la música, se alegra y se enoja', 'Botón «Desvincular este móvil» en la app de Android'],
  '0.9.9': ['Usa la app de Android fuera de casa con Tailscale (Ajustes → Móvil te dice cómo)'],
  '0.9.8': ['«Oye Nala» vuelve a escuchar enseguida si el micrófono falla un momento', 'Nala tiene permiso de micrófono propio en Windows', 'Ya no corta las frases cuando hablas bajito'],
  '0.9.7': ['La app de Android ya abre en todos los móviles y muestra las confirmaciones'],
  '0.9.6': ['App de Nala para Android: escanea el código de Ajustes → Móvil y controla el PC'],
  '0.9.5': ['Notch abierto más pequeño y con un diseño nuevo de música', 'Barra de iconos de página con acceso a Ajustes', 'Ajustes con iconos nuevos'],
  '0.9.4': ['Tamaño «Auto» del notch, según tu pantalla', 'El notch mínimo se esconde y aparece con avisos, la batería o la música', 'La ventana de Ajustes lleva el icono de la cachorrita'],
  '0.9.3': ['Nala tiene icono: una cachorrita golden', 'La perrita se acuesta en el notch y se duerme cuando no usas el PC', 'Ajustes con un estilo nuevo, tipo Mac', 'Con el notch oculto, la perrita se asoma de vez en cuando'],
  '0.9.2': ['Mira la pantalla del PC en el móvil y mueve el mouse en la misma pestaña', 'La música va a YouTube Music (tu app de Brave)', 'Página del móvil renovada, con la canción, el volumen y la batería del PC', 'Nala te avisa en el PC cuando el móvil está viendo la pantalla'],
  '0.9.1': ['Nala te contesta en voz alta y cierra apps', 'Entiende el acento costeño y se entrena con tu voz', 'Tus ajustes ya no se pierden al actualizar', 'La mascota es un perrito golden'],
  '0.9.0': ['Suelta archivos y carpetas en el notch', 'Habla con Nala: Ctrl+Espacio o "oye Nala"', 'Controla Nala desde el móvil', 'Notch más rápido y con animaciones nuevas'],
  '0.8.0': ['Suelta archivos directamente en el notch', 'Flechas y gesto del touchpad para cambiar de página', 'Opción para ocultar el notch cuando no lo usas', 'Nuevo estilo negro y color, y Ajustes renovados'],
  '0.7.0': ['Notificaciones de Windows en el notch', 'Página "Hoy" con el resumen de tu semana', 'Nala se actualiza sola desde GitHub', 'Novedades y "Acerca de" en Ajustes'],
};

export function newsFor(version: string): string[] {
  return CHANGELOG[version] ?? [];
}

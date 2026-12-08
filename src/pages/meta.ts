// Nombre e icono de cada página (lo usan el notch y la ventana de ajustes sin cargar los componentes).
export const PAGE_META: Record<string, { title: string; icon: string }> = {
  chat: { title: 'Pregúntale a Nala', icon: '💬' },
  music: { title: 'Música', icon: '🎵' },
  pomodoro: { title: 'Pomodoro', icon: '⏱️' },
  todo: { title: 'Tareas', icon: '✅' },
  water: { title: 'Agua', icon: '💧' },
  calendar: { title: 'Calendario', icon: '📅' },
  weather: { title: 'Clima', icon: '🌤️' },
  widgets: { title: 'Widgets', icon: '🧩' },
  prayer: { title: 'Oración', icon: '🕌' },
  shelf: { title: 'Estantería', icon: '🗂️' },
  home: { title: 'Inicio', icon: '🏠' },
  today: { title: 'Hoy', icon: '📰' },
};

/** Color de cada página (estilo "Negro y color"): título, botón principal y anillos. */
export const PAGE_ACCENT: Record<string, string> = {
  home: '#ffffff',
  todo: '#30d158',
  water: '#64d2ff',
  pomodoro: '#ff453a',
  music: '#ff375f',
  calendar: '#ff6b3d',
  weather: '#0a84ff',
  prayer: '#40c8c0',
  shelf: '#ffd60a',
  widgets: '#bf5af2',
  chat: '#ff9f0a',
  today: '#5e5ce6',
};

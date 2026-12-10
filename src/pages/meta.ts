// Nombre e icono de cada página (lo usan el notch y la ventana de ajustes sin cargar los componentes).
export const PAGE_META: Record<string, { title: string; icon: string; glyph: string }> = {
  chat: { title: 'Pregúntale a Nala', icon: '💬', glyph: 'chat' },
  music: { title: 'Música', icon: '🎵', glyph: 'note' },
  pomodoro: { title: 'Pomodoro', icon: '⏱️', glyph: 'timer' },
  todo: { title: 'Tareas', icon: '✅', glyph: 'list' },
  water: { title: 'Agua', icon: '💧', glyph: 'drop' },
  calendar: { title: 'Calendario', icon: '📅', glyph: 'calendar' },
  weather: { title: 'Clima', icon: '🌤️', glyph: 'cloud' },
  widgets: { title: 'Widgets', icon: '🧩', glyph: 'grid' },
  prayer: { title: 'Oración', icon: '🕌', glyph: 'moon' },
  shelf: { title: 'Estantería', icon: '🗂️', glyph: 'tray' },
  home: { title: 'Inicio', icon: '🏠', glyph: 'home' },
  today: { title: 'Hoy', icon: '📰', glyph: 'news' },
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

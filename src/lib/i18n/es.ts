// Textos de la interfaz en español. Centralizados para poder traducir después.
export const es = {
  appName: 'Nala',
  settingsTitle: 'Nala · Ajustes',
  pageHome: 'Inicio',
  batteryCharging: 'Cargando',
  startupQuestion: '¿Iniciar con Windows?',
  startupHint: 'Listo cada vez que entras',
  startupLater: 'Ahora no',
  startupEnable: 'Activar',
  mascotGreet: '¡Hola, {name}!',
  mascotWave: '¡Volviste!',
  mascotCharge: '¡Energía!',
  mascotDischarge: '¡Uy, a batería!',
  mascotFull: 'Puedes desconectar',
  musicNothing: 'No suena nada',
  musicNoLyrics: 'Sin letra',
  musicPrevious: 'Anterior',
  musicPlayPause: 'Reproducir o pausar',
  musicNext: 'Siguiente',
} as const;

export type TextKey = keyof typeof es;

/** Devuelve el texto y sustituye `{nombre}` por los valores dados. */
export function t(key: TextKey, vars: Record<string, string> = {}): string {
  return es[key].replace(/\{(\w+)\}/g, (_, k: string) => vars[k] ?? `{${k}}`);
}

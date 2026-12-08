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
  hudVolume: 'Volumen {value} %',
  hudMuted: 'Silencio',
  hudBrightness: 'Brillo {value} %',
  hudCapsOn: 'Bloq Mayús activado',
  hudCapsOff: 'Bloq Mayús desactivado',
  hudLayout: 'Teclado: {label}',
  alertWifi: 'Conectado a {name}',
  alertNoInternet: 'Sin internet',
  alertInternetBack: 'Internet de vuelta',
  alertBluetooth: '{name} conectado',
  alertBatteryLow: 'Batería baja',
  alertBatteryCritical: 'Batería crítica',
  alertPlugged: 'Cargador conectado',
  alertUnplugged: 'Cargador desconectado',
  alertFull: 'Batería llena',
  pomoReady: 'Listo para enfocarte',
  pomoFocus: 'Foco',
  pomoShort: 'Descanso corto',
  pomoLong: 'Descanso largo',
  pomoStart: 'Empezar',
  pomoPause: 'Pausar',
  pomoResume: 'Reanudar',
  pomoStop: 'Parar',
  pomoToday: 'Foco de hoy: {time}',
} as const;

export type TextKey = keyof typeof es;

/** Devuelve el texto y sustituye `{nombre}` por los valores dados. */
export function t(key: TextKey, vars: Record<string, string> = {}): string {
  return es[key].replace(/\{(\w+)\}/g, (_, k: string) => vars[k] ?? `{${k}}`);
}

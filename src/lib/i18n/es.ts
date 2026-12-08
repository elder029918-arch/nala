// Textos de la interfaz en español. Centralizados para poder traducir después.
export const es = {
  appName: 'Nala',
  settingsTitle: 'Nala · Ajustes',
  pageHome: 'Inicio',
  batteryCharging: 'Cargando',
  mascotGreet: '¡Hola, {name}!',
  mascotWave: '¡Volviste!',
  mascotCharge: '¡Energía!',
  mascotDischarge: '¡Uy, a batería!',
  mascotFull: 'Puedes desconectar',
} as const;

export type TextKey = keyof typeof es;

/** Devuelve el texto y sustituye `{nombre}` por los valores dados. */
export function t(key: TextKey, vars: Record<string, string> = {}): string {
  return es[key].replace(/\{(\w+)\}/g, (_, k: string) => vars[k] ?? `{${k}}`);
}

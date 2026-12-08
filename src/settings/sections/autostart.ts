import type { Settings } from '../../lib/settings';

/** La tarjeta "¿Iniciar con Windows?" aparece una sola vez, y solo si no está activado. */
export function shouldShowStartupCard(s: Settings): boolean {
  return !s.autostartPrompted && !s.startWithWindows;
}

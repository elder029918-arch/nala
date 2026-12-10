// Cuándo se ve la mascota. Con el notch oculto solo aparece para reaccionar (saludo, cargador…).
import { writable } from 'svelte/store';
import type { MascotState } from './machine';

/** La escribe Mascot.svelte; el notch la usa para no ocultarse mientras la mascota reacciona. */
export const mascotReacting = writable(false);

export function mascotVisible(s: MascotState, hideWhenIdle: boolean): boolean {
  if (s.reaction !== null || s.activity !== null) return true;
  return !hideWhenIdle && s.background !== 'hidden';
}

/**
 * Gestos de relleno (bostezar, rascarse, olfatear). Con el notch oculto también pasan, pero
 * menos a menudo: así la perrita se asoma de vez en cuando aunque no haya nada que enseñar.
 */
export function idleGesture(o: {
  enabled: boolean; fullscreen: boolean; pose: string; visible: boolean; hideWhenIdle: boolean;
}): { allowed: boolean; minMs: number; spreadMs: number } {
  const peeking = o.hideWhenIdle && !o.visible;
  const allowed = o.enabled && !o.fullscreen && o.pose !== 'sleep' && (o.visible || peeking);
  return peeking ? { allowed, minMs: 60_000, spreadMs: 90_000 } : { allowed, minMs: 20_000, spreadMs: 25_000 };
}

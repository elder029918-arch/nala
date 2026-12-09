// Cuándo se ve la mascota. Con el notch oculto solo aparece para reaccionar (saludo, cargador…).
import { writable } from 'svelte/store';
import type { MascotState } from './machine';

/** La escribe Mascot.svelte; el notch la usa para no ocultarse mientras la mascota reacciona. */
export const mascotReacting = writable(false);

export function mascotVisible(s: MascotState, hideWhenIdle: boolean): boolean {
  if (s.reaction !== null || s.activity !== null) return true;
  return !hideWhenIdle && s.background !== 'hidden';
}

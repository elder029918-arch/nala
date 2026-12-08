// Estado del Pomodoro compartido entre la página y el reloj de recordatorios.
import { get } from 'svelte/store';
import { persisted } from '../../lib/persisted';
import { settings } from '../../lib/settings';
import { initialPomo, migratePomo, tick, type Phase } from './model';

export const pomo = persisted('pomodoro', initialPomo(), migratePomo);

/** Avanza el Pomodoro si terminó la fase; devuelve la fase terminada (una sola vez). */
export function advancePomo(now: number): Phase | null {
  const r = tick(get(pomo), get(settings).pomodoro, now);
  if (r.finished) pomo.set(r.state);
  return r.finished;
}

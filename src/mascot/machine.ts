// Máquina de estados de la mascota. Pura: el tiempo entra como parámetro.
import type { MascotSettings } from '../lib/settings';

export type Background = 'hidden' | 'peek' | 'sleep';
export type Reaction = 'greet' | 'wave' | 'charge' | 'discharge' | 'full';
export type Mood = 'ok' | 'tired' | 'alert';
export type BatteryEventName = 'Plugged' | 'Unplugged' | 'Full' | 'Low' | 'Critical';

export interface MascotState {
  background: Background;
  reaction: Reaction | null;
  reactionUntil: number;
  queue: Reaction[];
  mood: Mood;
  awaySince: number | null;
}

export type MascotEvent =
  | { kind: 'start' }
  | { kind: 'away' }
  | { kind: 'returned' }
  | { kind: 'battery'; events: BatteryEventName[]; percent: number | null; ac: boolean | null }
  | { kind: 'tick' };

export const DURATION: Record<Reaction, number> = { greet: 4000, wave: 3000, charge: 3500, discharge: 3000, full: 3000 };
export const PRIORITY: Record<Reaction, number> = { greet: 5, wave: 4, charge: 3, discharge: 3, full: 2 };
export const SLEEP_AFTER_MS = 10 * 60_000;

export function initial(): MascotState {
  return { background: 'hidden', reaction: null, reactionUntil: 0, queue: [], mood: 'ok', awaySince: null };
}

/** Muestra una reacción: reemplaza a la actual si tiene más prioridad; si no, la encola sin duplicar. */
function react(s: MascotState, r: Reaction, now: number): MascotState {
  if (s.reaction === null) return { ...s, reaction: r, reactionUntil: now + DURATION[r] };
  if (PRIORITY[r] > PRIORITY[s.reaction]) return { ...s, reaction: r, reactionUntil: now + DURATION[r] };
  if (r === s.reaction || s.queue.includes(r)) return s;
  return { ...s, queue: [...s.queue, r] };
}

function moodFor(percent: number | null, ac: boolean | null): Mood {
  if (percent === null || ac === true) return 'ok';
  if (percent < 10) return 'alert';
  if (percent < 20) return 'tired';
  return 'ok';
}

export function step(s: MascotState, ev: MascotEvent, now: number, cfg: MascotSettings): MascotState {
  if (!cfg.enabled) return initial();

  switch (ev.kind) {
    case 'start':
      return cfg.greetOnStart ? react(s, 'greet', now) : s;

    case 'away':
      return { ...s, awaySince: now, background: cfg.peekWhenAway ? 'peek' : 'hidden' };

    case 'returned': {
      const back: MascotState = { ...s, awaySince: null, background: 'hidden' };
      return cfg.waveOnReturn ? react(back, 'wave', now) : back;
    }

    case 'battery': {
      let next: MascotState = { ...s, mood: moodFor(ev.percent, ev.ac) };
      if (!cfg.batteryReactions) return next;
      for (const e of ev.events) {
        if (e === 'Plugged') next = react(next, 'charge', now);
        else if (e === 'Unplugged') next = react(next, 'discharge', now);
        else if (e === 'Full') next = react(next, 'full', now);
      }
      return next;
    }

    case 'tick': {
      let next = s;
      if (next.reaction !== null && now >= next.reactionUntil) {
        const [head, ...rest] = next.queue;
        next = head
          ? { ...next, reaction: head, reactionUntil: now + DURATION[head], queue: rest }
          : { ...next, reaction: null, reactionUntil: 0 };
      }
      if (
        cfg.sleepWhenLongAway &&
        next.background === 'peek' &&
        next.awaySince !== null &&
        now - next.awaySince >= SLEEP_AFTER_MS
      ) {
        next = { ...next, background: 'sleep' };
      }
      return next;
    }
  }
}

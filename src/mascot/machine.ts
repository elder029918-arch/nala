// Máquina de estados de la mascota. Pura: el tiempo entra como parámetro.
import type { MascotSettings } from '../lib/settings';

export type Background = 'hidden' | 'peek' | 'sleep';
export type IdleAnim = 'yawn' | 'scratch' | 'sniff';
export type Reaction =
  | 'greet' | 'wave' | 'charge' | 'discharge' | 'full'
  | 'success' | 'fail' | 'catch' | 'chat' | 'pet' | 'dance' | IdleAnim;
/** Algo que dura mientras Nala lo hace (sin tiempo propio). */
export type Activity = 'listening' | 'thinking';
export type VoiceStateName = 'idle' | 'listening' | 'thinking' | 'done' | 'error';
export type Mood = 'ok' | 'tired' | 'alert';
export type BatteryEventName = 'Plugged' | 'Unplugged' | 'Full' | 'Low' | 'Critical';

export interface MascotState {
  background: Background;
  reaction: Reaction | null;
  reactionUntil: number;
  queue: Reaction[];
  mood: Mood;
  awaySince: number | null;
  activity: Activity | null;
}

export type MascotEvent =
  | { kind: 'start' }
  | { kind: 'away' }
  | { kind: 'returned' }
  | { kind: 'battery'; events: BatteryEventName[]; percent: number | null; ac: boolean | null }
  | { kind: 'voice'; state: VoiceStateName }
  | { kind: 'drop' }
  | { kind: 'chat' }
  | { kind: 'pet' }
  | { kind: 'music'; playing: boolean }
  | { kind: 'idle'; which: IdleAnim }
  | { kind: 'tick' };

export const DURATION: Record<Reaction, number> = {
  greet: 4000, wave: 3000, charge: 3500, discharge: 3000, full: 3000,
  success: 2600, fail: 2600, catch: 2600, chat: 2400, pet: 2200, dance: 4000,
  yawn: 2400, scratch: 2600, sniff: 2600,
};
export const PRIORITY: Record<Reaction, number> = {
  greet: 5, wave: 4, charge: 3, discharge: 3, full: 2,
  success: 4, fail: 4, catch: 3, chat: 2, pet: 3, dance: 1,
  yawn: 0, scratch: 0, sniff: 0,
};
export const SLEEP_AFTER_MS = 10 * 60_000;

export function initial(): MascotState {
  return { background: 'hidden', reaction: null, reactionUntil: 0, queue: [], mood: 'ok', awaySince: null, activity: null };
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

    case 'voice': {
      if (!cfg.nalaReactions) return s;
      if (ev.state === 'listening' || ev.state === 'thinking') return { ...s, activity: ev.state };
      const calm: MascotState = { ...s, activity: null };
      if (ev.state === 'done') return react(calm, 'success', now);
      if (ev.state === 'error') return react(calm, 'fail', now);
      return calm;
    }

    case 'drop':
      return cfg.nalaReactions ? react(s, 'catch', now) : s;

    case 'chat':
      return cfg.nalaReactions ? react(s, 'chat', now) : s;

    case 'pet':
      return react(s, 'pet', now);

    case 'music':
      return cfg.nalaReactions && ev.playing ? react(s, 'dance', now) : s;

    case 'idle':
      // Solo para rellenar: nunca interrumpe ni se encola.
      return s.reaction === null && s.activity === null ? react(s, ev.which, now) : s;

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

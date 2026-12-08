// Pomodoro como funciones puras basadas en marcas de tiempo (sobrevive a suspensiones).
import { dayKey } from '../../lib/day';
import type { PomodoroSettings } from '../../lib/settings';

export type Phase = 'idle' | 'focus' | 'short' | 'long';

export interface PomoState {
  phase: Phase;
  endsAt: number | null;
  pausedLeftMs: number | null;
  /** Sesión de foco actual dentro de la ronda (1..sessionsPerRound). */
  session: number;
  /** Día local → ms de foco completado. */
  focusLog: Record<string, number>;
}

const MIN = 60_000;

export function initialPomo(): PomoState {
  return { phase: 'idle', endsAt: null, pausedLeftMs: null, session: 1, focusLog: {} };
}

export function start(s: PomoState, cfg: PomodoroSettings, now: number): PomoState {
  return { ...s, phase: 'focus', endsAt: now + cfg.focusMin * MIN, pausedLeftMs: null };
}

export function pause(s: PomoState, now: number): PomoState {
  if (s.endsAt === null) return s;
  return { ...s, endsAt: null, pausedLeftMs: Math.max(0, s.endsAt - now) };
}

export function resume(s: PomoState, now: number): PomoState {
  if (s.pausedLeftMs === null) return s;
  return { ...s, endsAt: now + s.pausedLeftMs, pausedLeftMs: null };
}

export function stop(s: PomoState): PomoState {
  return { ...s, phase: 'idle', endsAt: null, pausedLeftMs: null, session: 1 };
}

/** Avanza si la fase actual terminó. El descanso empieza "ahora" (también tras una suspensión). */
export function tick(s: PomoState, cfg: PomodoroSettings, now: number): { state: PomoState; finished: Phase | null } {
  if (s.endsAt === null || now < s.endsAt || s.phase === 'idle') return { state: s, finished: null };
  if (s.phase === 'focus') {
    const day = dayKey(s.endsAt);
    const focusLog = { ...s.focusLog, [day]: (s.focusLog[day] ?? 0) + cfg.focusMin * MIN };
    const long = s.session >= cfg.sessionsPerRound;
    const phase: Phase = long ? 'long' : 'short';
    const endsAt = now + (long ? cfg.longMin : cfg.shortMin) * MIN;
    return { state: { ...s, phase, endsAt, focusLog }, finished: 'focus' };
  }
  const session = s.phase === 'long' ? 1 : s.session + 1;
  return { state: { ...s, phase: 'idle', endsAt: null, pausedLeftMs: null, session }, finished: s.phase };
}

export function leftMs(s: PomoState, now: number): number {
  if (s.pausedLeftMs !== null) return s.pausedLeftMs;
  if (s.endsAt !== null) return Math.max(0, s.endsAt - now);
  return 0;
}

export function focusToday(s: PomoState, now: number): number {
  return s.focusLog[dayKey(now)] ?? 0;
}

/** Valida datos guardados. */
export function migratePomo(raw: unknown): PomoState {
  const r = raw as Partial<PomoState> | null;
  const phases: Phase[] = ['idle', 'focus', 'short', 'long'];
  const numOrNull = (v: unknown) => v === null || v === undefined || typeof v === 'number';
  if (!r || typeof r !== 'object' || !phases.includes(r.phase as Phase) || !numOrNull(r.endsAt) || !numOrNull(r.pausedLeftMs)) {
    return initialPomo();
  }
  const log = r.focusLog && typeof r.focusLog === 'object' ? r.focusLog : {};
  return {
    ...initialPomo(),
    ...r,
    session: typeof r.session === 'number' && r.session >= 1 ? r.session : 1,
    focusLog: Object.fromEntries(Object.entries(log).filter(([, v]) => typeof v === 'number')),
  };
}

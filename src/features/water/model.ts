// Agua como funciones puras.
import { dayKey, addDays, startOfDay } from '../../lib/day';
import type { WaterSettings } from '../../lib/settings';

export interface WaterState {
  /** Día local → ml bebidos. */
  log: Record<string, number>;
  snoozedUntil: number | null;
}

const SNOOZE_MS = 30 * 60_000;
const HOUR = 3_600_000;

export function initialWater(): WaterState {
  return { log: {}, snoozedUntil: null };
}

export function drink(s: WaterState, ml: number, now: number): WaterState {
  const day = dayKey(now);
  return { ...s, log: { ...s.log, [day]: (s.log[day] ?? 0) + Math.max(0, Math.round(ml)) }, snoozedUntil: null };
}

/** "Rellené": se bebió la botella entera. */
export function refill(s: WaterState, bottleMl: number, now: number): WaterState {
  return drink(s, bottleMl, now);
}

export function snooze(s: WaterState, now: number): WaterState {
  return { ...s, snoozedUntil: now + SNOOZE_MS };
}

export function today(s: WaterState, now: number): number {
  return s.log[dayKey(now)] ?? 0;
}

/** Últimos 7 días (el último es hoy). */
export function last7(s: WaterState, now: number): { day: string; ml: number }[] {
  return Array.from({ length: 7 }, (_, i) => {
    const day = dayKey(addDays(now, i - 6));
    return { day, ml: s.log[day] ?? 0 };
  });
}

export function bestDay(s: WaterState, now: number): { day: string; ml: number } | null {
  const best = last7(s, now).reduce((a, b) => (b.ml > a.ml ? b : a));
  return best.ml > 0 ? best : null;
}

/** Horas de aviso de hoy: repartidas en las horas activas según las botellas que pide la meta. */
function slots(cfg: WaterSettings, now: number): number[] {
  const bottles = Math.max(1, Math.ceil(cfg.goalMl / cfg.bottleMl));
  const span = (cfg.endHour - cfg.startHour) * HOUR;
  const first = startOfDay(now) + cfg.startHour * HOUR;
  return Array.from({ length: bottles }, (_, k) => first + Math.round((k * span) / bottles));
}

function active(s: WaterState, cfg: WaterSettings, now: number): boolean {
  const h = new Date(now).getHours();
  return cfg.enabled && h >= cfg.startHour && h < cfg.endHour && today(s, now) < cfg.goalMl;
}

/** Aviso que toca ahora (su hora, para no repetirlo), o null. */
export function dueSlot(s: WaterState, cfg: WaterSettings, now: number): number | null {
  if (!active(s, cfg, now)) return null;
  const snoozed = s.snoozedUntil;
  if (snoozed !== null && now < snoozed) return null;
  const candidates = slots(cfg, now).filter((t) => t <= now && (snoozed === null || t > snoozed));
  if (snoozed !== null && dayKey(snoozed) === dayKey(now)) candidates.push(snoozed);
  return candidates.length ? Math.max(...candidates) : null;
}

/** Próxima hora de aviso de hoy, o null. */
export function nextReminder(s: WaterState, cfg: WaterSettings, now: number): number | null {
  if (!cfg.enabled || today(s, now) >= cfg.goalMl) return null;
  return slots(cfg, now).find((t) => t > now) ?? null;
}

export function migrateWater(raw: unknown): WaterState {
  const r = raw as Partial<WaterState> | null;
  if (!r || typeof r !== 'object' || !r.log || typeof r.log !== 'object') return initialWater();
  const log = Object.fromEntries(Object.entries(r.log).filter(([, v]) => typeof v === 'number' && Number.isFinite(v)));
  return { log, snoozedUntil: typeof r.snoozedUntil === 'number' ? r.snoozedUntil : null };
}

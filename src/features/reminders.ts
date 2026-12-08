// Qué recordatorios tocan ahora. Cada uno tiene un id único y se avisa una sola vez.
import { t } from '../lib/i18n/es';
import type { Settings } from '../lib/settings';
import type { Todo } from './todo/model';
import type { CalEvent } from './calendar/model';
import { dueSlot, type WaterState } from './water/model';
import type { Phase } from './pomodoro/model';
import { PRAYER_LABELS, prayerTimes, ymdInTz, type PrayerName } from './prayer/times';

export interface Reminder {
  id: string;
  icon: string;
  text: string;
  /** Instante en que tocaba (si se conoce): un aviso retenido caduca a la hora. */
  at?: number;
}

const MIN = 60_000;
/** Un recordatorio vencido hace más de esto ya no se avisa (p. ej. tras una suspensión). */
const STALE_MS = 60 * MIN;

export function dueReminders(input: {
  todos: Todo[];
  events: CalEvent[];
  water: WaterState;
  cfg: Settings;
  now: number;
  fired: Set<string>;
}): Reminder[] {
  const { now, cfg, fired } = input;
  const out: Reminder[] = [];
  const due = (at: number) => at <= now && now - at < STALE_MS;
  const push = (r: Reminder) => {
    if (!fired.has(r.id)) out.push(r);
  };

  for (const td of input.todos) {
    if (td.done) continue;
    if (td.start !== null && due(td.start) && (td.end === null || now < td.end)) {
      push({ id: `todo-start:${td.id}:${td.start}`, icon: '✅', text: t('remTodoStart', { text: td.text }) });
    }
    if (td.end !== null) {
      const lead = cfg.todo.reminderLeadMin;
      const at = td.end - lead * MIN;
      if (due(at) && now < td.end) {
        push({ id: `todo-end:${td.id}:${td.end}`, icon: '⏳', text: t('remTodoEnd', { n: String(lead), text: td.text }) });
      }
    }
  }

  const lead = cfg.calendar.reminderMin;
  for (const e of input.events) {
    if (e.allDay) continue;
    if (!due(e.start - lead * MIN) || now >= Math.max(e.end, e.start + MIN)) continue;
    const left = Math.ceil((e.start - now) / MIN);
    const text = left > 0 ? t('remEvent', { title: e.title, n: String(left) }) : t('remEventNow', { title: e.title });
    push({ id: `event:${e.uid}:${e.start}`, icon: '📅', text });
  }

  const slot = dueSlot(input.water, cfg.water, now);
  if (slot !== null && due(slot)) push({ id: `water:${slot}`, icon: '💧', text: t('remWater') });

  for (const r of prayerReminders(cfg, now)) if (due(r.at)) push(r);

  return out;
}

const PRAYERS: PrayerName[] = ['fajr', 'dhuhr', 'asr', 'maghrib', 'isha'];

/** La oración solo avisa si su página está activada (viene apagada por defecto). */
function prayerPageOn(cfg: Settings): boolean {
  return cfg.pages.some((p) => p.id === 'prayer' && p.enabled);
}

/** Id de la pausa de música que toca ahora (a la hora de la oración, 2 min de margen), o null. */
export function musicPauseDue(cfg: Settings, now: number, done: Set<string>): string | null {
  const loc = cfg.location;
  if (!loc || !cfg.prayer.pauseMusic || !prayerPageOn(cfg)) return null;
  for (const dayMs of [now - 86_400_000, now]) {
    const times = prayerTimes(new Date(dayMs), loc.lat, loc.lon, loc.timezone, cfg.prayer.method, cfg.prayer.asr);
    for (const name of PRAYERS) {
      const id = `pause:${ymdInTz(dayMs, loc.timezone)}:${name}`;
      if (now >= times[name] && now - times[name] < 2 * MIN && !done.has(id)) return id;
    }
  }
  return null;
}

/** Avisos de oración de hoy y de ayer (por si Isha cae tras medianoche), con su instante. */
export function prayerReminders(cfg: Settings, now: number): (Reminder & { at: number; atTime: boolean })[] {
  const loc = cfg.location;
  if (!loc || cfg.prayer.remind === 'off' || !prayerPageOn(cfg)) return [];
  const before = cfg.prayer.remind === 'tenBefore';
  const out: (Reminder & { at: number; atTime: boolean })[] = [];
  for (const dayMs of [now - 86_400_000, now]) {
    const times = prayerTimes(new Date(dayMs), loc.lat, loc.lon, loc.timezone, cfg.prayer.method, cfg.prayer.asr);
    const day = ymdInTz(dayMs, loc.timezone);
    for (const name of PRAYERS) {
      const at = times[name] - (before ? 10 * MIN : 0);
      const label = PRAYER_LABELS[name];
      out.push({
        id: `prayer:${day}:${name}:${before ? 'pre' : 'at'}`,
        icon: '🕌',
        text: t(before ? 'remPrayerSoon' : 'remPrayerNow', { name: label }),
        at,
        atTime: !before,
      });
    }
  }
  return out;
}

/** Durante la pantalla completa los avisos esperan (sin sonido); al salir se muestran. */
export function gate(fullscreen: boolean, queue: Reminder[], fresh: Reminder[], now = Date.now()): { show: Reminder[]; queue: Reminder[] } {
  const all = queue.filter((r) => r.at === undefined || now - r.at < STALE_MS);
  for (const r of fresh) if (!all.some((q) => q.id === r.id)) all.push(r);
  return fullscreen ? { show: [], queue: all } : { show: all, queue: [] };
}

/** Aviso al terminar una fase del Pomodoro. */
export function pomoReminder(finished: Phase, now: number): Reminder {
  return {
    id: `pomo:${finished}:${now}`,
    icon: finished === 'focus' ? '☕' : '⏱️',
    text: t(finished === 'focus' ? 'remFocusDone' : 'remBreakDone'),
  };
}

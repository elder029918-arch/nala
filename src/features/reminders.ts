// Qué recordatorios tocan ahora. Cada uno tiene un id único y se avisa una sola vez.
import { t } from '../lib/i18n/es';
import type { Settings } from '../lib/settings';
import type { Todo } from './todo/model';
import type { CalEvent } from './calendar/model';
import { dueSlot, type WaterState } from './water/model';
import type { Phase } from './pomodoro/model';

export interface Reminder {
  id: string;
  icon: string;
  text: string;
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
    if (td.start !== null && due(td.start)) {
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
    if (due(e.start - lead * MIN)) {
      const text = lead > 0 ? t('remEvent', { title: e.title, n: String(lead) }) : t('remEventNow', { title: e.title });
      push({ id: `event:${e.uid}:${e.start}`, icon: '📅', text });
    }
  }

  const slot = dueSlot(input.water, cfg.water, now);
  if (slot !== null && due(slot)) push({ id: `water:${slot}`, icon: '💧', text: t('remWater') });

  return out;
}

/** Aviso al terminar una fase del Pomodoro. */
export function pomoReminder(finished: Phase, now: number): Reminder {
  return {
    id: `pomo:${finished}:${now}`,
    icon: finished === 'focus' ? '☕' : '⏱️',
    text: t(finished === 'focus' ? 'remFocusDone' : 'remBreakDone'),
  };
}

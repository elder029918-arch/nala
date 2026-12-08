// Reloj de recordatorios (1 s): avanza el Pomodoro y avisa de tareas, eventos y agua.
import { get } from 'svelte/store';
import { settings } from '../lib/settings';
import { chime } from '../lib/sound';
import { pushReminder } from '../notch/toastStore';
import { advancePomo } from './pomodoro/store';
import { todos } from './todo/store';
import { water } from './water/store';
import { calendar } from './calendar/store';
import { dueReminders, pomoReminder, type Reminder } from './reminders';

const FIRED_KEY = 'nala.fired';
const KEEP_MS = 2 * 86_400_000;

function loadFired(): Map<string, number> {
  try {
    return new Map(JSON.parse(localStorage.getItem(FIRED_KEY) ?? '[]'));
  } catch {
    return new Map();
  }
}

export function startReminderLoop(): void {
  const fired = loadFired();
  const save = (now: number) => {
    for (const [id, at] of fired) if (now - at > KEEP_MS) fired.delete(id);
    localStorage.setItem(FIRED_KEY, JSON.stringify([...fired]));
  };
  const notify = (r: Reminder, kind: Parameters<typeof chime>[0], now: number) => {
    fired.set(r.id, now);
    pushReminder(r);
    if (get(settings).reminderSounds) chime(kind);
  };

  setInterval(() => {
    const now = Date.now();
    const finished = advancePomo(now);
    if (finished) notify(pomoReminder(finished, now), 'pomo', now);
    const due = dueReminders({
      todos: get(todos),
      events: get(calendar).events,
      water: get(water),
      cfg: get(settings),
      now,
      fired: new Set(fired.keys()),
    });
    for (const r of due) {
      const kind = r.id.startsWith('water') ? 'water' : r.id.startsWith('event') ? 'event' : 'todo';
      notify(r, kind, now);
    }
    if (finished || due.length) save(now);
  }, 1000);
}

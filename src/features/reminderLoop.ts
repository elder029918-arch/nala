// Reloj de recordatorios (1 s): avanza el Pomodoro y avisa de tareas, eventos y agua.
import { get } from 'svelte/store';
import { settings } from '../lib/settings';
import { chime } from '../lib/sound';
import { media, mediaControl } from '../lib/media';
import { isFullscreen, pushReminder } from '../notch/toastStore';
import { advancePomo } from './pomodoro/store';
import { todos } from './todo/store';
import { water } from './water/store';
import { calendar } from './calendar/store';
import { dueReminders, gate, musicPauseDue, pomoReminder, type Reminder } from './reminders';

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
  const kindOf = (r: Reminder): Parameters<typeof chime>[0] =>
    r.id.startsWith('pomo') ? 'pomo' : r.id.startsWith('water') ? 'water' : r.id.startsWith('event') || r.id.startsWith('prayer') ? 'event' : 'todo';
  // Avisos retenidos mientras hay pantalla completa (sin sonido ni marca de avisado).
  let held: Reminder[] = [];

  setInterval(() => {
    const now = Date.now();
    const finished = advancePomo(now);
    const fresh: Reminder[] = finished ? [pomoReminder(finished, now)] : [];
    fresh.push(...dueReminders({
      todos: get(todos),
      events: get(calendar).events,
      water: get(water),
      cfg: get(settings),
      now,
      fired: new Set(fired.keys()),
    }));
    const cfgNow = get(settings);
    // Pausa de música a la hora de la oración (no durante la pantalla completa, ni horas después).
    const pause = isFullscreen() ? null : musicPauseDue(cfgNow, now, new Set(fired.keys()));
    if (pause) {
      fired.set(pause, now);
      if (get(media)?.playing) mediaControl('playPause');
      save(now);
    }
    const g = gate(isFullscreen(), held, fresh, now);
    held = g.queue;
    if (!g.show.length) return;
    for (const r of g.show) {
      fired.set(r.id, now);
      pushReminder(r);
    }
    const cfg = get(settings);
    const isPrayer = (r: Reminder) => r.id.startsWith('prayer:');
    // La oración tiene su propio interruptor de sonido.
    const audible = g.show.filter((r) => !isPrayer(r) || cfg.prayer.sound);
    if (cfg.reminderSounds && audible.length) chime(kindOf(audible[0])); // un solo tono por tick

    save(now);
  }, 1000);
}

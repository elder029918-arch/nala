// "Esta semana": eventos que quedan hasta el fin de semana y tareas hechas desde su inicio.
import type { CalEvent } from '../calendar/model';
import type { Todo } from '../todo/model';
import { addDays, startOfDay } from '../../lib/day';

export function weekSummary(events: CalEvent[], todos: Todo[], now: number, weekStart: 'monday' | 'sunday'): { eventsLeft: number; tasksDone: number } {
  const dow = new Date(now).getDay(); // 0 = domingo
  const back = weekStart === 'monday' ? (dow + 6) % 7 : dow;
  const start = addDays(startOfDay(now), -back);
  const end = addDays(start, 7);
  return {
    eventsLeft: events.filter((e) => e.end > now && e.start < end).length,
    tasksDone: todos.filter((x) => x.done && x.doneAt !== null && x.doneAt >= start && x.doneAt < end).length,
  };
}

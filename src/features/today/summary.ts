// Resumen de la semana para la página "Hoy".
import type { CalEvent } from '../calendar/model';
import type { Todo } from '../todo/model';
import { last7, type WaterState } from '../water/model';
import type { PomoState } from '../pomodoro/model';
import { weekSummary } from '../widgets/week';
import { addDays, dayKey, startOfDay } from '../../lib/day';

export function weekStats(input: {
  todos: Todo[];
  events: CalEvent[];
  water: WaterState;
  pomo: PomoState;
  now: number;
  weekStart: 'monday' | 'sunday';
}): { tasksDone: number; eventsLeft: number; waterAvgMl: number; focusMs: number } {
  const { now } = input;
  const w = weekSummary(input.events, input.todos, now, input.weekStart);
  const days = last7(input.water, now);
  const waterAvgMl = Math.round(days.reduce((a, d) => a + d.ml, 0) / 7);
  const dow = new Date(now).getDay();
  const back = input.weekStart === 'monday' ? (dow + 6) % 7 : dow;
  const start = addDays(startOfDay(now), -back);
  let focusMs = 0;
  for (let i = 0; i <= back; i++) focusMs += input.pomo.focusLog[dayKey(addDays(start, i))] ?? 0;
  return { tasksDone: w.tasksDone, eventsLeft: w.eventsLeft, waterAvgMl, focusMs };
}

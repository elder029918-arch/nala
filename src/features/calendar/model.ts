// Calendario: rejillas de mes y semana y eventos de un día.
import type { WeekStart } from '../../lib/settings';

export interface CalEvent {
  uid: string;
  title: string;
  start: number;
  end: number;
  allDay: boolean;
}

export interface CalendarPayload {
  events: CalEvent[];
  error: string | null;
  updatedAt: number;
}

function startOfWeek(date: Date, weekStart: WeekStart): Date {
  const d = new Date(date.getFullYear(), date.getMonth(), date.getDate());
  const offset = weekStart === 'monday' ? (d.getDay() + 6) % 7 : d.getDay();
  d.setDate(d.getDate() - offset);
  return d;
}

/** Los 7 días de la semana de `date`. */
export function weekDays(date: Date, weekStart: WeekStart): Date[] {
  const first = startOfWeek(date, weekStart);
  return Array.from({ length: 7 }, (_, i) => new Date(first.getFullYear(), first.getMonth(), first.getDate() + i));
}

/** Semanas completas que cubren el mes (`month` 0–11). */
export function monthGrid(year: number, month: number, weekStart: WeekStart): Date[][] {
  const weeks: Date[][] = [];
  let cursor = startOfWeek(new Date(year, month, 1), weekStart);
  while (weeks.length === 0 || (cursor.getMonth() === month && cursor.getFullYear() === year) || weeks.length < 4) {
    const week = weekDays(cursor, weekStart);
    weeks.push(week);
    cursor = new Date(week[6].getFullYear(), week[6].getMonth(), week[6].getDate() + 1);
    if (cursor.getMonth() !== month && weeks.length >= 4) break;
  }
  return weeks;
}

/** Eventos que ocurren en el día local `day` (el fin es exclusivo). */
export function eventsOn(events: CalEvent[], day: Date): CalEvent[] {
  const from = new Date(day.getFullYear(), day.getMonth(), day.getDate()).getTime();
  const to = new Date(day.getFullYear(), day.getMonth(), day.getDate() + 1).getTime();
  return events.filter((e) => e.start < to && (e.end > from || (e.end === e.start && e.start >= from)));
}

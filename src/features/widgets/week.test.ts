import { describe, expect, it } from 'vitest';
import { weekSummary } from './week';

const at = (d: number, h = 12) => new Date(2026, 11, d, h).getTime(); // diciembre 2026: el 7 es lunes
const ev = (d: number, h = 10) => ({ uid: `${d}-${h}`, title: 'x', start: at(d, h), end: at(d, h + 1), allDay: false });
const todo = (doneAt: number | null) => ({ id: String(doneAt), text: 't', done: doneAt !== null, doneAt, start: null, end: null });

describe('esta semana', () => {
  it('cuenta eventos que quedan hasta el fin de semana y tareas hechas desde el inicio', () => {
    const now = at(9, 12); // miércoles
    const events = [ev(8), ev(9, 9), ev(9, 15), ev(13), ev(14)];
    const todos = [todo(at(7)), todo(at(6)), todo(null), todo(at(9, 8))];
    expect(weekSummary(events, todos, now, 'monday')).toEqual({ eventsLeft: 2, tasksDone: 2 });
  });
  it('con la semana en domingo, el domingo 13 ya es otra semana', () => {
    const now = at(9, 12);
    const events = [ev(12), ev(13)];
    const todos = [todo(at(6)), todo(at(7))];
    expect(weekSummary(events, todos, now, 'sunday')).toEqual({ eventsLeft: 1, tasksDone: 2 });
  });
});

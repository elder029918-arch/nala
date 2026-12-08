import { monthGrid, weekDays, eventsOn, type CalEvent } from './model';

const d = (y: number, m: number, day: number, h = 0) => new Date(y, m, day, h).getTime();

test('month_grid_monday_start', () => {
  const g = monthGrid(2026, 11, 'monday'); // diciembre 2026: el 1 es martes
  expect(g[0][0].getDate()).toBe(30);
  expect(g[0][1].getDate()).toBe(1);
  expect(g.every((w) => w.length === 7)).toBe(true);
  expect(g[0][0].getDay()).toBe(1);
  const last = g[g.length - 1];
  expect(last.some((x) => x.getMonth() === 11 && x.getDate() === 31)).toBe(true);
});

test('month_grid_sunday_start', () => {
  const g = monthGrid(2026, 11, 'sunday');
  expect(g[0][0].getDay()).toBe(0);
  expect(g[0][0].getDate()).toBe(29);
  expect(g[0][2].getDate()).toBe(1);
});

test('week_days', () => {
  const w = weekDays(new Date(2026, 11, 10), 'monday'); // jueves
  expect(w.map((x) => x.getDate())).toEqual([7, 8, 9, 10, 11, 12, 13]);
  expect(weekDays(new Date(2026, 11, 10), 'sunday')[0].getDate()).toBe(6);
});

test('events_on_includes_multi_day', () => {
  const ev: CalEvent[] = [
    { uid: 'a', title: 'Viaje', start: d(2026, 11, 8, 10), end: d(2026, 11, 10, 12), allDay: false },
    { uid: 'b', title: 'Feriado', start: d(2026, 11, 9), end: d(2026, 11, 10), allDay: true },
    { uid: 'c', title: 'Otro', start: d(2026, 11, 11, 9), end: d(2026, 11, 11, 10), allDay: false },
  ];
  expect(eventsOn(ev, new Date(2026, 11, 9)).map((e) => e.uid)).toEqual(['a', 'b']);
  // El fin exclusivo de un evento de todo el día no lo muestra al día siguiente.
  expect(eventsOn(ev, new Date(2026, 11, 10)).map((e) => e.uid)).toEqual(['a']);
});

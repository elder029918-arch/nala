import { dueReminders, pomoReminder } from './reminders';
import { defaultSettings } from '../lib/settings';
import { add, type Todo } from './todo/model';
import { initialWater } from './water/model';
import type { CalEvent } from './calendar/model';

const at = (h: number, m = 0) => new Date(2026, 11, 8, h, m).getTime();
const MIN = 60_000;
const base = (now: number, over: Partial<Parameters<typeof dueReminders>[0]> = {}) => ({
  todos: [] as Todo[],
  events: [] as CalEvent[],
  water: initialWater(),
  cfg: { ...defaultSettings, water: { ...defaultSettings.water, enabled: false } },
  now,
  fired: new Set<string>(),
  ...over,
});

test('todo_start_and_before_end', () => {
  const todos = add([], 'Estudiar', at(10), at(11));
  expect(dueReminders(base(at(9, 59), { todos }))).toEqual([]);
  const s = dueReminders(base(at(10), { todos }));
  expect(s.map((r) => r.text)).toEqual(['Empieza: Estudiar']);
  const e = dueReminders(base(at(10, 50), { todos, fired: new Set(s.map((r) => r.id)) }));
  expect(e.map((r) => r.text)).toEqual(['Quedan 10 min: Estudiar']);
});

test('done_todo_not_reminded', () => {
  const todos = add([], 'x', at(10)).map((t) => ({ ...t, done: true }));
  expect(dueReminders(base(at(10, 1), { todos }))).toEqual([]);
});

test('event_reminder_minutes_before', () => {
  const events: CalEvent[] = [{ uid: 'u', title: 'Médico', start: at(15), end: at(16), allDay: false }];
  expect(dueReminders(base(at(14, 49), { events }))).toEqual([]);
  expect(dueReminders(base(at(14, 50), { events })).map((r) => r.text)).toEqual(['Médico en 10 min']);
  const allDay: CalEvent[] = [{ uid: 'd', title: 'Feriado', start: at(0), end: at(24), allDay: true }];
  expect(dueReminders(base(at(9), { events: allDay }))).toEqual([]);
});

test('water_reminder_when_due', () => {
  const cfg = { ...defaultSettings };
  const r = dueReminders(base(at(12, 1), { cfg }));
  expect(r.map((x) => x.text)).toEqual(['Hora de beber agua']);
  expect(r[0].id).toBe(`water:${at(12)}`);
});

test('pomodoro_finish_reminder', () => {
  expect(pomoReminder('focus', at(10)).text).toBe('¡Foco terminado! Toca descansar');
  expect(pomoReminder('short', at(10)).text).toBe('Descanso terminado');
  expect(pomoReminder('long', at(10)).id).toBe(`pomo:long:${at(10)}`);
});

test('overdue_reminders_fire_once', () => {
  const todos = add([], 'x', at(10));
  const first = dueReminders(base(at(10, 20), { todos }));
  expect(first).toHaveLength(1);
  expect(dueReminders(base(at(10, 21), { todos, fired: new Set(first.map((r) => r.id)) }))).toEqual([]);
});

test('old_overdue_skipped', () => {
  const todos = add([], 'x', at(8));
  expect(dueReminders(base(at(10), { todos }))).toEqual([]);
});

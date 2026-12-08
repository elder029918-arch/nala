import { initialWater, drink, refill, snooze, today, last7, bestDay, dueSlot, nextReminder, migrateWater } from './model';

const cfg = { enabled: true, goalMl: 2000, bottleMl: 500, startHour: 9, endHour: 21 };
const at = (h: number, m = 0, d = 8) => new Date(2026, 11, d, h, m).getTime();

test('drink_adds_today', () => {
  let s = drink(initialWater(), 250, at(10));
  s = refill(s, 500, at(11));
  expect(today(s, at(12))).toBe(750);
});

test('water_resets_at_midnight', () => {
  const s = drink(initialWater(), 250, at(23));
  expect(today(s, at(0, 5, 9))).toBe(0);
});

test('last7_fills_missing_days_with_zero', () => {
  let s = drink(initialWater(), 300, at(10, 0, 6));
  s = drink(s, 500, at(10, 0, 8));
  const l = last7(s, at(12));
  expect(l).toHaveLength(7);
  expect(l.map((x) => x.ml)).toEqual([0, 0, 0, 0, 300, 0, 500]);
  expect(l[6].day).toBe('2026-12-08');
});

test('best_day_of_week', () => {
  let s = drink(initialWater(), 1800, at(10, 0, 5));
  s = drink(s, 900, at(10, 0, 8));
  expect(bestDay(s, at(12))).toEqual({ day: '2026-12-05', ml: 1800 });
  expect(bestDay(initialWater(), at(12))).toBeNull();
});

test('reminders_spread_over_active_hours', () => {
  const s = initialWater();
  expect(dueSlot(s, cfg, at(12, 30))).toBe(at(12));
  expect(nextReminder(s, cfg, at(12, 30))).toBe(at(15));
  expect(dueSlot(s, cfg, at(9, 1))).toBe(at(9));
});

test('no_reminder_outside_hours_or_goal_met', () => {
  expect(dueSlot(initialWater(), cfg, at(8))).toBeNull();
  expect(dueSlot(initialWater(), cfg, at(22))).toBeNull();
  expect(dueSlot(drink(initialWater(), 2000, at(10)), cfg, at(12, 30))).toBeNull();
  expect(dueSlot(initialWater(), { ...cfg, enabled: false }, at(12, 30))).toBeNull();
});

test('snooze_delays_30_min', () => {
  const s = snooze(initialWater(), at(12, 5));
  expect(dueSlot(s, cfg, at(12, 10))).toBeNull();
  expect(dueSlot(s, cfg, at(12, 36))).toBe(at(12, 35));
  expect(dueSlot(s, cfg, at(15, 1))).toBe(at(15));
});

test('migrate_drops_non_numeric_log_values', () => {
  expect(migrateWater({ log: { '2026-12-08': 500, x: 'mucho' }, snoozedUntil: null }).log).toEqual({ '2026-12-08': 500 });
});

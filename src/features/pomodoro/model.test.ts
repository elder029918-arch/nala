import { initialPomo, start, pause, resume, stop, tick, leftMs, focusToday, migratePomo } from './model';

const cfg = { focusMin: 25, shortMin: 5, longMin: 15, sessionsPerRound: 4 };
const MIN = 60_000;
const t0 = new Date(2026, 11, 8, 10, 0).getTime();

test('start_sets_focus_end', () => {
  const s = start(initialPomo(), cfg, t0);
  expect(s.phase).toBe('focus');
  expect(s.endsAt).toBe(t0 + 25 * MIN);
  expect(leftMs(s, t0 + MIN)).toBe(24 * MIN);
});

test('pause_and_resume_keep_remaining', () => {
  let s = start(initialPomo(), cfg, t0);
  s = pause(s, t0 + 5 * MIN);
  expect(leftMs(s, t0 + 60 * MIN)).toBe(20 * MIN);
  s = resume(s, t0 + 60 * MIN);
  expect(s.endsAt).toBe(t0 + 80 * MIN);
});

test('focus_end_goes_to_short_break', () => {
  const s = start(initialPomo(), cfg, t0);
  const r = tick(s, cfg, t0 + 25 * MIN);
  expect(r.finished).toBe('focus');
  expect(r.state.phase).toBe('short');
  expect(r.state.endsAt).toBe(t0 + 30 * MIN);
  expect(focusToday(r.state, t0)).toBe(25 * MIN);
  const r2 = tick(r.state, cfg, t0 + 30 * MIN);
  expect(r2.finished).toBe('short');
  expect(r2.state.phase).toBe('idle');
  expect(r2.state.session).toBe(2);
});

test('fourth_focus_goes_to_long_break', () => {
  let s = initialPomo();
  let now = t0;
  for (let i = 1; i <= 3; i++) {
    s = start(s, cfg, now);
    now += 25 * MIN;
    s = tick(s, cfg, now).state;
    now += 5 * MIN;
    s = tick(s, cfg, now).state;
  }
  s = start(s, cfg, now);
  const r = tick(s, cfg, now + 25 * MIN);
  expect(r.state.phase).toBe('long');
  const r2 = tick(r.state, cfg, now + 40 * MIN);
  expect(r2.finished).toBe('long');
  expect(r2.state.session).toBe(1);
});

test('resume_after_sleep_uses_wall_clock', () => {
  const s = start(initialPomo(), cfg, t0);
  const later = t0 + 120 * MIN;
  const r = tick(s, cfg, later);
  expect(r.finished).toBe('focus');
  expect(r.state.endsAt).toBe(later + 5 * MIN);
  expect(tick(r.state, cfg, later).finished).toBeNull();
});

test('focus_today_resets_at_midnight', () => {
  const s = tick(start(initialPomo(), cfg, t0), cfg, t0 + 25 * MIN).state;
  expect(focusToday(s, t0 + 60 * MIN)).toBe(25 * MIN);
  expect(focusToday(s, new Date(2026, 11, 9, 0, 1).getTime())).toBe(0);
});

test('stop_returns_to_idle_without_counting', () => {
  const s = stop(start(initialPomo(), cfg, t0));
  expect(s.phase).toBe('idle');
  expect(focusToday(s, t0)).toBe(0);
});

test('migrate_rejects_unknown_phase', () => {
  expect(migratePomo({ phase: 'siesta', endsAt: 5 })).toEqual(initialPomo());
  expect(migratePomo({ phase: 'focus', endsAt: 'mañana' })).toEqual(initialPomo());
});

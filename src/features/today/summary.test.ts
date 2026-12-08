import { describe, expect, it } from 'vitest';
import { weekStats } from './summary';
import { initialWater } from '../water/model';
import { initialPomo } from '../pomodoro/model';
import { dayKey } from '../../lib/day';

const at = (d: number, h = 12) => new Date(2026, 11, d, h).getTime(); // el 7 es lunes

describe('resumen de la semana', () => {
  it('agua media de 7 días (vacíos = 0) y foco solo de esta semana', () => {
    const now = at(9);
    const water = { ...initialWater(), log: { [dayKey(at(9))]: 1400, [dayKey(at(8))]: 700 } };
    const pomo = { ...initialPomo(), focusLog: { [dayKey(at(9))]: 25 * 60_000, [dayKey(at(7))]: 50 * 60_000, [dayKey(at(6))]: 99 * 60_000 } };
    const s = weekStats({ todos: [], events: [], water, pomo, now, weekStart: 'monday' });
    expect(s.waterAvgMl).toBe(300);
    expect(s.focusMs).toBe(75 * 60_000);
    expect(s.tasksDone).toBe(0);
    expect(s.eventsLeft).toBe(0);
  });
});

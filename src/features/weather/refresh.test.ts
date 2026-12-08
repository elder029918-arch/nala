import { expect, it } from 'vitest';
import { nextRefreshMs } from './refresh';

it('tras un error reintenta a los 5 min; si fue bien, a los 30', () => {
  expect(nextRefreshMs(false)).toBe(5 * 60_000);
  expect(nextRefreshMs(true)).toBe(30 * 60_000);
});

it('convierte la hora local de la ubicación a UTC', async () => {
  const { localToMs, agoText } = await import('./store');
  expect(localToMs('2026-12-08T08:25', 'Europe/Madrid')).toBe(Date.UTC(2026, 11, 8, 7, 25));
  expect(localToMs('2026-07-01T06:00', 'Europe/Madrid')).toBe(Date.UTC(2026, 6, 1, 4, 0));
  expect(localToMs('basura', 'UTC')).toBeNull();
  expect(agoText(0, 45 * 60_000)).toBe('hace 45 min');
});

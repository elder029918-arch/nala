import { expect, it } from 'vitest';
import { springCurve } from './spring';
import { OPEN_DELAY_MS } from './openState';

it('el notch se abre casi al instante', () => {
  expect(OPEN_DELAY_MS).toBeLessThanOrEqual(80);
});

it('la curva de muelle va de 0 a 1 con un rebote pequeño', () => {
  const c = springCurve();
  expect(c.startsWith('linear(0')).toBe(true);
  expect(c.endsWith(' 1)')).toBe(true);
  const pts = c.slice(7, -1).split(',').map((x) => parseFloat(x));
  const max = Math.max(...pts);
  expect(max).toBeGreaterThan(1);
  expect(max).toBeLessThanOrEqual(1.06);
});

import { describe, expect, it } from 'vitest';
import { initial } from './machine';
import { mascotVisible } from './visible';

describe('mascota con el notch oculto', () => {
  const idle = { ...initial(), background: 'peek' as const };
  it('sin la opción, como siempre: se ve asomando', () => {
    expect(mascotVisible(idle, false)).toBe(true);
    expect(mascotVisible(initial(), false)).toBe(false);
  });
  it('con la opción, solo cuando reacciona', () => {
    expect(mascotVisible(idle, true)).toBe(false);
    expect(mascotVisible({ ...idle, reaction: 'full' }, true)).toBe(true);
  });
});

test('se ve mientras escucha o piensa', () => {
  const s = { ...initial(), activity: 'listening' as const };
  expect(mascotVisible(s, true)).toBe(true);
});

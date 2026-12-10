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

import { idleGesture } from './visible';

test('con el notch oculto se asoma de vez en cuando, con menos frecuencia', () => {
  const base = { enabled: true, fullscreen: false, pose: 'hidden', visible: false, hideWhenIdle: true };
  expect(idleGesture(base)).toEqual({ allowed: true, minMs: 60_000, spreadMs: 90_000 });
  expect(idleGesture({ ...base, hideWhenIdle: false, visible: true })).toEqual({ allowed: true, minMs: 20_000, spreadMs: 25_000 });
  expect(idleGesture({ ...base, hideWhenIdle: false, visible: false }).allowed).toBe(false);
  expect(idleGesture({ ...base, pose: 'sleep' }).allowed).toBe(false);
  expect(idleGesture({ ...base, fullscreen: true }).allowed).toBe(false);
  expect(idleGesture({ ...base, enabled: false }).allowed).toBe(false);
});

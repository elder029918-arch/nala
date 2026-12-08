import { initial, step } from './machine';
import { defaultMascotSettings } from '../lib/settings';

const cfg = defaultMascotSettings;

test('start saluda 4 s y luego se oculta', () => {
  let s = step(initial(), { kind: 'start' }, 0, cfg);
  expect(s.reaction).toBe('greet');
  s = step(s, { kind: 'tick' }, 4001, cfg);
  expect(s.reaction).toBeNull();
  expect(s.background).toBe('hidden');
});

test('away asoma, tras 10 min duerme, returned saluda y oculta', () => {
  let s = step(initial(), { kind: 'away' }, 0, cfg);
  expect(s.background).toBe('peek');
  s = step(s, { kind: 'tick' }, 600_000, cfg);
  expect(s.background).toBe('sleep');
  s = step(s, { kind: 'returned' }, 600_500, cfg);
  expect(s.background).toBe('hidden');
  expect(s.reaction).toBe('wave');
});

test('enchufar mientras está asomada: reacción y vuelve a asomarse', () => {
  let s = step(initial(), { kind: 'away' }, 0, cfg);
  s = step(s, { kind: 'battery', events: ['Plugged'], percent: 50, ac: true }, 1000, cfg);
  expect(s.reaction).toBe('charge');
  s = step(s, { kind: 'tick' }, 4600, cfg);
  expect(s.reaction).toBeNull();
  expect(s.background).toBe('peek');
});

test('volver durante el saludo de inicio: wave se encola tras greet', () => {
  let s = step(initial(), { kind: 'start' }, 0, cfg);
  s = step(s, { kind: 'returned' }, 1000, cfg);
  expect(s.reaction).toBe('greet');
  expect(s.queue).toEqual(['wave']);
  s = step(s, { kind: 'tick' }, 4001, cfg);
  expect(s.reaction).toBe('wave');
});

test('mood por batería', () => {
  const b = (p: number, ac: boolean) => step(initial(), { kind: 'battery', events: [], percent: p, ac }, 0, cfg).mood;
  expect(b(9, false)).toBe('alert');
  expect(b(15, false)).toBe('tired');
  expect(b(15, true)).toBe('ok');
  expect(b(80, false)).toBe('ok');
});

test('desactivada no reacciona', () => {
  const off = { ...cfg, enabled: false };
  const s = step(initial(), { kind: 'start' }, 0, off);
  expect(s.reaction).toBeNull();
  expect(s.background).toBe('hidden');
});

test('sin peekWhenAway no se asoma', () => {
  const s = step(initial(), { kind: 'away' }, 0, { ...cfg, peekWhenAway: false });
  expect(s.background).toBe('hidden');
});

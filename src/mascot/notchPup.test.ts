import { notchPup } from './notchPup';

const on = { enabled: true, inNotch: true };

test('acostada con los ojos abiertos mientras usas el PC', () => {
  expect(notchPup({ ...on, away: false, mode: 'clock' })).toBe('awake');
  expect(notchPup({ ...on, away: false, mode: 'minimal' })).toBe('awake');
});

test('se duerme cuando dejas de mover el teclado y el mouse', () => {
  expect(notchPup({ ...on, away: true, mode: 'clock' })).toBe('asleep');
});

test('no aparece con música, letra o si la apagas', () => {
  expect(notchPup({ ...on, away: false, mode: 'music' })).toBeNull();
  expect(notchPup({ ...on, away: true, mode: 'lyric' })).toBeNull();
  expect(notchPup({ enabled: true, inNotch: false, away: false, mode: 'clock' })).toBeNull();
  expect(notchPup({ enabled: false, inNotch: true, away: false, mode: 'clock' })).toBeNull();
});

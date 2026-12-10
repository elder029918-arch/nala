import { expect, test } from 'vitest';
import { flashFor, petMood } from './petMood';

const base = { voice: 'idle' as const, musicPlaying: false, flash: null, now: 1000 };

test('tranquila si no pasa nada', () => {
  expect(petMood(base)).toBe('idle');
});

test('habla mientras le hablas a Nala', () => {
  expect(petMood({ ...base, voice: 'listening' })).toBe('talk');
  expect(petMood({ ...base, voice: 'thinking' })).toBe('talk');
});

test('baila mientras suena música', () => {
  expect(petMood({ ...base, musicPlaying: true })).toBe('dance');
});

test('se enoja si algo falla y se alegra si sale bien, un rato', () => {
  const angry = flashFor('error', 1000);
  expect(petMood({ ...base, flash: angry, now: 2000 })).toBe('angry');
  expect(petMood({ ...base, flash: angry, now: 1000 + 3001 })).toBe('idle');
  expect(petMood({ ...base, flash: flashFor('done', 1000), now: 1500 })).toBe('happy');
  expect(petMood({ ...base, flash: flashFor('drop', 1000), now: 1500 })).toBe('happy');
  expect(petMood({ ...base, flash: flashFor('plugged', 1000), now: 1500 })).toBe('happy');
  expect(petMood({ ...base, flash: flashFor('reply', 1000), now: 1500 })).toBe('talk');
});

test('enojada o feliz gana a bailar y a hablar', () => {
  expect(petMood({ ...base, musicPlaying: true, voice: 'listening', flash: flashFor('error', 1000) })).toBe('angry');
  expect(petMood({ ...base, voice: 'listening', musicPlaying: true })).toBe('talk');
});

import { positionAt, type MediaState } from './media';

const s: MediaState = {
  app: 'Spotify.exe', title: 't', artist: 'a', album: '', playing: true,
  durationMs: 200_000, positionMs: 10_000, sampledAt: 1_000_000, art: null,
};

test('avanza solo si suena', () => {
  expect(positionAt(s, 1_003_000)).toBe(13_000);
  expect(positionAt({ ...s, playing: false }, 1_003_000)).toBe(10_000);
});

test('se limita a la duración salvo si es 0', () => {
  expect(positionAt(s, 9_000_000)).toBe(200_000);
  expect(positionAt({ ...s, durationMs: 0 }, 1_500_000)).toBe(510_000);
});

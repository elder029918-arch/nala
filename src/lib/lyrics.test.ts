import { vi } from 'vitest';
import { get } from 'svelte/store';

const { invoke } = vi.hoisted(() => ({ invoke: vi.fn(async () => '[00:01.00]hola') }));
vi.mock('@tauri-apps/api/core', () => ({ invoke }));
vi.mock('@tauri-apps/api/event', () => ({ listen: vi.fn(async () => () => {}) }));

import { media, type MediaState } from './media';
import { settings, defaultSettings } from './settings';
import { initLyrics, lyricLines, playhead } from './lyrics';

const song = (title: string, playing = true): MediaState => ({
  app: 'x', title, artist: 'a', album: '', playing, durationMs: 100_000, positionMs: 0, sampledAt: Date.now(), art: null,
});
const withMusic = (enabled: boolean, lyrics: boolean) =>
  settings.set({ ...defaultSettings, music: { ...defaultSettings.music, enabled, lyrics } });
const flush = () => new Promise((r) => setTimeout(r, 0));

beforeEach(() => {
  invoke.mockClear();
  media.set(null);
  withMusic(true, true);
});

test('no pide letras si la música está oculta', async () => {
  withMusic(false, true);
  initLyrics();
  media.set(song('uno'));
  await flush();
  expect(invoke).not.toHaveBeenCalled();
});

test('al reactivar las letras carga la canción actual', async () => {
  withMusic(true, false);
  initLyrics();
  media.set(song('dos'));
  await flush();
  expect(invoke).not.toHaveBeenCalled();
  withMusic(true, true);
  await flush();
  expect(invoke).toHaveBeenCalledTimes(1);
  expect(get(lyricLines)).toEqual([{ timeMs: 1000, text: 'hola' }]);
});

test('sin reproducción no hay temporizador', () => {
  vi.useFakeTimers();
  media.set(song('tres', false));
  const stop = playhead.subscribe(() => {});
  expect(vi.getTimerCount()).toBe(0);
  media.set(song('tres', true));
  expect(vi.getTimerCount()).toBe(1);
  media.set(null);
  expect(vi.getTimerCount()).toBe(0);
  stop();
  vi.useRealTimers();
});

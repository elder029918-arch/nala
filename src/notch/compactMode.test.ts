import { compactMode } from './compactMode';
import type { MediaState } from '../lib/media';

const m = (playing: boolean): MediaState => ({
  app: 'x', title: 't', artist: 'a', album: '', playing, durationMs: 1, positionMs: 0, sampledAt: 0, art: null,
});
const base = { media: null, minimalNotch: true, lyricsPill: true, hasLyricLine: false, musicEnabled: true };

test('minimal_only_when_nothing_plays', () => {
  expect(compactMode(base)).toBe('minimal');
  expect(compactMode({ ...base, minimalNotch: false })).toBe('clock');
  expect(compactMode({ ...base, media: m(false) })).toBe('music');
});

test('music_when_playing', () => {
  expect(compactMode({ ...base, media: m(true) })).toBe('music');
});

test('lyric_when_line_and_enabled', () => {
  expect(compactMode({ ...base, media: m(true), hasLyricLine: true })).toBe('lyric');
  expect(compactMode({ ...base, media: m(true), hasLyricLine: true, lyricsPill: false })).toBe('music');
});

test('paused_shows_music_not_lyric', () => {
  expect(compactMode({ ...base, media: m(false), hasLyricLine: true })).toBe('music');
});

test('music_disabled_behaves_as_nothing_playing', () => {
  expect(compactMode({ ...base, media: m(true), musicEnabled: false })).toBe('minimal');
});

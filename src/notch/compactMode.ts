// Qué muestra el notch cerrado según lo que suena y los ajustes.
import type { MediaState } from '../lib/media';

export type CompactMode = 'minimal' | 'clock' | 'music' | 'lyric';

export function compactMode(s: {
  media: MediaState | null;
  minimalNotch: boolean;
  lyricsPill: boolean;
  hasLyricLine: boolean;
  musicEnabled: boolean;
}): CompactMode {
  if (!s.media || !s.musicEnabled) return s.minimalNotch ? 'minimal' : 'clock';
  if (s.media.playing && s.lyricsPill && s.hasLyricLine) return 'lyric';
  return 'music';
}

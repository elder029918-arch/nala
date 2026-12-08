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
  // En pausa cuenta como "no suena nada": la página de música sigue mostrando la canción.
  if (!s.media || !s.media.playing || !s.musicEnabled) return s.minimalNotch ? 'minimal' : 'clock';
  if (s.lyricsPill && s.hasLyricLine) return 'lyric';
  return 'music';
}

// El ánimo de la mascota del notch según lo que hace Nala. Pura: el tiempo entra como parámetro.
import type { VoiceStateName } from './machine';

export type PetMood = 'idle' | 'talk' | 'dance' | 'angry' | 'happy';
/** Un ánimo que dura un rato tras un suceso. */
export type Flash = { mood: 'angry' | 'happy' | 'talk'; until: number } | null;
export type PetEvent = 'error' | 'done' | 'reply' | 'drop' | 'plugged';

const FLASH: Record<PetEvent, { mood: 'angry' | 'happy' | 'talk'; ms: number }> = {
  error: { mood: 'angry', ms: 3000 },
  done: { mood: 'happy', ms: 2600 },
  drop: { mood: 'happy', ms: 2200 },
  plugged: { mood: 'happy', ms: 2200 },
  reply: { mood: 'talk', ms: 3000 },
};

export function flashFor(ev: PetEvent, now: number): Flash {
  const f = FLASH[ev];
  return { mood: f.mood, until: now + f.ms };
}

export function petMood(o: { voice: VoiceStateName; musicPlaying: boolean; flash: Flash; now: number }): PetMood {
  if (o.flash && o.now < o.flash.until) return o.flash.mood;
  if (o.voice === 'listening' || o.voice === 'thinking') return 'talk';
  if (o.musicPlaying) return 'dance';
  return 'idle';
}

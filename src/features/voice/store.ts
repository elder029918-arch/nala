import { get, writable } from 'svelte/store';
import { listen } from '@tauri-apps/api/event';
import { IDLE, voiceActive, voiceStep, type VoiceEvent, type VoiceView } from './model';

export const voice = writable<VoiceView>(IDLE);

let expiry: ReturnType<typeof setTimeout> | undefined;

export async function initVoiceStore(): Promise<void> {
  await listen<VoiceEvent>('nala://voice', (e) => {
    const now = Date.now();
    const next = voiceStep(get(voice), e.payload, now);
    voice.set(next);
    clearTimeout(expiry);
    if (next.state !== 'idle') {
      // El resultado se va a los 4 s; escuchando/pensando, si dejan de llegar eventos (45 s).
      expiry = setTimeout(() => voice.update((v) => (voiceActive(v, Date.now()) ? v : IDLE)), next.until - now + 20);
    }
  });
}

import { writable } from 'svelte/store';
import { listen } from '@tauri-apps/api/event';
import { IDLE, RESULT_MS, voiceActive, voiceStep, type VoiceEvent, type VoiceView } from './model';

export const voice = writable<VoiceView>(IDLE);

let expiry: ReturnType<typeof setTimeout> | undefined;

export async function initVoiceStore(): Promise<void> {
  await listen<VoiceEvent>('nala://voice', (e) => {
    voice.update((v) => voiceStep(v, e.payload, Date.now()));
    clearTimeout(expiry);
    if (e.payload.state === 'done' || e.payload.state === 'error') {
      // Pasados 4 s el resultado se va y el notch vuelve a lo suyo.
      expiry = setTimeout(() => voice.update((v) => (voiceActive(v, Date.now()) ? v : IDLE)), RESULT_MS + 20);
    }
  });
}

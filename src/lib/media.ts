// Lo que suena (espejo de src-tauri/src/media/model.rs) y controles.
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { writable } from 'svelte/store';

export interface MediaState {
  app: string;
  title: string;
  artist: string;
  album: string;
  playing: boolean;
  durationMs: number;
  positionMs: number;
  sampledAt: number;
  art: string | null;
}

/** Posición estimada en `nowMs` (igual que `position_at` en Rust). */
export function positionAt(s: MediaState, nowMs: number): number {
  const pos = s.playing ? s.positionMs + Math.max(0, nowMs - s.sampledAt) : s.positionMs;
  return s.durationMs > 0 ? Math.min(pos, s.durationMs) : pos;
}

export type MediaAction = 'playPause' | 'next' | 'previous';

export function mediaControl(action: MediaAction): void {
  invoke('media_control', { action }).catch(() => {});
}

export const media = writable<MediaState | null>(null);

export async function initMediaStore(): Promise<void> {
  media.set(await invoke<MediaState | null>('get_media').catch(() => null));
  await listen<MediaState | null>('nala://media', (e) => media.set(e.payload));
}

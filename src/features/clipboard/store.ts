// Historial del portapapeles (lo vigila Rust).
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { writable } from 'svelte/store';

export type ClipItem = { text: string; at: number };

export const clips = writable<ClipItem[]>([]);

export async function initClipboardStore(): Promise<void> {
  clips.set(await invoke<ClipItem[]>('clipboard_history').catch(() => []));
  await listen<ClipItem[]>('nala://clipboard', (e) => clips.set(e.payload));
}

export const copyClip = (text: string) => invoke('clipboard_copy', { text }).catch(() => {});
export const clearClips = () => invoke('clipboard_clear').catch(() => {});

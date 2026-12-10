// ¿Estás usando el PC? Rust avisa con `nala://presence` tras unos minutos sin teclado ni mouse.
import { writable } from 'svelte/store';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';

export const away = writable(false);

let started = false;
/** Empieza a escuchar (una vez por ventana). */
export function initPresence(): void {
  if (started) return;
  started = true;
  invoke<boolean>('get_presence').then((a) => away.set(!!a)).catch(() => {});
  listen<{ kind: 'away' | 'returned' }>('nala://presence', (e) => away.set(e.payload.kind === 'away')).catch(() => {});
}

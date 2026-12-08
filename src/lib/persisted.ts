// Store de Svelte guardado en %APPDATA%\Nala\data\<nombre>.json (vía Rust).
import { invoke } from '@tauri-apps/api/core';
import { writable, type Writable } from 'svelte/store';

export type DataName = 'todos' | 'water' | 'pomodoro' | 'calendar';
const SAVE_DELAY_MS = 500;

export type Persisted<T> = Writable<T> & { ready: Promise<void> };

/** Carga al crearse; guarda 500 ms después del último cambio. `migrate` valida lo leído. */
export function persisted<T>(name: DataName, initial: T, migrate?: (raw: unknown) => T): Persisted<T> {
  const store = writable<T>(initial);
  let loaded = false;
  let timer: ReturnType<typeof setTimeout> | undefined;

  const ready = invoke<unknown>('load_data', { name })
    .then((raw) => {
      if (raw !== null && raw !== undefined) store.set(migrate ? migrate(raw) : (raw as T));
    })
    .catch(() => {})
    .finally(() => {
      loaded = true;
    });

  function schedule(value: T): void {
    if (!loaded) return;
    clearTimeout(timer);
    timer = setTimeout(() => invoke('save_data', { name, value }).catch(() => {}), SAVE_DELAY_MS);
  }

  return {
    subscribe: store.subscribe,
    set(v: T) {
      store.set(v);
      schedule(v);
    },
    update(fn: (v: T) => T) {
      store.update((v) => {
        const next = fn(v);
        schedule(next);
        return next;
      });
    },
    ready,
  };
}

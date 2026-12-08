// Store de Svelte guardado en %APPDATA%\Nala\data\<nombre>.json (vía Rust).
import { invoke } from '@tauri-apps/api/core';
import { writable, type Writable } from 'svelte/store';

export type DataName = 'todos' | 'water' | 'pomodoro' | 'calendar' | 'shelf';
const SAVE_DELAY_MS = 500;

export type Persisted<T> = Writable<T> & { ready: Promise<void> };

const same = (a: unknown, b: unknown) => JSON.stringify(a) === JSON.stringify(b);

/** Carga al crearse; guarda 500 ms después del último cambio. `migrate` valida lo leído.
 *  Si `migrate` perdió datos (por defecto: volvió al valor inicial con un archivo que no lo era),
 *  se guarda una copia `.bak` antes del primer guardado. Si no se pudo leer, no se guarda nunca
 *  en esta sesión, para no pisar el archivo real. */
export function persisted<T>(
  name: DataName,
  initial: T,
  migrate?: (raw: unknown) => T,
  lossy: (raw: unknown, value: T) => boolean = (raw, value) => same(value, initial) && !same(raw, initial),
): Persisted<T> {
  const store = writable<T>(initial);
  let loaded = false;
  let timer: ReturnType<typeof setTimeout> | undefined;

  const ready = invoke<unknown>('load_data', { name })
    .then(async (raw) => {
      if (raw !== null && raw !== undefined) {
        const value = migrate ? migrate(raw) : (raw as T);
        if (migrate && lossy(raw, value)) await invoke('backup_data', { name });
        store.set(value);
      }
      loaded = true;
    })
    .catch(() => {});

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

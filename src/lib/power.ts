// Estado de energía que emite Rust en `nala://battery` (Task 7).
import { writable } from 'svelte/store';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';

export type BatteryEventName = 'Plugged' | 'Unplugged' | 'Full' | 'Low' | 'Critical';

export interface PowerPayload {
  ac: boolean | null;
  percent: number | null;
  hasBattery: boolean;
  saver: boolean;
  events: BatteryEventName[];
}

export const power = writable<PowerPayload>({ ac: null, percent: null, hasBattery: false, saver: false, events: [] });

/** Carga la última muestra y escucha cambios. `onEvents` recibe cada carga con eventos. */
export async function initPowerStore(onPayload?: (p: PowerPayload) => void): Promise<void> {
  const first = await invoke<PowerPayload | null>('get_power');
  if (first) power.set(first);
  await listen<PowerPayload>('nala://battery', (e) => {
    power.set(e.payload);
    onPayload?.(e.payload);
  });
}

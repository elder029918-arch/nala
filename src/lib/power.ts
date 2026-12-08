// Estado de energía que emite Rust en `nala://battery` (Task 7).
import { writable } from 'svelte/store';

export type BatteryEventName = 'Plugged' | 'Unplugged' | 'Full' | 'Low' | 'Critical';

export interface PowerPayload {
  ac: boolean | null;
  percent: number | null;
  hasBattery: boolean;
  saver: boolean;
  events: BatteryEventName[];
}

export const power = writable<PowerPayload>({ ac: null, percent: null, hasBattery: false, saver: false, events: [] });

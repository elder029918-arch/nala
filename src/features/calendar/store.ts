// Eventos del calendario (los descarga Rust).
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { writable } from 'svelte/store';
import type { CalendarPayload } from './model';

export const calendar = writable<CalendarPayload>({ events: [], error: null, updatedAt: 0 });

export async function initCalendarStore(): Promise<void> {
  calendar.set(await invoke<CalendarPayload>('calendar_events').catch(() => ({ events: [], error: null, updatedAt: 0 })));
  await listen<CalendarPayload>('nala://calendar', (e) => calendar.set(e.payload));
}

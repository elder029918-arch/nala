// Clima de la ubicación de los ajustes: se pide al iniciar, cada 30 min y al cambiar ubicación o unidad.
import { invoke } from '@tauri-apps/api/core';
import { writable } from 'svelte/store';
import { settings, type Settings } from '../../lib/settings';
import { nextRefreshMs } from './refresh';

export interface Day { date: string; code: number; max: number; min: number; sunrise: string; sunset: string }
export interface Forecast {
  current: { temp: number; feels: number; code: number; isDay: boolean; wind: number };
  daily: Day[];
  unit: 'c' | 'f';
  timezone: string;
  fetchedAt: number;
  stale: boolean;
}

export const weather = writable<{ forecast: Forecast | null; error: string | null; loading: boolean }>({
  forecast: null,
  error: null,
  loading: false,
});

let timer: ReturnType<typeof setTimeout> | undefined;
let lastKey = '';

const keyOf = (s: Settings) => (s.location ? `${s.location.lat},${s.location.lon},${s.weather.unit}` : '');

export async function refreshWeather(force = false): Promise<void> {
  clearTimeout(timer);
  weather.update((w) => ({ ...w, loading: true }));
  let ok = false;
  try {
    const forecast = await invoke<Forecast>('weather_get', { force });
    weather.set({ forecast, error: forecast.stale ? 'Sin conexión; el clima se actualizará solo' : null, loading: false });
    ok = !forecast.stale;
  } catch (e) {
    weather.update((w) => ({ ...w, error: String(e), loading: false }));
  }
  timer = setTimeout(() => refreshWeather(), nextRefreshMs(ok));
}

/** Arranca el clima cuando hay ubicación y lo vuelve a pedir si cambia. */
export function initWeatherStore(): void {
  settings.subscribe((s) => {
    const key = keyOf(s);
    if (key === lastKey) return;
    lastKey = key;
    clearTimeout(timer);
    if (!key) {
      weather.set({ forecast: null, error: null, loading: false });
      return;
    }
    weather.set({ forecast: null, error: null, loading: true });
    refreshWeather(true);
  });
}

/** "Hace X min" para el clima guardado. */
export function agoText(ms: number, now: number): string {
  const min = Math.max(0, Math.round((now - ms) / 60_000));
  if (min < 1) return 'ahora';
  if (min < 60) return `hace ${min} min`;
  return `hace ${Math.round(min / 60)} h`;
}

/** `YYYY-MM-DDTHH:MM` en la zona de la ubicación → ms UTC (para el cielo). */
export function localToMs(local: string, tz: string): number | null {
  const m = /^(\d{4})-(\d{2})-(\d{2})T(\d{2}):(\d{2})/.exec(local);
  if (!m) return null;
  const guess = Date.UTC(+m[1], +m[2] - 1, +m[3], +m[4], +m[5]);
  const parts = new Intl.DateTimeFormat('en-US', { timeZone: tz, hourCycle: 'h23', year: 'numeric', month: 'numeric', day: 'numeric', hour: 'numeric', minute: 'numeric' }).formatToParts(guess);
  const g = (t: string) => Number(parts.find((p) => p.type === t)?.value);
  const asIfUtc = Date.UTC(g('year'), g('month') - 1, g('day'), g('hour'), g('minute'));
  return guess - (asIfUtc - guess);
}

export function openSettingsAt(section: string): void {
  invoke('open_settings_cmd', { section }).catch(() => {});
}

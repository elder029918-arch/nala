import type { PetKind } from '../mascot/pets';
// Espejo en TypeScript de src-tauri/src/settings.rs (mismos nombres en camelCase y mismos valores).
import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import { writable } from 'svelte/store';

export type NotchSize = 'auto' | 'small' | 'medium' | 'large' | 'extraLarge';
export type Attach = 'joined' | 'floating';
export type OpenOn = 'hover' | 'click';
export type Ring = 'battery' | 'water' | 'tasks' | 'none';
export type WeekStart = 'monday' | 'sunday';

/** «Cuando oigas `heard`, entiende `meant`» (lo guarda el usuario al entrenar a Nala). */
export interface VoiceFix {
  heard: string;
  meant: string;
}

export interface MascotSettings {
  enabled: boolean;
  idleMinutes: number;
  greetOnStart: boolean;
  peekWhenAway: boolean;
  waveOnReturn: boolean;
  sleepWhenLongAway: boolean;
  batteryReactions: boolean;
  /** Reacciona a la voz, el chat, los archivos soltados y la música. */
  nalaReactions: boolean;
  /** La perrita acostada dentro del notch cerrado (se duerme cuando no usas el PC). */
  inNotch: boolean;
  /** Qué mascota vive en el notch. */
  kind: PetKind;
}

export interface PageEntry {
  id: string;
  enabled: boolean;
}

export type LyricsLeadMs = 0 | 300 | 600 | 1000;

export interface MusicSettings {
  enabled: boolean;
  lyrics: boolean;
  lyricsPill: boolean;
  lyricsLeadMs: LyricsLeadMs;
}

export interface HudSettings {
  volume: boolean;
  brightness: boolean;
  capsLock: boolean;
  keyboardLayout: boolean;
  battery: boolean;
  wifi: boolean;
  bluetooth: boolean;
}

export interface PomodoroSettings {
  focusMin: number;
  shortMin: number;
  longMin: number;
  sessionsPerRound: number;
}

export interface WaterSettings {
  enabled: boolean;
  goalMl: number;
  bottleMl: number;
  startHour: number;
  endHour: number;
}

export interface TodoSettings {
  reminderLeadMin: 5 | 10 | 15;
}

export interface CalendarSettings {
  icalUrl: string;
  weekStart: WeekStart;
  reminderMin: number;
}

export interface ShelfSettings {
  clearOnStart: boolean;
}

export interface ClipboardSettings {
  enabled: boolean;
  remember: boolean;
}

export interface AiSettings {
  provider: 'groq' | 'mock';
  model: string;
}

export interface Location {
  name: string;
  country: string;
  lat: number;
  lon: number;
  /** Zona horaria IANA. */
  timezone: string;
}

export type PrayerMethodId =
  | 'mwl' | 'isna' | 'ummAlQura' | 'egypt' | 'karachi' | 'kemenag' | 'jakim'
  | 'muis' | 'diyanet' | 'uoif' | 'tehran' | 'russia' | 'gulf';

export interface PrayerSettings {
  method: PrayerMethodId;
  asr: 'shafi' | 'hanafi';
  remind: 'atTime' | 'tenBefore' | 'off';
  sound: boolean;
  pauseMusic: boolean;
}

export type WidgetKind = 'battery' | 'water' | 'tasks' | 'week' | 'prayer' | 'focus' | 'clocks' | 'moon' | 'countdown' | 'sky';

export interface WidgetSettings {
  slots: [WidgetKind, WidgetKind];
  clocks: [string, string];
  countdown: {
    target: 'newYear' | 'christmas' | 'ramadan' | 'eidFitr' | 'eidAdha' | 'custom';
    date: string;
    label: string;
  };
}

/** Los Llama 3.x se apagaron en Groq el 16/08/2026. */
export const AI_MODELS = ['openai/gpt-oss-120b', 'openai/gpt-oss-20b'];

export interface Settings {
  version: number;
  userName: string;
  startWithWindows: boolean;
  autostartPrompted: boolean;
  notchSize: NotchSize;
  minimalNotch: boolean;
  attach: Attach;
  monitorId: string | null;
  hideInFullscreen: boolean;
  openOn: OpenOn;
  hideWhenIdle: boolean;
  animationSpeed: number;
  motionBlur: boolean;
  glass: boolean;
  glassTint: string;
  ring: Ring;
  mascot: MascotSettings;
  pages: PageEntry[];
  pageIcons: boolean;
  showClock: boolean;
  music: MusicSettings;
  hud: HudSettings;
  reminderSounds: boolean;
  pomodoro: PomodoroSettings;
  water: WaterSettings;
  todo: TodoSettings;
  calendar: CalendarSettings;
  shelf: ShelfSettings;
  clipboard: ClipboardSettings;
  ai: AiSettings;
  location: Location | null;
  weather: { unit: 'c' | 'f' };
  prayer: PrayerSettings;
  widgets: WidgetSettings;
  /** Última versión cuyas novedades se vieron (vacía = primera instalación). */
  lastSeenVersion: string;
  notifications: { enabled: boolean; preview: boolean };
  /** Hablar con Nala: atajo de mantener pulsado y "oye Nala" local. */
  voice: { enabled: boolean; shortcut: string; wakeWord: boolean; speak: boolean; words: string[]; fixes: VoiceFix[] };
  /** Control desde el móvil en la red local (apagado por defecto). */
  remote: { enabled: boolean; token: string; input: boolean; screen: boolean };
}

export const defaultMascotSettings: MascotSettings = {
  enabled: true,
  idleMinutes: 2,
  greetOnStart: true,
  peekWhenAway: true,
  waveOnReturn: true,
  sleepWhenLongAway: true,
  batteryReactions: true,
  nalaReactions: true,
  inNotch: true,
  kind: 'puppy',
};

export const defaultMusicSettings: MusicSettings = {
  enabled: true,
  lyrics: true,
  lyricsPill: true,
  lyricsLeadMs: 0,
};

export const defaultHudSettings: HudSettings = {
  volume: true,
  brightness: true,
  capsLock: true,
  keyboardLayout: true,
  battery: true,
  wifi: true,
  bluetooth: true,
};

export const defaultSettings: Settings = {
  version: 2,
  userName: 'Elder',
  startWithWindows: false,
  autostartPrompted: false,
  notchSize: 'medium',
  minimalNotch: true,
  attach: 'joined',
  monitorId: null,
  hideInFullscreen: true,
  openOn: 'hover',
  hideWhenIdle: false,
  animationSpeed: 1.0,
  motionBlur: false,
  glass: false,
  glassTint: '#1a1a2e',
  ring: 'battery',
  mascot: { ...defaultMascotSettings },
  pages: ['chat', 'music', 'pomodoro', 'todo', 'water', 'calendar', 'weather', 'widgets', 'prayer', 'shelf', 'home', 'today'].map(
    (id) => ({ id, enabled: id !== 'prayer' }),
  ),
  pageIcons: true,
  showClock: true,
  music: { ...defaultMusicSettings },
  hud: { ...defaultHudSettings },
  reminderSounds: true,
  pomodoro: { focusMin: 25, shortMin: 5, longMin: 15, sessionsPerRound: 4 },
  water: { enabled: true, goalMl: 2000, bottleMl: 500, startHour: 9, endHour: 21 },
  todo: { reminderLeadMin: 10 },
  calendar: { icalUrl: '', weekStart: 'monday', reminderMin: 10 },
  shelf: { clearOnStart: false },
  clipboard: { enabled: true, remember: false },
  ai: { provider: 'groq', model: 'openai/gpt-oss-120b' },
  location: null,
  weather: { unit: 'c' },
  prayer: { method: 'mwl', asr: 'shafi', remind: 'atTime', sound: true, pauseMusic: false },
  widgets: {
    slots: ['sky', 'battery'],
    clocks: ['America/New_York', 'Europe/Madrid'],
    countdown: { target: 'newYear', date: '', label: '' },
  },
  lastSeenVersion: '',
  notifications: { enabled: true, preview: true },
  voice: { enabled: true, shortcut: 'Ctrl+Space', wakeWord: true, speak: true, words: [], fixes: [] },
  remote: { enabled: false, token: '', input: false, screen: false },
};

/** Escala del notch; «auto» se ajusta al ancho de la pantalla (en píxeles lógicos). */
export function notchScale(size: NotchSize, screenWidth: number): number {
  if (size !== 'auto') return SIZE_SCALE[size];
  if (screenWidth < 1700) return 0.9;
  if (screenWidth < 2300) return 1;
  return 1.15;
}

export const SIZE_SCALE: Record<Exclude<NotchSize, 'auto'>, number> = {
  small: 1.0,
  medium: 1.15,
  large: 1.3,
  extraLarge: 1.5,
};

export function getSettings(): Promise<Settings> {
  return invoke<Settings>('get_settings');
}

export function saveSettings(s: Settings): Promise<Settings> {
  return invoke<Settings>('set_settings', { settings: s });
}

export function onSettings(cb: (s: Settings) => void): Promise<UnlistenFn> {
  return listen<Settings>('nala://settings', (e) => cb(e.payload));
}

/** Store de Svelte sincronizado con Rust. Llamar a `initSettingsStore()` una vez por ventana. */
export const settings = writable<Settings>(defaultSettings);

export async function initSettingsStore(): Promise<void> {
  settings.set(await getSettings());
  await onSettings((s) => settings.set(s));
}

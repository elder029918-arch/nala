// Espejo en TypeScript de src-tauri/src/settings.rs (mismos nombres en camelCase y mismos valores).
import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import { writable } from 'svelte/store';

export type NotchSize = 'small' | 'medium' | 'large' | 'extraLarge';
export type Attach = 'joined' | 'floating';
export type OpenOn = 'hover' | 'click';
export type Ring = 'battery' | 'none';

export interface MascotSettings {
  enabled: boolean;
  idleMinutes: number;
  greetOnStart: boolean;
  peekWhenAway: boolean;
  waveOnReturn: boolean;
  sleepWhenLongAway: boolean;
  batteryReactions: boolean;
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
}

export const defaultMascotSettings: MascotSettings = {
  enabled: true,
  idleMinutes: 2,
  greetOnStart: true,
  peekWhenAway: true,
  waveOnReturn: true,
  sleepWhenLongAway: true,
  batteryReactions: true,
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
  version: 1,
  userName: 'Elder',
  startWithWindows: false,
  autostartPrompted: false,
  notchSize: 'medium',
  minimalNotch: true,
  attach: 'joined',
  monitorId: null,
  hideInFullscreen: true,
  openOn: 'hover',
  animationSpeed: 1.0,
  motionBlur: false,
  glass: true,
  glassTint: '#1a1a2e',
  ring: 'battery',
  mascot: { ...defaultMascotSettings },
  pages: [
    { id: 'music', enabled: true },
    { id: 'home', enabled: true },
  ],
  pageIcons: true,
  showClock: true,
  music: { ...defaultMusicSettings },
  hud: { ...defaultHudSettings },
};

export const SIZE_SCALE: Record<NotchSize, number> = {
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

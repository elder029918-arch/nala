// Convierte los eventos de Rust (HUD, avisos, batería) en avisos del notch.
import { t } from '../lib/i18n/es';
import type { HudSettings } from '../lib/settings';
import { HUD_MS, ALERT_MS, type Toast } from './toasts';

export type HudEvent =
  | { kind: 'volume'; value: number; muted: boolean }
  | { kind: 'brightness'; value: number }
  | { kind: 'capsLock'; on: boolean }
  | { kind: 'keyboardLayout'; label: string };

export type AlertEvent =
  | { kind: 'wifiConnected'; name: string }
  | { kind: 'noInternet' }
  | { kind: 'internetBack' }
  | { kind: 'bluetoothAudio'; name: string };

export type BatteryEvent = 'Plugged' | 'Unplugged' | 'Full' | 'Low' | 'Critical';

export interface Mapped {
  toast: Toast;
  setting: keyof HudSettings;
}

const pct = (v: number) => String(Math.round(v * 100));

export function hudToast(ev: HudEvent, now: number): Mapped | null {
  const until = now + HUD_MS;
  switch (ev.kind) {
    case 'volume':
      return {
        setting: 'volume',
        toast: { kind: 'volume', icon: ev.muted ? '🔇' : '🔊', text: ev.muted ? t('hudMuted') : t('hudVolume', { value: pct(ev.value) }), value: ev.muted ? 0 : ev.value, until },
      };
    case 'brightness':
      return {
        setting: 'brightness',
        toast: { kind: 'brightness', icon: '☀️', text: t('hudBrightness', { value: String(ev.value) }), value: ev.value / 100, until },
      };
    case 'capsLock':
      return { setting: 'capsLock', toast: { kind: 'caps', icon: '⇪', text: t(ev.on ? 'hudCapsOn' : 'hudCapsOff'), until } };
    case 'keyboardLayout':
      return { setting: 'keyboardLayout', toast: { kind: 'layout', icon: '⌨️', text: t('hudLayout', { label: ev.label }), until } };
    default:
      return null;
  }
}

export function alertToast(ev: AlertEvent, now: number): Mapped | null {
  const until = now + ALERT_MS;
  switch (ev.kind) {
    case 'wifiConnected':
      return { setting: 'wifi', toast: { kind: 'net', icon: '📶', text: t('alertWifi', { name: ev.name }), until } };
    case 'noInternet':
      return { setting: 'wifi', toast: { kind: 'net', icon: '⚠️', text: t('alertNoInternet'), until } };
    case 'internetBack':
      return { setting: 'wifi', toast: { kind: 'net', icon: '📶', text: t('alertInternetBack'), until } };
    case 'bluetoothAudio':
      return { setting: 'bluetooth', toast: { kind: 'bluetooth', icon: '🎧', text: t('alertBluetooth', { name: ev.name }), until } };
    default:
      return null;
  }
}

/** El móvil empezó o dejó de ver la pantalla (privacidad: siempre se avisa). */
export function screenToast(on: boolean, now: number): Toast {
  return {
    kind: 'screen',
    icon: '📱',
    text: on ? 'Tu móvil está viendo la pantalla' : 'El móvil dejó de ver la pantalla',
    until: now + 4000,
  };
}

const BATTERY: Record<BatteryEvent, { icon: string; key: Parameters<typeof t>[0] }> = {
  Low: { icon: '🪫', key: 'alertBatteryLow' },
  Critical: { icon: '🪫', key: 'alertBatteryCritical' },
  Plugged: { icon: '🔌', key: 'alertPlugged' },
  Unplugged: { icon: '🔋', key: 'alertUnplugged' },
  Full: { icon: '🔋', key: 'alertFull' },
};

export function batteryToast(ev: BatteryEvent, now: number): Mapped | null {
  const b = BATTERY[ev];
  if (!b) return null;
  return { setting: 'battery', toast: { kind: 'battery', icon: b.icon, text: t(b.key), until: now + ALERT_MS } };
}

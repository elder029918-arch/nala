// Notificaciones de Windows: lista en memoria (nunca en disco), estado del permiso y píldora.
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { get, writable } from 'svelte/store';
import { settings } from '../../lib/settings';
import { pushNotif } from '../../notch/toastStore';
import { addNotif, notifLine, type Notif } from './model';

export type NotifyStatus = 'noIdentity' | 'pending' | 'denied' | 'ok' | 'unsupported';

export const notifs = writable<Notif[]>([]);
export const notifyStatus = writable<NotifyStatus>('noIdentity');

export const STATUS_TEXT: Record<NotifyStatus, string> = {
  noIdentity: 'Falta un paso único en este PC: ejecuta `npm run notify-setup` y vuelve a instalar Nala (ver README)',
  pending: 'Windows te pedirá permiso para que Nala lea tus notificaciones',
  denied: 'Windows no deja a Nala leer las notificaciones: actívalo en Configuración → Privacidad → Notificaciones',
  ok: 'Funcionando',
  unsupported: 'Este Windows no permite leer las notificaciones',
};

export async function refreshNotifyStatus(): Promise<NotifyStatus> {
  const s = await invoke<NotifyStatus>('notify_status').catch(() => 'unsupported' as const);
  notifyStatus.set(s);
  return s;
}

export function clearNotifs(): void {
  notifs.set([]);
}

export function openNotif(n: Notif): void {
  invoke('notify_open', { aumid: n.aumid }).catch(() => {});
}

/** Mientras Windows no dé permiso, se vuelve a preguntar cada 15 s (el permiso llega desde fuera). */
async function watchStatus(): Promise<void> {
  if ((await refreshNotifyStatus()) !== 'ok') setTimeout(watchStatus, 15_000);
}

export async function initNotifyStore(): Promise<void> {
  watchStatus();
  // Al apagar la vista previa, el texto se borra también de lo ya recibido.
  settings.subscribe((s) => {
    if (!s.notifications.preview) notifs.update((l) => (l.some((n) => n.body) ? l.map((n) => ({ ...n, body: '' })) : l));
  });
  await listen<Notif>('nala://notification', (e) => {
    const cfg = get(settings).notifications;
    if (!cfg.enabled) return;
    const n = cfg.preview ? e.payload : { ...e.payload, body: '' };
    notifs.update((l) => addNotif(l, n));
    const { who, text } = notifLine(n, cfg.preview);
    pushNotif(text ? `${who}: ${text}` : who, n.aumid);
  });
}

// Escucha los eventos de Rust y mantiene la cola de avisos del notch.
import { listen } from '@tauri-apps/api/event';
import { get, writable } from 'svelte/store';
import { settings } from '../lib/settings';
import { push, expire, type Toast } from './toasts';
import { hudToast, alertToast, batteryToast, screenToast, type Mapped, type HudEvent, type AlertEvent, type BatteryEvent } from './toastMap';

export const toasts = writable<Toast[]>([]);
let fullscreen = false;

/** Hay una app a pantalla completa (el notch está oculto). */
export const isFullscreen = () => fullscreen;
let timer: ReturnType<typeof setInterval> | undefined;

function add(m: Mapped | null): void {
  if (!m) return;
  const enabled = get(settings).hud[m.setting];
  toasts.update((q) => push(q, m.toast, { fullscreen, enabled }));
  ensureTimer();
}

function ensureTimer(): void {
  if (!timer) {
    timer = setInterval(() => {
      const q = expire(get(toasts), Date.now());
      toasts.set(q);
      if (!q.length) {
        clearInterval(timer);
        timer = undefined;
      }
    }, 200);
  }
}

/** Recordatorios (Pomodoro, tareas, agua, eventos): 6 s, uno por id. */
export function pushReminder(r: { id: string; icon: string; text: string }): void {
  toasts.update((q) => push(q, { kind: r.id, icon: r.icon, text: r.text, until: Date.now() + 6000 }, { fullscreen, enabled: true }));
  ensureTimer();
}

/** Notificación de Windows: 6 s; el clic abre la app (`aumid`). */
export function pushNotif(text: string, aumid: string): void {
  toasts.update((q) => push(q, { kind: 'notif', icon: '🔔', text, aumid, until: Date.now() + 6000 }, { fullscreen, enabled: true }));
  ensureTimer();
}

/** Empieza a escuchar. Llamar una vez en la ventana del notch. */
export async function initToasts(): Promise<void> {
  await listen<boolean>('nala://fullscreen', (e) => {
    fullscreen = e.payload;
    if (fullscreen) toasts.set([]);
  });
  await listen<HudEvent>('nala://hud', (e) => add(hudToast(e.payload, Date.now())));
  // Aviso de privacidad: sale aunque haya una app a pantalla completa y no se puede apagar.
  await listen<boolean>('nala://remote-screen', (e) => {
    toasts.update((q) => push(q, screenToast(e.payload, Date.now()), { fullscreen: false, enabled: true }));
    ensureTimer();
  });
  await listen<AlertEvent>('nala://alert', (e) => add(alertToast(e.payload, Date.now())));
  await listen<{ hasBattery: boolean; events: BatteryEvent[] }>('nala://battery', (e) => {
    if (!e.payload.hasBattery) return;
    for (const ev of e.payload.events) add(batteryToast(ev, Date.now()));
  });
}

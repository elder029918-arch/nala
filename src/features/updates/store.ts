// Actualizaciones (aviso en el notch) y "Novedades" tras actualizar.
import { invoke } from '@tauri-apps/api/core';
import { derived, get, writable } from 'svelte/store';
import { settings, saveSettings } from '../../lib/settings';
import { pushReminder } from '../../notch/toastStore';
import { shouldShowNews, initialLastSeen } from './model';

export interface UpdateInfo { version: string; notes: string }

export const appVersion = writable('');
export const updatesEnabled = writable(false);
export const update = writable<UpdateInfo | null>(null);

const FIRST_CHECK_MS = 30_000;
const EVERY_MS = 6 * 3_600_000;
/** "Después" no vuelve a avisar de esa versión en esta sesión. */
const dismissed = new Set<string>();

export async function checkUpdates(): Promise<UpdateInfo | null> {
  const u = await invoke<UpdateInfo | null>('updates_check');
  if (u && !dismissed.has(u.version)) {
    if (get(update)?.version !== u.version) pushReminder({ id: `update:${u.version}`, icon: '⬆️', text: `Nala ${u.version} está lista` });
    update.set(u);
  }
  return u;
}

export function dismissUpdate(): void {
  const u = get(update);
  if (u) dismissed.add(u.version);
  update.set(null);
}

/** Descarga, instala y reinicia; devuelve el error en texto si falla. */
export async function installUpdate(): Promise<string | null> {
  try {
    await invoke('updates_install');
    return null;
  } catch (e) {
    return String(e);
  }
}

export async function initUpdates(): Promise<void> {
  const st = await invoke<{ enabled: boolean; current: string }>('updates_status');
  appVersion.set(st.current);
  updatesEnabled.set(st.enabled);
  if (!st.enabled) return;
  const quiet = () => checkUpdates().catch(() => {}); // sin red: silencio
  setTimeout(quiet, FIRST_CHECK_MS);
  setInterval(quiet, EVERY_MS);
}

/** Tras cargar los ajustes: en la primera instalación se marca la versión como vista. */
export async function initNews(): Promise<void> {
  const v = get(appVersion) || (await invoke<{ current: string }>('updates_status')).current;
  appVersion.set(v);
  const s = get(settings);
  const init = initialLastSeen(s.lastSeenVersion, v, s.autostartPrompted);
  if (init !== null) settings.set(await saveSettings({ ...s, lastSeenVersion: init }));
}

export const showNews = derived([settings, appVersion], ([$s, $v]) => ($v ? shouldShowNews($s.lastSeenVersion, $v) : false));

export async function markNewsSeen(): Promise<void> {
  settings.set(await saveSettings({ ...get(settings), lastSeenVersion: get(appVersion) }));
}

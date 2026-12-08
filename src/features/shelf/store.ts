// Estantería guardada en %APPDATA%\Nala\data\shelf.json.
import { invoke } from '@tauri-apps/api/core';
import { get } from 'svelte/store';
import { persisted } from '../../lib/persisted';
import { settings } from '../../lib/settings';
import { addPaths, migrateShelf, type ShelfItem } from './model';

export const shelf = persisted<ShelfItem[]>('shelf', [], migrateShelf, (raw, v) => !Array.isArray(raw) || raw.length !== v.length);

type PathInfo = { exists: boolean; isDir: boolean };

export function pathInfo(paths: string[]): Promise<PathInfo[]> {
  return invoke<PathInfo[]>('path_info', { paths }).catch(() => paths.map(() => ({ exists: true, isDir: false })));
}

/** Añade lo soltado en el notch. */
export async function dropPaths(paths: string[]): Promise<void> {
  if (!paths.length) return;
  const info = await pathInfo(paths);
  const found = paths.map((path, i) => ({ path, ...info[i] })).filter((p) => p.exists);
  shelf.update((items) => addPaths(items, found, Date.now()));
}

/** "Vaciar al iniciar": se llama una vez al cargar el notch, con los ajustes ya leídos. */
export async function clearShelfIfWanted(): Promise<void> {
  await shelf.ready;
  if (get(settings).shelf.clearOnStart) shelf.set([]);
}

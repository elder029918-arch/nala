// Estantería: archivos y carpetas que dejas en el notch para usarlos luego.
export type ShelfItem = { path: string; name: string; isDir: boolean; addedAt: number };

const same = (a: string, b: string) => a.toLowerCase() === b.toLowerCase();

export function baseName(path: string): string {
  const parts = path.split(/[\\/]+/).filter(Boolean);
  return parts[parts.length - 1] ?? path;
}

/** Nuevos arriba; un path ya presente no se repite. */
export function addPaths(items: ShelfItem[], paths: { path: string; isDir: boolean }[], now: number): ShelfItem[] {
  const fresh: ShelfItem[] = [];
  for (const p of paths) {
    if (items.some((i) => same(i.path, p.path)) || fresh.some((i) => same(i.path, p.path))) continue;
    fresh.push({ path: p.path, name: baseName(p.path), isDir: p.isDir, addedAt: now });
  }
  return [...fresh.reverse(), ...items];
}

export function removeItem(items: ShelfItem[], path: string): ShelfItem[] {
  return items.filter((i) => !same(i.path, path));
}

export function migrateShelf(raw: unknown): ShelfItem[] {
  if (!Array.isArray(raw)) return [];
  return raw
    .filter((x): x is Record<string, unknown> => !!x && typeof x === 'object' && typeof (x as { path?: unknown }).path === 'string')
    .map((x) => ({
      path: x.path as string,
      name: typeof x.name === 'string' ? x.name : baseName(x.path as string),
      isDir: x.isDir === true,
      addedAt: typeof x.addedAt === 'number' ? x.addedAt : 0,
    }));
}

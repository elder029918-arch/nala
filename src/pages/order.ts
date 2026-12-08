// Orden y visibilidad de las páginas del notch según los ajustes.
import type { NalaPage } from './registry';
import type { PageEntry } from '../lib/settings';

/** Páginas activadas en el orden de `entries`; las registradas que falten se añaden al final. */
export function orderedPages(registered: NalaPage[], entries: PageEntry[]): NalaPage[] {
  const byId = new Map(registered.map((p) => [p.id, p]));
  const out: NalaPage[] = [];
  const seen = new Set<string>();
  for (const e of entries) {
    const p = byId.get(e.id);
    if (!p || seen.has(e.id)) continue;
    seen.add(e.id);
    if (e.enabled) out.push(p);
  }
  for (const p of registered) if (!seen.has(p.id)) out.push(p);
  return out;
}

/** Copia de `entries` con el elemento `from` movido a la posición `to`. */
export function moveEntry(entries: PageEntry[], from: number, to: number): PageEntry[] {
  const out = [...entries];
  const [item] = out.splice(from, 1);
  out.splice(to, 0, item);
  return out;
}

// Letras sincronizadas en formato LRC.

export interface LyricLine {
  timeMs: number;
  text: string;
}

const STAMP = /\[(\d{1,3}):(\d{1,2})(?:[.:](\d{1,3}))?\]/g;
const OFFSET = /^\[offset:\s*([+-]?\d+)\s*\]/im;

/** Líneas ordenadas por tiempo. `[offset:+N]` adelanta N ms (estándar LRC). */
export function parseLrc(text: string): LyricLine[] {
  const offset = Number(OFFSET.exec(text)?.[1] ?? 0);
  const out: LyricLine[] = [];
  for (const raw of text.split(/\r?\n/)) {
    const stamps = [...raw.matchAll(STAMP)];
    if (!stamps.length) continue;
    const lyric = raw.replace(STAMP, '').trim();
    for (const m of stamps) {
      const frac = m[3] ?? '0';
      const ms = Number(frac.padEnd(3, '0').slice(0, 3));
      const t = Number(m[1]) * 60_000 + Number(m[2]) * 1000 + ms - offset;
      out.push({ timeMs: Math.max(0, t), text: lyric });
    }
  }
  return out.sort((a, b) => a.timeMs - b.timeMs);
}

/** Índice de la línea que toca en `positionMs`, mostrándola `leadMs` antes; -1 si aún no empieza. */
export function lineAt(lines: LyricLine[], positionMs: number, leadMs: number): number {
  const t = positionMs + leadMs;
  let lo = 0;
  let hi = lines.length - 1;
  let found = -1;
  while (lo <= hi) {
    const mid = (lo + hi) >> 1;
    if (lines[mid].timeMs <= t) {
      found = mid;
      lo = mid + 1;
    } else hi = mid - 1;
  }
  return found;
}

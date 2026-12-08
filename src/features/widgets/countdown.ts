// Cuenta atrás a fechas fijas, islámicas (Umm al-Qura) o propias.
import { ymdInTz } from '../prayer/times';

export type CountdownTarget = 'newYear' | 'christmas' | 'ramadan' | 'eidFitr' | 'eidAdha' | 'custom';

export interface CountdownCfg {
  target: CountdownTarget;
  /** `YYYY-MM-DD` (solo para `custom`). */
  date: string;
  label: string;
}

export const COUNTDOWN_LABELS: Record<CountdownTarget, string> = {
  newYear: 'Año Nuevo',
  christmas: 'Navidad',
  ramadan: 'Ramadán',
  eidFitr: 'Eid al-Fitr',
  eidAdha: 'Eid al-Adha',
  custom: 'Mi fecha',
};

const DAY = 86_400_000;
const ymd = (ms: number) => new Date(ms).toISOString().slice(0, 10);
const utc = (s: string) => Date.UTC(+s.slice(0, 4), +s.slice(5, 7) - 1, +s.slice(8, 10));
const valid = (y: number, m: number, d: number) => {
  const t = new Date(Date.UTC(y, m - 1, d));
  return t.getUTCMonth() === m - 1 && t.getUTCDate() === d;
};

/** Próxima vez (desde `today`, incluido) que cae el mes/día dado; salta años sin 29-02. */
function nextYearly(today: number, m: number, d: number): number {
  const y0 = new Date(today).getUTCFullYear();
  for (let y = y0; y < y0 + 9; y++) {
    if (!valid(y, m, d)) continue;
    const t = Date.UTC(y, m - 1, d);
    if (t >= today) return t;
  }
  return today;
}

const islamic = new Intl.DateTimeFormat('en-u-ca-islamic-umalqura', { timeZone: 'UTC', month: 'numeric', day: 'numeric' });

function nextIslamic(today: number, month: number, day: number): number {
  for (let i = 0; i < 400; i++) {
    const t = today + i * DAY;
    const parts = islamic.formatToParts(t + DAY / 2);
    const m = Number(parts.find((p) => p.type === 'month')?.value);
    const d = Number(parts.find((p) => p.type === 'day')?.value);
    if (m === month && d === day) return t;
  }
  return today;
}

export function nextTarget(nowMs: number, cfg: CountdownCfg, tz: string): { date: string; days: number; label: string } {
  const today = utc(ymdInTz(nowMs, tz));
  let t: number;
  switch (cfg.target) {
    case 'christmas': t = nextYearly(today, 12, 25); break;
    case 'ramadan': t = nextIslamic(today, 9, 1); break;
    case 'eidFitr': t = nextIslamic(today, 10, 1); break;
    case 'eidAdha': t = nextIslamic(today, 12, 10); break;
    case 'custom': {
      const ok = /^\d{4}-\d{2}-\d{2}$/.test(cfg.date) && valid(+cfg.date.slice(0, 4), +cfg.date.slice(5, 7), +cfg.date.slice(8, 10));
      if (!ok) t = nextYearly(today, 1, 1);
      else if (utc(cfg.date) >= today) t = utc(cfg.date);
      else t = nextYearly(today, +cfg.date.slice(5, 7), +cfg.date.slice(8, 10));
      break;
    }
    default: t = nextYearly(today, 1, 1);
  }
  const label = cfg.target === 'custom' ? cfg.label.trim() || COUNTDOWN_LABELS.custom : COUNTDOWN_LABELS[cfg.target];
  return { date: ymd(t), days: Math.round((t - today) / DAY), label };
}

export function countdownText(days: number): string {
  if (days <= 0) return '¡Hoy!';
  if (days === 1) return 'Mañana';
  return `${days} días`;
}

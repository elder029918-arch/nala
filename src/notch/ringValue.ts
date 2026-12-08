// Qué muestra el anillo de estado junto al reloj.
import type { Ring } from '../lib/settings';

export interface RingCtx {
  hasBattery: boolean;
  percent: number | null;
  ac: boolean | null;
  waterMl: number;
  goalMl: number;
  done: number;
  total: number;
}

export interface RingShown {
  value: number;
  charging: boolean;
  /** Color fijo; null = el de batería (verde cargando, rojo bajo). */
  color: string | null;
}

export function ringValue(ring: Ring, c: RingCtx): RingShown | null {
  switch (ring) {
    case 'battery':
      return c.hasBattery ? { value: c.percent ?? 0, charging: c.ac === true, color: null } : null;
    case 'water':
      return { value: Math.min(100, Math.round((c.waterMl / c.goalMl) * 100)), charging: false, color: '#7cc8ff' };
    case 'tasks':
      return c.total > 0 ? { value: Math.round((c.done / c.total) * 100), charging: false, color: '#9ef0b0' } : null;
    default:
      return null;
  }
}

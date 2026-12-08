// Deslizar con dos dedos en el touchpad: los eventos `wheel` horizontales se agrupan en gestos y
// cada gesto pasa una sola página (la inercia sigue mandando eventos después de soltar los dedos).

export type SwipeState = { acc: number; lockedUntil: number; lastT: number };

const THRESHOLD = 60;
const QUIET_MS = 300;

export function initialSwipe(): SwipeState {
  return { acc: 0, lockedUntil: -Infinity, lastT: -Infinity };
}

/** `step` 1 = página siguiente (dedos hacia la izquierda, `dx` positivo), -1 = anterior. */
export function swipeStep(s: SwipeState, e: { dx: number; dy: number; t: number }): { state: SwipeState; step: -1 | 0 | 1 } {
  if (Math.abs(e.dy) >= Math.abs(e.dx)) return { state: s, step: 0 };
  if (e.t < s.lockedUntil) return { state: { acc: 0, lockedUntil: e.t + QUIET_MS, lastT: e.t }, step: 0 };
  const acc = e.t - s.lastT > QUIET_MS ? e.dx : s.acc + e.dx;
  if (Math.abs(acc) >= THRESHOLD) {
    return { state: { acc: 0, lockedUntil: e.t + QUIET_MS, lastT: e.t }, step: acc > 0 ? 1 : -1 };
  }
  return { state: { acc, lockedUntil: s.lockedUntil, lastT: e.t }, step: 0 };
}

/** Siguiente índice de página, sin dar la vuelta en los extremos. */
export function stepPage(index: number, count: number, step: -1 | 0 | 1): number {
  return Math.max(0, Math.min(count - 1, index + step));
}

// Informa a Rust del área clicable (unión de los elementos marcados) en px CSS.
import { invoke } from '@tauri-apps/api/core';

const tracked = new Set<Element>();
let last = '';

function report(): void {
  let x1 = Infinity, y1 = Infinity, x2 = -Infinity, y2 = -Infinity;
  for (const el of tracked) {
    const r = el.getBoundingClientRect();
    if (r.width === 0 || r.height === 0) continue;
    x1 = Math.min(x1, r.left); y1 = Math.min(y1, r.top);
    x2 = Math.max(x2, r.right); y2 = Math.max(y2, r.bottom);
  }
  const rect = x1 === Infinity ? { x: 0, y: 0, w: 0, h: 0 } : { x: x1, y: y1, w: x2 - x1, h: y2 - y1 };
  const key = `${Math.round(rect.x)},${Math.round(rect.y)},${Math.round(rect.w)},${Math.round(rect.h)}`;
  if (key === last) return;
  last = key;
  invoke('set_hit_rect', rect).catch(() => {});
}

const observer = typeof ResizeObserver !== 'undefined' ? new ResizeObserver(report) : null;

/** Acción de Svelte: `use:hitArea` añade el elemento al área clicable (`use:hitArea={false}` lo quita). */
export function hitArea(el: Element, enabled = true) {
  const set = (on: boolean) => {
    if (on) {
      tracked.add(el);
      observer?.observe(el);
    } else {
      tracked.delete(el);
      observer?.unobserve(el);
    }
    report();
  };
  set(enabled);
  return {
    update(on: boolean = true) {
      set(on);
    },
    destroy() {
      set(false);
    },
  };
}

/** Fuerza un nuevo cálculo (p. ej. tras una animación de posición). */
export const refreshHitArea = report;

// Cola de avisos y HUD del notch.

export interface Toast {
  kind: string;
  icon: string;
  text: string;
  /** 0..1 para la barra de volumen o brillo. */
  value?: number;
  /** Momento (ms) en que desaparece. */
  until: number;
}

const MAX_TOASTS = 3;
export const HUD_MS = 1500;
export const ALERT_MS = 3000;

/** Añade un aviso: el mismo tipo se reemplaza en su sitio; se descarta a pantalla completa o si está desactivado. */
export function push(queue: Toast[], t: Toast, ctx: { fullscreen: boolean; enabled: boolean }): Toast[] {
  if (ctx.fullscreen || !ctx.enabled) return queue;
  const i = queue.findIndex((q) => q.kind === t.kind);
  if (i >= 0) return queue.map((q, j) => (j === i ? t : q));
  return [...queue, t].slice(-MAX_TOASTS);
}

/** Quita los avisos vencidos. */
export function expire(queue: Toast[], now: number): Toast[] {
  return queue.filter((q) => q.until > now);
}

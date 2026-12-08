// Cola de avisos y HUD del notch.

export interface Toast {
  kind: string;
  icon: string;
  text: string;
  /** 0..1 para la barra de volumen o brillo. */
  value?: number;
  /** Momento (ms) en que desaparece. */
  until: number;
  /** Notificación de Windows: al hacer clic se abre esta app. */
  aumid?: string;
}

const MAX_TOASTS = 3;
export const HUD_MS = 1500;
export const ALERT_MS = 3000;

/** Añade un aviso al final (el que se ve): el mismo tipo reemplaza al anterior en vez de apilarse;
 *  se descarta a pantalla completa o si está desactivado. */
export function push(queue: Toast[], t: Toast, ctx: { fullscreen: boolean; enabled: boolean }): Toast[] {
  if (ctx.fullscreen || !ctx.enabled) return queue;
  return [...queue.filter((q) => q.kind !== t.kind), t].slice(-MAX_TOASTS);
}

/** Quita los avisos vencidos. */
export function expire(queue: Toast[], now: number): Toast[] {
  return queue.filter((q) => q.until > now);
}

// Selección del área para OCR, en píxeles físicos de pantalla.
export type Pt = { x: number; y: number };
export type RectPx = { x: number; y: number; w: number; h: number };

export const MIN_PX = 8;

/** Rectángulo físico (redondeado hacia fuera) a partir de dos puntos CSS de la ventana del monitor. */
export function selectionRect(a: Pt, b: Pt, dpr: number, origin: Pt): RectPx {
  const left = Math.floor(Math.min(a.x, b.x) * dpr);
  const top = Math.floor(Math.min(a.y, b.y) * dpr);
  const right = Math.ceil(Math.max(a.x, b.x) * dpr);
  const bottom = Math.ceil(Math.max(a.y, b.y) * dpr);
  return { x: origin.x + left, y: origin.y + top, w: right - left, h: bottom - top };
}

export function tooSmall(r: RectPx): boolean {
  return r.w < MIN_PX || r.h < MIN_PX;
}

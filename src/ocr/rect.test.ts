import { describe, it, expect } from 'vitest';
import { selectionRect, tooSmall } from './rect';

describe('rectángulo de selección OCR', () => {
  it('convierte CSS a físicos con escala y origen del monitor, sin importar la dirección del arrastre', () => {
    const r = selectionRect({ x: 110.3, y: 50 }, { x: 10, y: 20.5 }, 1.5, { x: 1920, y: 0 });
    expect(r).toEqual({ x: 1935, y: 30, w: 151, h: 45 });
  });
  it('menos de 8 px físicos es demasiado pequeño', () => {
    expect(tooSmall({ x: 0, y: 0, w: 7, h: 100 })).toBe(true);
    expect(tooSmall({ x: 0, y: 0, w: 8, h: 8 })).toBe(false);
  });
});

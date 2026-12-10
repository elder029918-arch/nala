import { describe, expect, it } from 'vitest';
import { notchHidden } from './hideState';

const base = { hideWhenIdle: true, open: false, mode: 'clock' as const, toast: false, ocr: false, mascotReacting: false, voice: false };

describe('notch oculto', () => {
  it('oculto solo si está vacío', () => {
    expect(notchHidden(base)).toBe(true);
    expect(notchHidden({ ...base, mode: 'minimal' })).toBe(true);
  });
  it('música, letra, toast, OCR, abierto o mascota lo muestran', () => {
    const cases: Partial<typeof base>[] = [{ mode: 'music' as never }, { mode: 'lyric' as never }, { toast: true }, { ocr: true }, { open: true }, { mascotReacting: true }];
    for (const o of cases) expect(notchHidden({ ...base, ...o }), JSON.stringify(o)).toBe(false);
  });
  it('el notch mínimo se esconde sin nada que enseñar, aunque no esté «ocultar cuando no lo uso»', () => {
    expect(notchHidden({ ...base, hideWhenIdle: false, mode: 'minimal' })).toBe(true);
    expect(notchHidden({ ...base, hideWhenIdle: false, mode: 'minimal', toast: true })).toBe(false);
    expect(notchHidden({ ...base, hideWhenIdle: false, mode: 'clock' })).toBe(false);
  });
  it('hablar con Nala muestra el notch', () => {
    expect(notchHidden({ ...base, voice: true })).toBe(false);
  });
  it('con la opción apagada nunca se oculta', () => {
    expect(notchHidden({ ...base, hideWhenIdle: false })).toBe(false);
  });
});

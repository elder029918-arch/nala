import { describe, expect, it } from 'vitest';
import { IDLE, STUCK_MS, voiceActive, voiceStep } from './model';

describe('voz en el notch', () => {
  it('listening muestra el nivel', () => {
    const v = voiceStep(IDLE, { state: 'listening', level: 0.4 }, 0);
    expect(v.state).toBe('listening');
    expect(v.level).toBe(0.4);
    expect(voiceActive(v, 0)).toBe(true);
  });
  it('thinking conserva el texto entendido', () => {
    const a = voiceStep(IDLE, { state: 'thinking', text: 'abre spotify' }, 0);
    const b = voiceStep(a, { state: 'thinking' }, 10);
    expect(b.text).toBe('abre spotify');
  });
  it('done guarda texto y resultado y caduca a los 4 s', () => {
    const v = voiceStep(IDLE, { state: 'done', text: 'pausa', result: 'Pausado' }, 1000);
    expect(v.text).toBe('pausa');
    expect(v.result).toBe('Pausado');
    expect(voiceActive(v, 4999)).toBe(true);
    expect(voiceActive(v, 5000)).toBe(false);
  });
  it('error también caduca y idle limpia', () => {
    const e = voiceStep(IDLE, { state: 'error', result: 'No te entendí' }, 0);
    expect(voiceActive(e, 3999)).toBe(true);
    expect(voiceActive(e, 4000)).toBe(false);
    expect(voiceStep(e, { state: 'idle' }, 1)).toEqual(IDLE);
  });
  it('si dejan de llegar eventos, escuchando/pensando caduca a los 45 s', () => {
    const l = voiceStep(IDLE, { state: 'listening', level: 0.1 }, 1000);
    expect(voiceActive(l, 1000 + STUCK_MS - 1)).toBe(true);
    expect(voiceActive(l, 1000 + STUCK_MS)).toBe(false);
    const t = voiceStep(IDLE, { state: 'thinking' }, 0);
    expect(voiceActive(t, STUCK_MS)).toBe(false);
  });
});

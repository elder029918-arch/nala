import { describe, expect, it } from 'vitest';
import { initialSwipe, swipeStep, stepPage } from './swipe';

function run(events: { dx: number; dy: number; t: number }[]): number[] {
  let s = initialSwipe();
  const steps: number[] = [];
  for (const e of events) {
    const r = swipeStep(s, e);
    s = r.state;
    if (r.step !== 0) steps.push(r.step);
  }
  return steps;
}
const gesture = (dx: number, from: number, n: number, dy = 1) =>
  Array.from({ length: n }, (_, i) => ({ dx, dy, t: from + i * 16 }));

describe('gesto del touchpad', () => {
  it('un gesto largo con inercia da un solo paso', () => {
    expect(run(gesture(15, 0, 40))).toEqual([1]);
  });
  it('tras 300 ms de calma se puede volver a pasar', () => {
    expect(run([...gesture(20, 0, 10), ...gesture(20, 160 + 400, 10)])).toEqual([1, 1]);
  });
  it('el desplazamiento vertical no cambia de página', () => {
    expect(run(gesture(5, 0, 30, 40))).toEqual([]);
  });
  it('hacia la izquierda es -1', () => {
    expect(run(gesture(-20, 0, 5))).toEqual([-1]);
  });
  it('movimientos pequeños sueltos no suman entre gestos', () => {
    expect(run([{ dx: 40, dy: 0, t: 0 }, { dx: 40, dy: 0, t: 500 }])).toEqual([]);
  });
});

describe('stepPage', () => {
  it('no da la vuelta', () => {
    expect(stepPage(0, 4, -1)).toBe(0);
    expect(stepPage(3, 4, 1)).toBe(3);
    expect(stepPage(1, 4, 1)).toBe(2);
    expect(stepPage(2, 4, 0)).toBe(2);
  });
});

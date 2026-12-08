import { describe, expect, it } from 'vitest';
import { moonPhase } from './moon';
import { countdownText, nextTarget } from './countdown';
import { skyPhase } from './sky';
import { weatherInfo } from '../weather/codes';

const at = (y: number, m: number, d: number) => Date.UTC(y, m - 1, d, 12);
const cd = (target: string, date = '', label = '') => ({ target, date, label }) as never;

describe('fase lunar', () => {
  it('reconoce luna nueva y llena', () => {
    expect(moonPhase(Date.UTC(2024, 3, 8, 18, 21)).name).toBe('Luna nueva');
    expect(moonPhase(Date.UTC(2024, 3, 23, 23, 49)).name).toBe('Luna llena');
    const f = moonPhase(Date.UTC(2024, 3, 15)).fraction;
    expect(f).toBeGreaterThan(0);
    expect(f).toBeLessThan(1);
  });
});

describe('cuenta atrás', () => {
  const tz = 'UTC';
  it('fechas islámicas con Umm al-Qura', () => {
    expect(nextTarget(at(2025, 1, 15), cd('ramadan'), tz).date).toBe('2025-03-01');
    expect(nextTarget(at(2025, 1, 15), cd('eidFitr'), tz).date).toBe('2025-03-30');
    expect(nextTarget(at(2025, 1, 15), cd('eidAdha'), tz).date).toBe('2025-06-06');
  });
  it('Navidad pasada salta al año siguiente', () => {
    const r = nextTarget(at(2025, 12, 26), cd('christmas'), tz);
    expect(r.date).toBe('2026-12-25');
    expect(r.label).toBe('Navidad');
  });
  it('Año Nuevo el 31 de diciembre es mañana y el día objetivo es hoy', () => {
    expect(countdownText(nextTarget(at(2025, 12, 31), cd('newYear'), tz).days)).toBe('Mañana');
    expect(countdownText(nextTarget(at(2025, 12, 25), cd('christmas'), tz).days)).toBe('¡Hoy!');
    expect(countdownText(10)).toBe('10 días');
  });
  it('fecha propia: futura tal cual, pasada se repite cada año y el 29 de febrero espera al bisiesto', () => {
    expect(nextTarget(at(2025, 3, 1), cd('custom', '2025-08-10', 'Viaje'), tz)).toMatchObject({ date: '2025-08-10', label: 'Viaje' });
    expect(nextTarget(at(2025, 9, 1), cd('custom', '2020-08-10', ''), tz)).toMatchObject({ date: '2026-08-10', label: 'Mi fecha' });
    expect(nextTarget(at(2025, 3, 1), cd('custom', '2024-02-29', 'Cumple'), tz).date).toBe('2028-02-29');
  });
  it('usa el día civil de la zona horaria', () => {
    // 23:30 UTC del 24-12 ya es 25-12 en Madrid.
    expect(nextTarget(Date.UTC(2025, 11, 24, 23, 30), cd('christmas'), 'Europe/Madrid').days).toBe(0);
  });
});

describe('cielo', () => {
  const rise = Date.UTC(2025, 5, 1, 6);
  const set = Date.UTC(2025, 5, 1, 20);
  it('alba, día, ocaso y noche', () => {
    expect(skyPhase(rise - 20 * 60_000, rise, set)).toBe('dawn');
    expect(skyPhase(Date.UTC(2025, 5, 1, 13), rise, set)).toBe('day');
    expect(skyPhase(set + 10 * 60_000, rise, set)).toBe('dusk');
    expect(skyPhase(Date.UTC(2025, 5, 1, 23), rise, set)).toBe('night');
  });
});

describe('códigos del clima', () => {
  it('texto e icono', () => {
    expect(weatherInfo(0, true)).toEqual({ text: 'Despejado', icon: '☀️' });
    expect(weatherInfo(0, false)).toEqual({ text: 'Despejado', icon: '🌙' });
    expect(weatherInfo(95, true).text).toBe('Tormenta');
    expect(weatherInfo(63, true).text).toBe('Lluvia');
    expect(weatherInfo(1234, true).text).toBe('—');
  });
});

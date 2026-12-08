import { describe, expect, it } from 'vitest';
import { compareVersions, shouldShowNews, initialLastSeen, notchCard } from './model';
import { CHANGELOG, newsFor } from '../../lib/changelog';
import pkg from '../../../package.json';

describe('versiones', () => {
  it('compara semver numéricamente', () => {
    expect(compareVersions('0.10.0', '0.9.9')).toBe(1);
    expect(compareVersions('0.7.0', '0.7.0')).toBe(0);
    expect(compareVersions('x', '0.1.0')).toBe(-1);
    expect(compareVersions('0.6.0', '0.7.0')).toBe(-1);
  });
});

describe('novedades', () => {
  it('solo tras actualizar, nunca en la primera instalación ni al bajar de versión', () => {
    expect(shouldShowNews('', '0.7.0')).toBe(false);
    expect(shouldShowNews('0.6.0', '0.7.0')).toBe(true);
    expect(shouldShowNews('0.7.0', '0.7.0')).toBe(false);
    expect(shouldShowNews('0.9.0', '0.7.0')).toBe(false);
  });
  it('cada versión tiene entre 3 y 5 puntos', () => {
    for (const v of ['0.1.0', '0.2.0', '0.3.0', '0.4.0', '0.5.0', '0.6.0', '0.7.0']) {
      expect(CHANGELOG[v]?.length ?? 0, v).toBeGreaterThanOrEqual(3);
      expect(CHANGELOG[v].length, v).toBeLessThanOrEqual(5);
    }
    expect(newsFor('0.7.0').length).toBeGreaterThanOrEqual(3);
    expect(newsFor('9.9.9')).toEqual([]);
  });
});

describe('initialLastSeen', () => {
  it('primera instalación: marca la versión actual como vista', () => {
    expect(initialLastSeen('', '0.7.0', false)).toBe('0.7.0');
  });
  it('instalación de 0.6.0 (sin el campo): cuenta como 0.6.0 para enseñar Novedades', () => {
    expect(initialLastSeen('', '0.7.0', true)).toBe('0.6.0');
  });
  it('con valor guardado no cambia nada', () => {
    expect(initialLastSeen('0.7.0', '0.8.0', true)).toBeNull();
  });
});

describe('notchCard', () => {
  const base = { update: true, news: true, typing: false, pageId: 'home' };
  it('solo en Inicio y sin escribir', () => {
    expect(notchCard(base)).toBe('update');
    expect(notchCard({ ...base, update: false })).toBe('news');
    expect(notchCard({ ...base, pageId: 'chat' })).toBeNull();
    expect(notchCard({ ...base, typing: true })).toBeNull();
    expect(notchCard({ ...base, update: false, news: false })).toBeNull();
  });
});

it('las Novedades incluyen la versión de package.json', () => {
  expect(CHANGELOG[pkg.version], pkg.version).toBeDefined();
});

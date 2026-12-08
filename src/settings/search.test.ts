import { describe, expect, it } from 'vitest';
import { filterSections, normalize } from './search';

const list = [
  { id: 'notify', label: 'Notificaciones', keywords: ['vista previa'] },
  { id: 'notch', label: 'Pantalla', keywords: ['ocultar', 'vidrio'] },
];

describe('buscador de Ajustes', () => {
  it('ignora tildes y mayúsculas', () => {
    expect(filterSections(list, 'NOTIFICACIÓN').map((s) => s.id)).toEqual(['notify']);
    expect(normalize('Pregúntale')).toBe('preguntale');
  });
  it('busca en los ajustes de cada sección', () => {
    expect(filterSections(list, 'vídrio').map((s) => s.id)).toEqual(['notch']);
  });
  it('vacío devuelve todas', () => {
    expect(filterSections(list, '  ')).toHaveLength(2);
  });
  it('sin coincidencias devuelve []', () => {
    expect(filterSections(list, 'xyz')).toEqual([]);
  });
});

it('rowLabels saca las etiquetas de las filas', async () => {
  const { rowLabels } = await import('./search');
  expect(rowLabels('<Row label="Tamaño">x</Row>\n<Row label="Ocultar el notch" hint="h">')).toEqual(['Tamaño', 'Ocultar el notch']);
});

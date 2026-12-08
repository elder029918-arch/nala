import { describe, it, expect } from 'vitest';
import { addPaths, removeItem, migrateShelf, baseName } from './model';

describe('estantería', () => {
  it('añade arriba y no duplica el mismo path sin importar mayúsculas', () => {
    let items = addPaths([], [{ path: 'C:\\a.txt', isDir: false }], 1);
    items = addPaths(items, [{ path: 'C:\\b.pdf', isDir: false }, { path: 'c:\\A.txt', isDir: false }], 2);
    expect(items.map((i) => i.path)).toEqual(['C:\\b.pdf', 'C:\\a.txt']);
    expect(items[0]).toEqual({ path: 'C:\\b.pdf', name: 'b.pdf', isDir: false, addedAt: 2 });
  });
  it('baseName de archivos y carpetas con barra final', () => {
    expect(baseName('C:\\x\\y.pdf')).toBe('y.pdf');
    expect(baseName('C:\\x\\carpeta\\')).toBe('carpeta');
    expect(baseName('D:/fotos/z.png')).toBe('z.png');
  });
  it('quita por path', () => {
    const items = addPaths([], [{ path: 'C:\\a', isDir: true }], 1);
    expect(removeItem(items, 'c:\\A')).toEqual([]);
  });
  it('migrate descarta entradas sin path', () => {
    expect(migrateShelf([{ path: 'C:\\a.txt', name: 'a.txt', isDir: false, addedAt: 1 }, { name: 'x' }, 3])).toHaveLength(1);
    expect(migrateShelf(null)).toEqual([]);
  });
});

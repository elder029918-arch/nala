import { expect, test } from 'vitest';
import { PETS, petKind } from './pets';

test('hay cuatro mascotas y la perrita es la primera', () => {
  expect(PETS.map((p) => p.kind)).toEqual(['puppy', 'cat', 'parrot', 'robot']);
  expect(PETS.every((p) => p.label.length > 0)).toBe(true);
});

test('una mascota desconocida o vacía vuelve a ser la perrita', () => {
  expect(petKind('cat')).toBe('cat');
  expect(petKind('robot')).toBe('robot');
  expect(petKind('dragón')).toBe('puppy');
  expect(petKind(undefined)).toBe('puppy');
});

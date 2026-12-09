import { fixFrom, addFix, TRAIN_PHRASES } from './voiceTrain';

test('guarda solo el tramo que Nala oyó mal', () => {
  expect(fixFrom('Abre es pote fai', 'abre Spotify')).toEqual({ heard: 'es pote fai', meant: 'Spotify' });
  expect(fixFrom('ponme música de dio medes', 'ponme música de Diomedes')).toEqual({ heard: 'dio medes', meant: 'Diomedes' });
});

test('sin diferencias (ni de tildes o mayúsculas) no hay corrección', () => {
  expect(fixFrom('Súbele al volumen.', 'subele al volumen')).toBeNull();
  expect(fixFrom('', 'abre Spotify')).toBeNull();
});

test('si casi todo difiere, guarda la frase entera', () => {
  expect(fixFrom('a ver', 'pásala')).toEqual({ heard: 'a ver', meant: 'pásala' });
});

test('addFix reemplaza la del mismo oído y respeta el tope', () => {
  const a = addFix([{ heard: 'guasa', meant: 'WhatsApp' }], { heard: 'Guasa', meant: 'Wasa' });
  expect(a).toEqual([{ heard: 'Guasa', meant: 'Wasa' }]);
  const many = Array.from({ length: 100 }, (_, i) => ({ heard: `h${i}`, meant: 'm' }));
  const b = addFix(many, { heard: 'nuevo', meant: 'x' });
  expect(b).toHaveLength(100);
  expect(b[b.length - 1].heard).toBe('nuevo');
});

test('hay frases para entrenar', () => {
  expect(TRAIN_PHRASES.length).toBeGreaterThanOrEqual(10);
});

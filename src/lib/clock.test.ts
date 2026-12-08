import { formatTime, formatDate } from './clock';

test('hora en 24 h y fecha larga en español con mayúscula inicial', () => {
  const d = new Date(2026, 11, 7, 9, 5);
  expect(formatTime(d)).toBe('09:05');
  expect(formatDate(d)).toBe('Lunes, 7 de diciembre de 2026');
});

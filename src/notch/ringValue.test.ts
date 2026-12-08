import { ringValue } from './ringValue';

const ctx = { hasBattery: true, percent: 55, ac: false, waterMl: 500, goalMl: 2000, done: 1, total: 4 };

test('anillo de batería, agua, tareas o ninguno', () => {
  expect(ringValue('battery', ctx)).toEqual({ value: 55, charging: false, color: null });
  expect(ringValue('water', ctx)).toEqual({ value: 25, charging: false, color: '#7cc8ff' });
  expect(ringValue('tasks', ctx)).toEqual({ value: 25, charging: false, color: '#9ef0b0' });
  expect(ringValue('none', ctx)).toBeNull();
});

test('sin batería o sin tareas no hay anillo', () => {
  expect(ringValue('battery', { ...ctx, hasBattery: false })).toBeNull();
  expect(ringValue('tasks', { ...ctx, total: 0 })).toBeNull();
});

test('el agua se limita al 100 %', () => {
  expect(ringValue('water', { ...ctx, waterMl: 5000 })!.value).toBe(100);
});

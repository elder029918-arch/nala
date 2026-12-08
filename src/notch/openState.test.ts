import { nextOpen } from './openState';

test('hover abre con enter y cierra con leave', () => {
  expect(nextOpen(false, 'enter', 'hover')).toBe(true);
  expect(nextOpen(true, 'leave', 'hover')).toBe(false);
});

test('en modo click, enter no abre y click alterna', () => {
  expect(nextOpen(false, 'enter', 'click')).toBe(false);
  expect(nextOpen(false, 'click', 'click')).toBe(true);
  expect(nextOpen(true, 'click', 'click')).toBe(false);
});

test('leave en modo click cierra', () => {
  expect(nextOpen(true, 'leave', 'click')).toBe(false);
});

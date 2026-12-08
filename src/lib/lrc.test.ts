import { parseLrc, lineAt } from './lrc';

test('parses_two_and_three_digit_fractions', () => {
  const l = parseLrc('[00:01.50]uno\n[01:02.345]dos');
  expect(l).toEqual([
    { timeMs: 1500, text: 'uno' },
    { timeMs: 62345, text: 'dos' },
  ]);
});

test('multiple_stamps_per_line_sorted', () => {
  const l = parseLrc('[00:10.00][00:02.00]coro\n[00:05.00]verso');
  expect(l.map((x) => [x.timeMs, x.text])).toEqual([
    [2000, 'coro'],
    [5000, 'verso'],
    [10000, 'coro'],
  ]);
});

test('metadata_ignored_and_offset_applied', () => {
  const l = parseLrc('[ar:Alguien]\n[offset:+500]\n[00:02.00]hola');
  expect(l).toEqual([{ timeMs: 1500, text: 'hola' }]);
});

test('line_at_respects_lead', () => {
  const l = parseLrc('[00:01.00]a\n[00:05.00]b');
  expect(lineAt(l, 4500, 0)).toBe(0);
  expect(lineAt(l, 4500, 600)).toBe(1);
});

test('line_at_before_first_is_minus_one', () => {
  const l = parseLrc('[00:01.00]a');
  expect(lineAt(l, 500, 0)).toBe(-1);
  expect(lineAt([], 500, 0)).toBe(-1);
});

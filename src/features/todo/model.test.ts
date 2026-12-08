import { add, edit, toggle, remove, doneToday, todayList, type Todo } from './model';

const day = (h: number, d = 8) => new Date(2026, 11, d, h, 0).getTime();

test('add_trims_and_ignores_empty', () => {
  let l: Todo[] = [];
  l = add(l, '   ');
  expect(l).toHaveLength(0);
  l = add(l, '  Comprar pan ', day(9), day(10));
  expect(l).toHaveLength(1);
  expect(l[0]).toMatchObject({ text: 'Comprar pan', done: false, start: day(9), end: day(10) });
  expect(add(l, 'otra')[1].id).not.toBe(l[0].id);
});

test('toggle_sets_done_at', () => {
  let l = add([], 'a');
  l = toggle(l, l[0].id, day(11));
  expect(l[0]).toMatchObject({ done: true, doneAt: day(11) });
  l = toggle(l, l[0].id, day(12));
  expect(l[0]).toMatchObject({ done: false, doneAt: null });
});

test('edit_changes_text_and_times', () => {
  let l = add([], 'a');
  l = edit(l, l[0].id, { text: ' b ', start: day(14), end: null });
  expect(l[0]).toMatchObject({ text: 'b', start: day(14), end: null });
  expect(edit(l, l[0].id, { text: '  ' })[0].text).toBe('b');
});

test('remove_deletes', () => {
  const l = add(add([], 'a'), 'b');
  expect(remove(l, l[0].id).map((x) => x.text)).toEqual(['b']);
});

test('done_today_counts_only_today', () => {
  let l = add(add(add([], 'a'), 'b'), 'c');
  l = toggle(l, l[0].id, day(9));
  l = toggle(l, l[1].id, day(9, 7));
  expect(doneToday(l, day(20))).toBe(1);
});

test('done_today_resets_at_midnight', () => {
  let l = add([], 'a');
  l = toggle(l, l[0].id, day(23));
  expect(doneToday(l, day(23))).toBe(1);
  expect(doneToday(l, day(0, 9))).toBe(0);
});

test('today_list_orders_pending_first', () => {
  let l = add([], 'hecha');
  l = add(l, 'mañana', day(9, 9));
  l = add(l, 'sin hora');
  l = add(l, 'tarde', day(18));
  l = add(l, 'temprano', day(8));
  l = toggle(l, l[0].id, day(7));
  expect(todayList(l, day(12)).map((x) => x.text)).toEqual(['temprano', 'tarde', 'sin hora', 'hecha']);
});

test('done_yesterday_hidden_from_today_list', () => {
  let l = add([], 'vieja');
  l = toggle(l, l[0].id, day(9, 7));
  expect(todayList(l, day(12))).toHaveLength(0);
});

test('unfinished_task_from_yesterday_stays_in_today_list', () => {
  let l = add([], 'Llamar al banco', day(15, 7), day(16, 7));
  l = add(l, 'mañana', day(9, 9));
  expect(todayList(l, day(12)).map((x) => x.text)).toEqual(['Llamar al banco']);
});

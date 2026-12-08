import { push, expire, type Toast } from './toasts';

const t = (kind: string, text = kind, until = 1000): Toast => ({ kind, icon: '', text, until });
const on = { fullscreen: false, enabled: true };

test('same_kind_replaced_not_stacked', () => {
  let q = push([], t('volume', '10'), on);
  q = push(q, t('volume', '20', 2000), on);
  expect(q.map((x) => x.text)).toEqual(['20']);
  expect(q[0].until).toBe(2000);
});

test('replaced_toast_moves_to_front_of_display', () => {
  let q = push([], t('volume', '10'), on);
  q = push(q, t('caps'), on);
  q = push(q, t('volume', '20'), on);
  // El notch muestra el último: el volumen actualizado no queda oculto tras Bloq Mayús.
  expect(q.map((x) => x.text)).toEqual(['caps', '20']);
});

test('dropped_in_fullscreen', () => {
  expect(push([], t('volume'), { fullscreen: true, enabled: true })).toEqual([]);
});

test('disabled_kind_dropped', () => {
  expect(push([], t('volume'), { fullscreen: false, enabled: false })).toEqual([]);
});

test('expire_removes_old', () => {
  const q = [t('a', 'a', 500), t('b', 'b', 1500)];
  expect(expire(q, 1000).map((x) => x.kind)).toEqual(['b']);
});

test('max_three', () => {
  let q: Toast[] = [];
  for (const k of ['a', 'b', 'c', 'd']) q = push(q, t(k), on);
  expect(q.map((x) => x.kind)).toEqual(['b', 'c', 'd']);
});

import { orderedPages, moveEntry } from './order';
import type { NalaPage } from './registry';

const pg = (id: string) => ({ id, title: id, icon: '', component: {} }) as unknown as NalaPage;
const ids = (ps: NalaPage[]) => ps.map((p) => p.id);

test('disabled_pages_hidden', () => {
  const out = orderedPages([pg('a'), pg('b')], [{ id: 'a', enabled: false }, { id: 'b', enabled: true }]);
  expect(ids(out)).toEqual(['b']);
});

test('order_follows_entries', () => {
  const out = orderedPages([pg('a'), pg('b')], [{ id: 'b', enabled: true }, { id: 'a', enabled: true }]);
  expect(ids(out)).toEqual(['b', 'a']);
});

test('unknown_ids_ignored', () => {
  const out = orderedPages([pg('a')], [{ id: 'zzz', enabled: true }, { id: 'a', enabled: true }]);
  expect(ids(out)).toEqual(['a']);
});

test('missing_registered_appended', () => {
  const out = orderedPages([pg('a'), pg('b'), pg('c')], [{ id: 'b', enabled: true }]);
  expect(ids(out)).toEqual(['b', 'a', 'c']);
});

test('move_entry_reorders', () => {
  const e = ['a', 'b', 'c'].map((id) => ({ id, enabled: true }));
  expect(moveEntry(e, 0, 2).map((x) => x.id)).toEqual(['b', 'c', 'a']);
  expect(moveEntry(e, 2, 0).map((x) => x.id)).toEqual(['c', 'a', 'b']);
  expect(e.map((x) => x.id)).toEqual(['a', 'b', 'c']);
});

test('oración apagada por defecto no se muestra', async () => {
  const { defaultSettings } = await import('../lib/settings');
  const all = defaultSettings.pages.map((p) => pg(p.id));
  const out = ids(orderedPages(all, defaultSettings.pages));
  expect(out).not.toContain('prayer');
  expect(out).toContain('weather');
  expect(out).toContain('widgets');
});

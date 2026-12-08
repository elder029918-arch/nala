import { vi } from 'vitest';
import { get } from 'svelte/store';

const { invoke } = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock('@tauri-apps/api/core', () => ({ invoke }));

import { persisted } from './persisted';

beforeEach(() => {
  invoke.mockReset();
  vi.useFakeTimers();
});
afterEach(() => vi.useRealTimers());

test('loads_initial_then_saved_value', async () => {
  invoke.mockResolvedValueOnce({ n: 5 });
  const s = persisted('todos', { n: 0 });
  expect(get(s)).toEqual({ n: 0 });
  await s.ready;
  expect(get(s)).toEqual({ n: 5 });
  expect(invoke).toHaveBeenCalledWith('load_data', { name: 'todos' });
});

test('debounces_saves', async () => {
  invoke.mockResolvedValue(null);
  const s = persisted('water', { n: 0 });
  await s.ready;
  s.set({ n: 1 });
  s.set({ n: 2 });
  s.update((v) => ({ n: v.n + 1 }));
  expect(invoke).toHaveBeenCalledTimes(1);
  await vi.advanceTimersByTimeAsync(600);
  expect(invoke).toHaveBeenCalledTimes(2);
  expect(invoke).toHaveBeenLastCalledWith('save_data', { name: 'water', value: { n: 3 } });
});

test('migrate_handles_garbage', async () => {
  invoke.mockResolvedValueOnce('basura');
  const s = persisted('pomodoro', { n: 0 }, (raw) =>
    raw && typeof raw === 'object' && 'n' in raw ? (raw as { n: number }) : { n: -1 },
  );
  await s.ready;
  expect(get(s)).toEqual({ n: -1 });
});

test('null_keeps_initial', async () => {
  invoke.mockResolvedValueOnce(null);
  const s = persisted('calendar', { n: 7 });
  await s.ready;
  expect(get(s)).toEqual({ n: 7 });
});

test('wrong_shape_from_other_version_is_backed_up_before_any_save', async () => {
  invoke.mockImplementation(async (cmd: string) => (cmd === 'load_data' ? { otra: 'versión' } : null));
  const s = persisted('pomodoro', { n: 0 }, (raw) =>
    raw && typeof raw === 'object' && 'n' in raw ? (raw as { n: number }) : { n: 0 },
  );
  await s.ready;
  expect(invoke).toHaveBeenCalledWith('backup_data', { name: 'pomodoro' });
});

test('valid_data_is_not_backed_up', async () => {
  invoke.mockImplementation(async (cmd: string) => (cmd === 'load_data' ? { n: 4 } : null));
  const s = persisted('pomodoro', { n: 0 }, (raw) => raw as { n: number });
  await s.ready;
  expect(invoke).not.toHaveBeenCalledWith('backup_data', expect.anything());
});

test('custom_lossy_check_backs_up_dropped_items', async () => {
  invoke.mockImplementation(async (cmd: string) => (cmd === 'load_data' ? [1, 'x', 2] : null));
  const s = persisted<number[]>(
    'todos',
    [],
    (raw) => (raw as unknown[]).filter((x): x is number => typeof x === 'number'),
    (raw, value) => Array.isArray(raw) && raw.length !== value.length,
  );
  await s.ready;
  expect(get(s)).toEqual([1, 2]);
  expect(invoke).toHaveBeenCalledWith('backup_data', { name: 'todos' });
});

test('load_error_never_overwrites_the_file', async () => {
  invoke.mockImplementation(async (cmd: string) => {
    if (cmd === 'load_data') throw new Error('bloqueado');
    return null;
  });
  const s = persisted('water', { n: 0 });
  await s.ready;
  s.set({ n: 1 });
  await vi.advanceTimersByTimeAsync(600);
  expect(invoke).not.toHaveBeenCalledWith('save_data', expect.anything());
});

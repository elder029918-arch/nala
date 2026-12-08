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

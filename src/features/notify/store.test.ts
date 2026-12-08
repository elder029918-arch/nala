import { afterEach, describe, expect, it, vi } from 'vitest';
import { get } from 'svelte/store';

const { invoke } = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock('@tauri-apps/api/core', () => ({ invoke }));
vi.mock('@tauri-apps/api/event', () => ({ listen: vi.fn(async () => () => {}), emit: vi.fn() }));

describe('estado de las notificaciones', () => {
  afterEach(() => vi.useRealTimers());

  it('vuelve a comprobar el permiso hasta que está concedido', async () => {
    vi.useFakeTimers();
    const answers = ['pending', 'ok'];
    invoke.mockImplementation(async (cmd: string) => (cmd === 'notify_status' ? answers.shift() ?? 'ok' : null));
    const { initNotifyStore, notifyStatus } = await import('./store');
    await initNotifyStore();
    await vi.advanceTimersByTimeAsync(0);
    expect(get(notifyStatus)).toBe('pending');
    await vi.advanceTimersByTimeAsync(15_000);
    expect(get(notifyStatus)).toBe('ok');
  });
});

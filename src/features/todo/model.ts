// Tareas como funciones puras.
import { addDays, dayKey, startOfDay } from '../../lib/day';

export interface Todo {
  id: string;
  text: string;
  done: boolean;
  doneAt: number | null;
  /** Inicio y fin opcionales (ms). */
  start: number | null;
  end: number | null;
}

function newId(): string {
  return `${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 8)}`;
}

export function add(list: Todo[], text: string, start: number | null = null, end: number | null = null): Todo[] {
  const t = text.trim();
  if (!t) return list;
  return [...list, { id: newId(), text: t, done: false, doneAt: null, start, end }];
}

export function edit(list: Todo[], id: string, patch: Partial<Pick<Todo, 'text' | 'start' | 'end'>>): Todo[] {
  return list.map((x) => {
    if (x.id !== id) return x;
    const text = patch.text !== undefined && patch.text.trim() ? patch.text.trim() : x.text;
    return { ...x, ...patch, text };
  });
}

export function toggle(list: Todo[], id: string, now: number): Todo[] {
  return list.map((x) => (x.id === id ? { ...x, done: !x.done, doneAt: x.done ? null : now } : x));
}

export function remove(list: Todo[], id: string): Todo[] {
  return list.filter((x) => x.id !== id);
}

export function doneToday(list: Todo[], now: number): number {
  const today = dayKey(now);
  return list.filter((x) => x.done && x.doneAt !== null && dayKey(x.doneAt) === today).length;
}

/** Tareas de hoy: sin hora, con inicio hoy o pendientes de días anteriores (y las hechas hoy).
 *  Pendientes primero, por hora. */
export function todayList(list: Todo[], now: number): Todo[] {
  const today = dayKey(now);
  const tomorrow = addDays(startOfDay(now), 1);
  const isToday = (x: Todo) =>
    x.done ? x.doneAt !== null && dayKey(x.doneAt) === today : x.start === null || x.start < tomorrow;
  const order = (x: Todo) => x.start ?? Number.MAX_SAFE_INTEGER;
  return list
    .filter(isToday)
    .sort((a, b) => Number(a.done) - Number(b.done) || order(a) - order(b));
}

export function migrateTodos(raw: unknown): Todo[] {
  return Array.isArray(raw) ? raw.filter((x) => x && typeof x.id === 'string' && typeof x.text === 'string') : [];
}

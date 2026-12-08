// Estado del chat como funciones puras: preguntas, trozos de respuesta por id y divisas.
import { convert, formatMoney, type FxQuery } from './fx';

/** `id`: la respuesta que todavía está llegando de la petición con ese id. */
export type ChatMessage = { role: 'user' | 'assistant'; content: string; error?: string; id?: number };
export type ChatState = { messages: ChatMessage[]; pendingId: number | null };
export type AiEvent = { id: number; delta?: string | null; done?: boolean; error?: string | null };
export type Rates = { base: string; date: string; rates: Record<string, number>; source: string; savedAt: number; stale: boolean };

/** Añade la pregunta y una respuesta vacía que se irá llenando con la petición `id`. */
export function startAnswer(s: ChatState, question: string, id: number): ChatState {
  // La respuesta anterior que siguiera llegando queda cerrada (Rust la cancela).
  const closed = s.messages.map((m) => (m.id === undefined ? m : finish(m, '(cancelada)')));
  return {
    messages: [...closed, { role: 'user', content: question }, { role: 'assistant', content: '', id }],
    pendingId: id,
  };
}

function finish(m: ChatMessage, emptyText: string): ChatMessage {
  const { id: _id, ...rest } = m;
  return !rest.content && !rest.error ? { ...rest, error: emptyText } : rest;
}

/** Respuesta local (matemática, divisas): sin petición pendiente. */
export function localAnswer(s: ChatState, question: string, answer: string): ChatState {
  return { messages: [...s.messages, { role: 'user', content: question }, { role: 'assistant', content: answer }], pendingId: s.pendingId };
}

/** Aplica un evento de Rust; los de otra petición (vieja o cancelada) se ignoran. */
export function applyAiEvent(s: ChatState, ev: AiEvent): ChatState {
  const i = s.messages.findIndex((m) => m.id === ev.id);
  if (i < 0) return s;
  const messages = s.messages.slice();
  let m = { ...messages[i] };
  if (ev.delta) m.content += ev.delta;
  if (ev.error) m.error = ev.error;
  if (ev.done) m = finish(m, 'Sin respuesta');
  messages[i] = m;
  return { messages, pendingId: ev.done && s.pendingId === ev.id ? null : s.pendingId };
}

/** Devuelve true solo la primera vez que ve cada número de petición. */
export function claimOnce(): (n: number) => boolean {
  let last: number | null = null;
  return (n) => {
    if (n === last) return false;
    last = n;
    return true;
  };
}

/** Mensajes para la API: aviso de sistema y el historial sin respuestas vacías ni con error. */
export function toApi(messages: ChatMessage[], system: string): { role: string; content: string }[] {
  return [
    { role: 'system', content: system },
    ...messages.filter((m) => m.content && !m.error).map((m) => ({ role: m.role, content: m.content })),
  ];
}

export function fxAnswer(q: FxQuery, r: Rates): string {
  if (q.from === q.to) return `${formatMoney(q.amount, q.from)} = ${formatMoney(q.amount, q.to)}`;
  const rate = r.rates[q.to];
  if (rate === undefined) return `No tengo la tasa de ${q.from} a ${q.to}`;
  const note = r.stale ? `sin conexión; tasa guardada del ${r.date}` : `tasa del ${r.date} (${r.source})`;
  return `${formatMoney(q.amount, q.from)} = ${formatMoney(convert(q.amount, rate), q.to)} · ${note}`;
}

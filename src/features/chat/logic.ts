// Estado del chat como funciones puras: preguntas, trozos de respuesta por id y divisas.
import { convert, formatMoney, type FxQuery } from './fx';

export type ChatMessage = { role: 'user' | 'assistant'; content: string; error?: string };
export type ChatState = { messages: ChatMessage[]; pendingId: number | null };
export type AiEvent = { id: number; delta?: string | null; done?: boolean; error?: string | null };
export type Rates = { base: string; date: string; rates: Record<string, number>; source: string; savedAt: number; stale: boolean };

/** Añade la pregunta y una respuesta vacía que se irá llenando con la petición `id`. */
export function startAnswer(s: ChatState, question: string, id: number): ChatState {
  return {
    messages: [...s.messages, { role: 'user', content: question }, { role: 'assistant', content: '' }],
    pendingId: id,
  };
}

/** Respuesta local (matemática, divisas): sin petición pendiente. */
export function localAnswer(s: ChatState, question: string, answer: string): ChatState {
  return { messages: [...s.messages, { role: 'user', content: question }, { role: 'assistant', content: answer }], pendingId: s.pendingId };
}

/** Aplica un evento de Rust; los de otra petición (vieja o cancelada) se ignoran. */
export function applyAiEvent(s: ChatState, ev: AiEvent): ChatState {
  if (ev.id !== s.pendingId) return s;
  const messages = s.messages.slice();
  const last = { ...messages[messages.length - 1] };
  if (ev.delta) last.content += ev.delta;
  if (ev.error) last.error = ev.error;
  messages[messages.length - 1] = last;
  return { messages, pendingId: ev.done ? null : s.pendingId };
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

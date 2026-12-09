// Chat del notch: conecta la lógica pura con Rust (IA en streaming y tasas de cambio).
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { get, writable } from 'svelte/store';
import { settings } from '../../lib/settings';
import { evalMath } from './math';
import { parseFx } from './fx';
import { applyAiEvent, claimOnce, fxAnswer, localAnswer, startAnswer, toApi, type AiEvent, type ChatState, type Rates } from './logic';

export const SYSTEM =
  'Eres Nala, una asistente breve y amable que vive en el notch de Windows. Responde en el idioma del usuario, ' +
  'en dos o tres frases, sin listas largas: muchas veces tu respuesta se lee en voz alta. ' +
  'Nala ya abre y cierra apps, pone música y controla el equipo por su cuenta; si te llega una petición así, ' +
  'es que no la entendió: pide que la repita con otras palabras (por ejemplo «cierra Chrome»), sin dar pasos manuales.';

export const LANGS: { code: string; name: string }[] = [
  { code: 'es', name: 'Español' },
  { code: 'en', name: 'Inglés' },
  { code: 'pt', name: 'Portugués' },
  { code: 'fr', name: 'Francés' },
  { code: 'de', name: 'Alemán' },
  { code: 'it', name: 'Italiano' },
  { code: 'ja', name: 'Japonés' },
  { code: 'zh', name: 'Chino' },
  { code: 'ko', name: 'Coreano' },
];

export type AiStatus = { provider: 'groq' | 'mock'; model: string; hasKey: boolean; ready: boolean };
/** `seq` cambia solo cuando el texto de origen llega de fuera (OCR), no con cada trozo. */
export type Translation = { source: string; to: string; result: string; error: string | null; pendingId: number | null; seq: number };

export const chat = writable<ChatState>({ messages: [], pendingId: null });
export const translation = writable<Translation>({ source: '', to: 'en', result: '', error: null, pendingId: null, seq: 0 });
export const aiStatus = writable<AiStatus | null>(null);
/** Petición para abrir el chat desde fuera (atajo u OCR). `n` cambia en cada petición. */
export const chatRequest = writable<{ n: number; mode: 'focus' | 'ask' | 'translate' | 'say'; text: string } | null>(null);

let nextId = Date.now();
/** Cada petición externa (atajo u OCR) se atiende una sola vez, aunque la página se vuelva a montar. */
export const claimRequest = claimOnce();

export async function refreshAiStatus(): Promise<void> {
  aiStatus.set(await invoke<AiStatus>('ai_status').catch(() => null));
}

export function openChat(mode: 'focus' | 'ask' | 'translate' | 'say', text = ''): void {
  chatRequest.set({ n: Date.now(), mode, text });
}

/** Respuestas que se leen en voz alta al terminar (preguntas hechas por voz). */
const speakIds = new Set<number>();

/**
 * `spoken`: la pregunta llegó por voz o desde el móvil. Ya se intentó como orden,
 * y la respuesta se lee en voz alta (si está activado en Ajustes → Voz).
 */
export async function send(text: string, spoken = false): Promise<void> {
  const q = text.trim();
  if (!q) return;
  const math = evalMath(q);
  if (math !== null) return chat.update((s) => localAnswer(s, q, math));
  const fx = parseFx(q);
  if (fx) {
    const answer = await invoke<Rates>('fx_rates', { base: fx.from, want: fx.to })
      .then((r) => fxAnswer(fx, r))
      .catch((e) => (typeof e === 'string' ? e : 'No pude obtener la tasa'));
    return chat.update((s) => localAnswer(s, q, answer));
  }
  if (!spoken) {
    // "cierra Chrome", "pon vallenato en YouTube Music": se hace en vez de explicarlo.
    const done = await invoke<{ ok: boolean; text: string } | null>('assistant_try', { text: q }).catch(() => null);
    if (done) return chat.update((s) => localAnswer(s, q, done.ok ? `✓ ${done.text}` : done.text));
  }
  const id = ++nextId;
  if (spoken) speakIds.add(id);
  chat.update((s) => startAnswer(s, q, id));
  invoke('ai_chat', { channel: 'chat', id, messages: toApi(get(chat).messages.slice(0, -1), SYSTEM) }).catch(() =>
    chat.update((s) => applyAiEvent(s, { id, done: true, error: 'Algo salió mal; inténtalo de nuevo' })),
  );
}

export function newChat(): void {
  const { pendingId } = get(chat);
  if (pendingId !== null) invoke('ai_cancel', { id: pendingId }).catch(() => {});
  chat.set({ messages: [], pendingId: null });
}

export function translate(source: string, to: string, fromOutside = false): void {
  const text = source.trim();
  if (!text) return;
  const id = ++nextId;
  const lang = LANGS.find((l) => l.code === to)?.name ?? to;
  translation.update((t) => ({ source, to, result: '', error: null, pendingId: id, seq: fromOutside ? t.seq + 1 : t.seq }));
  const system = `Traduce al ${lang.toLowerCase()}. Detecta el idioma original. Responde solo con la traducción, sin comillas ni explicaciones.`;
  invoke('ai_chat', { channel: 'translate', id, messages: [{ role: 'system', content: system }, { role: 'user', content: text }] }).catch(() =>
    translation.update((t) => (t.pendingId === id ? { ...t, error: 'Algo salió mal; inténtalo de nuevo', pendingId: null } : t)),
  );
}

export async function initChatStore(): Promise<void> {
  await listen<AiEvent>('nala://ai', (e) => {
    const ev = e.payload;
    const at = get(chat).messages.findIndex((m) => m.id === ev.id);
    chat.update((s) => applyAiEvent(s, ev));
    if (ev.done && speakIds.delete(ev.id) && !ev.error && at >= 0) {
      const answer = get(chat).messages[at]?.content ?? '';
      if (answer) invoke('voice_speak', { text: answer }).catch(() => {});
    }
    translation.update((t) => {
      if (ev.id !== t.pendingId) return t;
      return {
        ...t,
        result: t.result + (ev.delta ?? ''),
        error: ev.error ?? (ev.done && !t.result && !ev.delta ? 'Sin respuesta' : t.error),
        pendingId: ev.done ? null : t.pendingId,
      };
    });
  });
  await listen('nala://chat-open', () => openChat('focus'));
  // Voz y móvil: lo que no es una orden se pregunta en el chat.
  await listen<string>('nala://chat-ask', (e) => openChat('say', e.payload));
  // Cambiar de proveedor en Ajustes cambia si el chat está listo.
  settings.subscribe(() => void refreshAiStatus());
}

// Estado de "hablar con Nala" en el notch, a partir de los eventos `nala://voice`.
export type VoiceState = 'idle' | 'listening' | 'thinking' | 'done' | 'error';

export interface VoiceEvent {
  state: VoiceState;
  level?: number;
  text?: string;
  result?: string;
}

export interface VoiceView {
  state: VoiceState;
  level: number;
  text: string;
  result: string;
  /** Hasta cuándo se ve (ms): el resultado 4 s; escuchando o pensando, 45 s sin eventos. */
  until: number;
}

/** El resultado se ve 4 s y luego el notch vuelve a lo suyo. */
export const RESULT_MS = 4000;

/** Red de seguridad: sin eventos durante 45 s, "Escuchando…"/"Pensando…" se van. */
export const STUCK_MS = 45000;

export const IDLE: VoiceView = { state: 'idle', level: 0, text: '', result: '', until: 0 };

export function voiceStep(prev: VoiceView, ev: VoiceEvent, now: number): VoiceView {
  switch (ev.state) {
    case 'listening':
      return { state: 'listening', level: ev.level ?? 0, text: '', result: '', until: now + STUCK_MS };
    case 'thinking':
      return { state: 'thinking', level: 0, text: ev.text ?? prev.text, result: '', until: now + STUCK_MS };
    case 'done':
    case 'error':
      return { state: ev.state, level: 0, text: ev.text ?? prev.text, result: ev.result ?? '', until: now + RESULT_MS };
    default:
      return IDLE;
  }
}

/** ¿Hay algo de voz que enseñar en el notch ahora? */
export function voiceActive(v: VoiceView, now: number): boolean {
  return v.state !== 'idle' && now < v.until;
}

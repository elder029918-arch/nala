// Entrenar a Nala: de lo que oyó y lo que querías decir sale una corrección.
import type { VoiceFix } from '../lib/settings';

export const MAX_FIXES = 100;
export const MAX_WORDS = 50;

/** Frases típicas de la costa para leer en voz alta. */
export const TRAIN_PHRASES = [
  'Ábreme Spotify',
  'Ponme música de Diomedes Díaz',
  'Súbele al volumen',
  'Bájale un poquito',
  'Pásala',
  'Abre WhatsApp',
  'Busca el clima en Barranquilla',
  'Pon champeta en YouTube',
  'Abre las descargas',
  'Bloquea el computador',
  'Quítala',
  'Abre el Bluetooth',
];

const norm = (w: string) =>
  w
    .toLowerCase()
    .normalize('NFD')
    .replace(/[̀-ͯ]/g, '')
    .replace(/[^a-z0-9ñ]/g, '');

/** El tramo que difiere entre lo oído y lo esperado; null si no hay diferencia. */
export function fixFrom(heard: string, expected: string): VoiceFix | null {
  const h = heard.split(/\s+/).filter((w) => norm(w));
  const e = expected.split(/\s+/).filter((w) => norm(w));
  if (!h.length || !e.length) return null;
  let start = 0;
  while (start < h.length && start < e.length && norm(h[start]) === norm(e[start])) start++;
  let end = 0;
  while (
    end < h.length - start &&
    end < e.length - start &&
    norm(h[h.length - 1 - end]) === norm(e[e.length - 1 - end])
  )
    end++;
  const hs = h.slice(start, h.length - end);
  const es = e.slice(start, e.length - end);
  if (!hs.length && !es.length) return null;
  // Si falta un lado (Whisper se comió o añadió palabras), la frase entera es la corrección.
  if (!hs.length || !es.length) return { heard: h.join(' '), meant: e.join(' ') };
  return { heard: hs.join(' '), meant: es.join(' ') };
}

/** Añade (o reemplaza la del mismo «oído») y deja como mucho MAX_FIXES, las más nuevas. */
export function addFix(list: VoiceFix[], fix: VoiceFix): VoiceFix[] {
  const key = norm(fix.heard.replace(/\s+/g, ''));
  const rest = list.filter((f) => norm(f.heard.replace(/\s+/g, '')) !== key);
  return [...rest, fix].slice(-MAX_FIXES);
}

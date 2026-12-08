// Letras de la canción actual y posición de reproducción en tiempo real.
import { invoke } from '@tauri-apps/api/core';
import { derived, readable, writable, get } from 'svelte/store';
import type { Settings } from './settings';
import { media, positionAt, type MediaState } from './media';
import { settings } from './settings';
import { parseLrc, lineAt, type LyricLine } from './lrc';

/** Líneas de la canción actual ([] si no hay letra o aún no llegó). */
export const lyricLines = writable<LyricLine[]>([]);

let currentKey = '';
let started = false;

function songKey(m: MediaState | null): string {
  return m ? `${m.app}|${m.artist}|${m.title}|${Math.round(m.durationMs / 1000)}` : '';
}

/** Solo se piden letras si se muestra la música y las letras están activadas. */
function wanted(s: Settings): boolean {
  return s.music.enabled && s.music.lyrics;
}

async function load(m: MediaState | null): Promise<void> {
  const key = wanted(get(settings)) ? songKey(m) : '';
  if (key === currentKey) return;
  currentKey = key;
  lyricLines.set([]);
  if (!m || !key) return;
  try {
    const text = await invoke<string | null>('fetch_lyrics', {
      title: m.title,
      artist: m.artist,
      album: m.album,
      durationMs: m.durationMs,
    });
    if (currentKey === key && text) lyricLines.set(parseLrc(text));
  } catch {
    // Sin letra: la página lo dice y no hay píldora.
  }
}

/** Empieza a seguir la canción actual. Llamar una vez en la ventana del notch. */
export function initLyrics(): void {
  if (started) return;
  started = true;
  media.subscribe((m) => void load(m));
  settings.subscribe(() => void load(get(media)));
}

/** Posición estimada de la canción; se recalcula cada 250 ms solo mientras suena. */
export const playhead = readable(0, (set) => {
  let id: ReturnType<typeof setInterval> | undefined;
  const stop = () => {
    clearInterval(id);
    id = undefined;
  };
  const unsub = media.subscribe((m) => {
    set(m ? positionAt(m, Date.now()) : 0);
    if (m?.playing && !id) id = setInterval(() => set(positionAt(get(media)!, Date.now())), 250);
    else if (!m?.playing) stop();
  });
  return () => {
    stop();
    unsub();
  };
});

/** Índice de la línea actual (con "mostrar letras antes"). */
export const currentLine = derived([lyricLines, playhead, settings], ([$l, $p, $s]) =>
  lineAt($l, $p, $s.music.lyricsLeadMs),
);

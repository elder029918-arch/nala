// Letras de la canción actual y posición de reproducción en tiempo real.
import { invoke } from '@tauri-apps/api/core';
import { derived, readable, writable, get } from 'svelte/store';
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

async function load(m: MediaState | null): Promise<void> {
  const key = songKey(m);
  if (key === currentKey) return;
  currentKey = key;
  lyricLines.set([]);
  if (!m || !get(settings).music.lyrics) return;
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
  settings.subscribe((s) => {
    if (!s.music.lyrics) {
      currentKey = '';
      lyricLines.set([]);
    } else if (!currentKey) void load(get(media));
  });
}

/** Hora actual en ms, cada 250 ms (solo mientras alguien la escucha). */
const tick = readable(Date.now(), (set) => {
  const id = setInterval(() => set(Date.now()), 250);
  return () => clearInterval(id);
});

/** Posición estimada de la canción. */
export const playhead = derived([media, tick], ([$m, $t]) => ($m ? positionAt($m, $t) : 0));

/** Índice de la línea actual (con "mostrar letras antes"). */
export const currentLine = derived([lyricLines, playhead, settings], ([$l, $p, $s]) =>
  lineAt($l, $p, $s.music.lyricsLeadMs),
);

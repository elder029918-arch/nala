// "Ocultar el notch cuando no lo uso": solo se oculta cuando no hay nada que enseñar.
export function notchHidden(o: {
  hideWhenIdle: boolean;
  open: boolean;
  mode: 'minimal' | 'clock' | 'music' | 'lyric';
  toast: boolean;
  ocr: boolean;
  mascotReacting: boolean;
  /** Hablando con Nala (escucha, piensa o enseña el resultado). */
  voice: boolean;
}): boolean {
  if (o.open || o.toast || o.ocr || o.mascotReacting || o.voice) return false;
  // Notch mínimo sin nada que enseñar: invisible hasta que haya un aviso, batería o música.
  if (o.mode === 'minimal') return true;
  if (!o.hideWhenIdle) return false;
  return o.mode !== 'music' && o.mode !== 'lyric';
}

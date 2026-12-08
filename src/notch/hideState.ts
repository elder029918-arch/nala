// "Ocultar el notch cuando no lo uso": solo se oculta cuando no hay nada que enseñar.
export function notchHidden(o: {
  hideWhenIdle: boolean;
  open: boolean;
  mode: 'minimal' | 'clock' | 'music' | 'lyric';
  toast: boolean;
  ocr: boolean;
  mascotReacting: boolean;
}): boolean {
  if (!o.hideWhenIdle || o.open || o.toast || o.ocr || o.mascotReacting) return false;
  return o.mode !== 'music' && o.mode !== 'lyric';
}

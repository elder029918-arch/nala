// Cuándo se abre y se cierra el notch.
export type OpenEvent = 'enter' | 'leave' | 'click' | 'timeout';
export type OpenMode = 'hover' | 'click';

export const OPEN_DELAY_MS = 150;
export const CLOSE_DELAY_MS = 400;

export function nextOpen(open: boolean, ev: OpenEvent, mode: OpenMode): boolean {
  switch (ev) {
    case 'enter':
      return mode === 'hover' ? true : open;
    case 'leave':
    case 'timeout':
      return false;
    case 'click':
      return mode === 'click' ? !open : true;
  }
}

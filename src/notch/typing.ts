// Modo teclado del notch: mientras se escribe en un campo, la ventana admite el foco y no se cierra.
import { invoke } from '@tauri-apps/api/core';
import { writable } from 'svelte/store';

export const typing = writable(false);
let active = false;

function setKeyboard(on: boolean): void {
  if (on === active) return;
  active = on;
  typing.set(on);
  invoke('notch_keyboard', { on }).catch(() => {});
}

/** Acción de Svelte para `<input>`/`<textarea>`: `use:typingField`. */
export function typingField(el: HTMLElement) {
  const down = (e: Event) => {
    e.stopPropagation();
    setKeyboard(true);
    setTimeout(() => el.focus(), 0);
  };
  const key = (e: KeyboardEvent) => {
    if (e.key === 'Escape') el.blur();
  };
  const blur = () =>
    setTimeout(() => {
      if (!(document.activeElement instanceof HTMLInputElement || document.activeElement instanceof HTMLTextAreaElement)) {
        setKeyboard(false);
      }
    }, 100);
  const click = (e: Event) => e.stopPropagation();
  el.addEventListener('pointerdown', down);
  el.addEventListener('click', click);
  el.addEventListener('keydown', key);
  el.addEventListener('blur', blur);
  return {
    destroy() {
      el.removeEventListener('pointerdown', down);
      el.removeEventListener('click', click);
      el.removeEventListener('keydown', key);
      el.removeEventListener('blur', blur);
      if (document.activeElement === el) setKeyboard(false);
    },
  };
}

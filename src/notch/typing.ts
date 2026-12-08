// Modo teclado del notch: mientras se escribe en un campo, la ventana admite el foco y no se cierra.
import { invoke } from '@tauri-apps/api/core';
import { writable } from 'svelte/store';
import { createKeyboard } from './keyboard';

export const typing = writable(false);

const kb = createKeyboard((on) => {
  typing.set(on);
  invoke('notch_keyboard', { on }).catch(() => {});
});

if (typeof window !== 'undefined') {
  // Clic en otra app: la ventana pierde el foco aunque el campo siga siendo activeElement.
  window.addEventListener('blur', () => kb.windowBlur());
}

/** Pone el foco en un campo ya montado y entra en modo teclado (atajo del chat). */
export function focusTyping(el: HTMLElement | undefined): void {
  if (!el) return;
  kb.enter();
  setTimeout(() => el.focus(), 0);
}

/** Acción de Svelte para `<input>`/`<textarea>`: `use:typingField` o `use:typingField={{ autofocus: true }}`. */
export function typingField(el: HTMLElement, opts: { autofocus?: boolean } = {}) {
  const check = () => setTimeout(() => kb.leaveUnlessTyping(document.activeElement), 100);
  const down = (e: Event) => {
    e.stopPropagation();
    kb.enter();
    setTimeout(() => el.focus(), 0);
  };
  const key = (e: KeyboardEvent) => {
    if (e.key === 'Escape') el.blur();
  };
  const click = (e: Event) => e.stopPropagation();
  el.addEventListener('pointerdown', down);
  el.addEventListener('click', click);
  el.addEventListener('keydown', key);
  el.addEventListener('blur', check);
  // Un campo que aparece con autofocus (editar tarea) necesita el teclado antes de que escribas.
  kb.register(el, opts.autofocus === true);
  if (opts.autofocus) setTimeout(() => el.focus(), 0);
  return {
    destroy() {
      el.removeEventListener('pointerdown', down);
      el.removeEventListener('click', click);
      el.removeEventListener('keydown', key);
      el.removeEventListener('blur', check);
      kb.unregister(el);
      check();
    },
  };
}

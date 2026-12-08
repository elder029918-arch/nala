import { describe, it, expect } from 'vitest';
import { createKeyboard } from './keyboard';

function setup() {
  const sent: boolean[] = [];
  const kb = createKeyboard((on) => sent.push(on));
  return { kb, sent };
}

describe('modo teclado del notch', () => {
  it('sale si el foco pasa a un elemento que no es un campo de texto registrado (casilla)', () => {
    const { kb, sent } = setup();
    const field = {}, checkbox = {};
    kb.register(field, false);
    kb.enter();
    kb.leaveUnlessTyping(checkbox);
    expect(sent).toEqual([true, false]);
    expect(kb.active()).toBe(false);
  });
  it('sigue activo si el foco pasa a otro campo registrado', () => {
    const { kb, sent } = setup();
    const a = {}, b = {};
    kb.register(a, false);
    kb.register(b, false);
    kb.enter();
    kb.leaveUnlessTyping(b);
    expect(sent).toEqual([true]);
  });
  it('entrar siempre avisa a Rust aunque ya estuviera activo (Rust pudo reponer el estilo)', () => {
    const { kb, sent } = setup();
    kb.enter();
    kb.enter();
    expect(sent).toEqual([true, true]);
  });
  it('perder el foco de la ventana (clic en otra app) sale del modo teclado', () => {
    const { kb, sent } = setup();
    kb.enter();
    kb.windowBlur();
    kb.windowBlur();
    expect(sent).toEqual([true, false]);
  });
  it('un campo con autofocus entra en modo teclado al montarse', () => {
    const { kb, sent } = setup();
    kb.register({}, true);
    expect(sent).toEqual([true]);
  });
  it('un campo desmontado deja de contar', () => {
    const { kb, sent } = setup();
    const a = {};
    kb.register(a, false);
    kb.enter();
    kb.unregister(a);
    kb.leaveUnlessTyping(a);
    expect(sent).toEqual([true, false]);
  });
});

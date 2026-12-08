// Lógica del modo teclado, sin DOM: qué campos cuentan y cuándo avisar a Rust.
export function createKeyboard(send: (on: boolean) => void) {
  const fields = new Set<unknown>();
  let on = false;
  const leave = () => {
    if (!on) return;
    on = false;
    send(false);
  };
  const enter = () => {
    on = true;
    send(true); // siempre: Rust puede haber repuesto WS_EX_NOACTIVATE al recolocar la ventana
  };
  return {
    active: () => on,
    enter,
    leave,
    register(el: unknown, autofocus: boolean) {
      fields.add(el);
      if (autofocus) enter();
    },
    unregister(el: unknown) {
      fields.delete(el);
    },
    leaveUnlessTyping(focused: unknown) {
      if (!fields.has(focused)) leave();
    },
    windowBlur: leave,
  };
}

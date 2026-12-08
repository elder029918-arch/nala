import { applyAiEvent, fxAnswer, startAnswer, toApi, type ChatState } from './logic';

const empty: ChatState = { messages: [], pendingId: null };

test('los trozos de una petición vieja no se mezclan con la nueva', () => {
  let s = startAnswer(empty, 'hola', 1);
  s = applyAiEvent(s, { id: 1, delta: 'Ho' });
  s = startAnswer(s, 'otra', 2); // nueva pregunta antes de terminar
  s = applyAiEvent(s, { id: 1, delta: 'la tardío' });
  s = applyAiEvent(s, { id: 2, delta: 'Bien' });
  s = applyAiEvent(s, { id: 2, done: true });
  expect(s.messages.map((m) => m.content)).toEqual(['hola', 'Ho', 'otra', 'Bien']);
  expect(s.pendingId).toBeNull();
});

test('un error se guarda en la respuesta y termina la espera', () => {
  let s = startAnswer(empty, 'hola', 7);
  s = applyAiEvent(s, { id: 7, done: true, error: 'Sin conexión a internet' });
  expect(s.messages[1]).toMatchObject({ role: 'assistant', content: '', error: 'Sin conexión a internet' });
  expect(s.pendingId).toBeNull();
});

test('a la API solo van mensajes con texto y sin errores, con el aviso de sistema primero', () => {
  let s = startAnswer(empty, 'uno', 1);
  s = applyAiEvent(s, { id: 1, done: true, error: 'x' });
  s = startAnswer(s, 'dos', 2);
  const api = toApi(s.messages, 'Eres Nala');
  expect(api).toEqual([
    { role: 'system', content: 'Eres Nala' },
    { role: 'user', content: 'uno' },
    { role: 'user', content: 'dos' },
  ]);
});

test('respuesta de divisas con fecha, y aviso si la tasa es vieja o falta', () => {
  const rates = { base: 'USD', date: '2026-12-08', rates: { MXN: 17.25 }, source: 'Frankfurter', savedAt: 0, stale: false };
  expect(fxAnswer({ amount: 100, from: 'USD', to: 'MXN' }, rates)).toBe('100,00 USD = 1725,00 MXN · tasa del 2026-12-08 (Frankfurter)');
  expect(fxAnswer({ amount: 100, from: 'USD', to: 'MXN' }, { ...rates, stale: true })).toContain('sin conexión');
  expect(fxAnswer({ amount: 1, from: 'USD', to: 'XYZ' }, rates)).toBe('No tengo la tasa de USD a XYZ');
  expect(fxAnswer({ amount: 5, from: 'USD', to: 'USD' }, rates)).toBe('5,00 USD = 5,00 USD');
});

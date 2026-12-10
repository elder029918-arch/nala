import { AI_MODELS, defaultSettings, defaultMascotSettings } from './settings';

test('valores por defecto iguales a los de Rust', () => {
  expect(defaultSettings.userName).toBe('Elder');
  expect(defaultSettings.notchSize).toBe('medium');
  expect(defaultSettings.glassTint).toBe('#1a1a2e');
  expect(defaultSettings.mascot).toEqual(defaultMascotSettings);
  expect(defaultMascotSettings.idleMinutes).toBe(2);
});

it('fase 6: páginas nuevas, oración apagada y defectos de clima/oración/widgets', () => {
  const ids = defaultSettings.pages.map((p) => p.id);
  expect(ids).toEqual(['chat', 'music', 'pomodoro', 'todo', 'water', 'calendar', 'weather', 'widgets', 'prayer', 'shelf', 'home', 'today']);
  expect(defaultSettings.pages.find((p) => p.id === 'prayer')?.enabled).toBe(false);
  expect(defaultSettings.location).toBeNull();
  expect(defaultSettings.weather.unit).toBe('c');
  expect(defaultSettings.prayer).toEqual({ method: 'mwl', asr: 'shafi', remind: 'atTime', sound: true, pauseMusic: false });
  expect(defaultSettings.widgets.slots).toEqual(['sky', 'battery']);
  expect(defaultSettings.widgets.clocks).toEqual(['America/New_York', 'Europe/Madrid']);
  expect(defaultSettings.widgets.countdown).toEqual({ target: 'newYear', date: '', label: '' });
});

it('fase 7: lastSeenVersion vacío y notificaciones activadas con vista previa', () => {
  expect(defaultSettings.lastSeenVersion).toBe('');
  expect(defaultSettings.notifications).toEqual({ enabled: true, preview: true });
  expect(defaultSettings.voice).toEqual({ enabled: true, shortcut: 'Ctrl+Space', wakeWord: true, speak: true, words: [], fixes: [] });
  expect(defaultSettings.ai.model).toBe('openai/gpt-oss-120b');
  expect(AI_MODELS).not.toContain('llama-3.3-70b-versatile');
  expect(defaultSettings.remote).toEqual({ enabled: false, token: '', input: false, screen: false });
});

it('fase 7: la página Hoy va después de Inicio', () => {
  const ids = defaultSettings.pages.map((p) => p.id);
  expect(ids.slice(-2)).toEqual(['home', 'today']);
});

it('fase 8: ajustes v2, negro por defecto y ocultar apagado', () => {
  expect(defaultSettings.version).toBe(2);
  expect(defaultSettings.glass).toBe(false);
  expect(defaultSettings.hideWhenIdle).toBe(false);
});

test('la perrita vive en el notch por defecto', () => {
  expect(defaultSettings.mascot.inNotch).toBe(true);
});

import { notchScale } from './settings';

test('tamaño automático según el ancho de la pantalla', () => {
  expect(notchScale('auto', 1536)).toBe(0.9);
  expect(notchScale('auto', 1920)).toBe(1);
  expect(notchScale('auto', 2560)).toBe(1.15);
  expect(notchScale('large', 1536)).toBe(1.3);
});

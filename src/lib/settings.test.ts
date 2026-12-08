import { defaultSettings, defaultMascotSettings } from './settings';

test('valores por defecto iguales a los de Rust', () => {
  expect(defaultSettings.userName).toBe('Elder');
  expect(defaultSettings.notchSize).toBe('medium');
  expect(defaultSettings.glassTint).toBe('#1a1a2e');
  expect(defaultSettings.mascot).toEqual(defaultMascotSettings);
  expect(defaultMascotSettings.idleMinutes).toBe(2);
});

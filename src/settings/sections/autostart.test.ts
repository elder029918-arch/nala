import { shouldShowStartupCard } from './autostart';
import { defaultSettings } from '../../lib/settings';

test('tarjeta de inicio solo la primera vez y si no está activado', () => {
  expect(shouldShowStartupCard({ ...defaultSettings, autostartPrompted: false, startWithWindows: false })).toBe(true);
  expect(shouldShowStartupCard({ ...defaultSettings, autostartPrompted: true, startWithWindows: false })).toBe(false);
  expect(shouldShowStartupCard({ ...defaultSettings, autostartPrompted: false, startWithWindows: true })).toBe(false);
});

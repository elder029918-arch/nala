import { t } from './i18n/es';

test('i18n devuelve texto en español', () => {
  expect(t('appName')).toBe('Nala');
});

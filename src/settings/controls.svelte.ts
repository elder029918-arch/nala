// Estado compartido de la ventana de ajustes: una copia editable que se guarda al cambiar.
import { getSettings, saveSettings, defaultSettings, type Settings } from '../lib/settings';

export const form = $state<{ s: Settings; saving: boolean; error: string }>({
  s: structuredClone(defaultSettings),
  saving: false,
  error: '',
});

export async function loadForm(): Promise<void> {
  form.s = await getSettings();
}

export async function save(): Promise<void> {
  form.saving = true;
  try {
    form.s = await saveSettings($state.snapshot(form.s));
    form.error = '';
  } catch (e) {
    form.error = String(e);
  } finally {
    form.saving = false;
  }
}

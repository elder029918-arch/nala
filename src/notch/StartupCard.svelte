<script lang="ts">
  import { get } from 'svelte/store';
  import { settings, saveSettings } from '../lib/settings';
  import { t } from '../lib/i18n/es';

  async function answer(enable: boolean, e: MouseEvent): Promise<void> {
    e.stopPropagation();
    const s = get(settings);
    settings.set(await saveSettings({ ...s, autostartPrompted: true, startWithWindows: enable || s.startWithWindows }));
  }
</script>

<div class="card">
  <div class="text">
    <strong>{t('startupQuestion')}</strong>
    <span>{t('startupHint')}</span>
  </div>
  <div class="actions">
    <button class="ghost" onclick={(e) => answer(false, e)}>{t('startupLater')}</button>
    <button class="primary" onclick={(e) => answer(true, e)}>{t('startupEnable')}</button>
  </div>
</div>

<style>
  .card { height: 100%; display: flex; align-items: center; justify-content: space-between; gap: 16px; padding: 0 8px; }
  .text { display: flex; flex-direction: column; gap: 4px; }
  strong { font-size: 18px; }
  span { font-size: 13px; opacity: 0.7; }
  .actions { display: flex; gap: 8px; }
  button { border: 0; border-radius: 999px; padding: 8px 16px; font: inherit; font-size: 13px; font-weight: 600; cursor: pointer; }
  .ghost { background: rgba(255, 255, 255, 0.12); color: #fff; }
  .primary { background: #fff; color: #1a1a2e; }
</style>

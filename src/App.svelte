<script lang="ts">
  import { onMount } from 'svelte';
  import Notch from './notch/Notch.svelte';
  import Mascot from './mascot/Mascot.svelte';
  import { initSettingsStore } from './lib/settings';
  import { initPowerStore } from './lib/power';
  import { initMediaStore } from './lib/media';
  import { initLyrics } from './lib/lyrics';
  import { initToasts } from './notch/toastStore';
  import { initCalendarStore } from './features/calendar/store';
  import { clearShelfIfWanted } from './features/shelf/store';
  import { initClipboardStore } from './features/clipboard/store';
  import { initOcrStore } from './notch/ocrStore';
  import { initChatStore } from './features/chat/store';
  import { initVoiceStore } from './features/voice/store';
  import { initWeatherStore } from './features/weather/store';
  import { initUpdates, initNews } from './features/updates/store';
  import { initNotifyStore } from './features/notify/store';
  import { startReminderLoop } from './features/reminderLoop';
  import { invoke } from '@tauri-apps/api/core';
  import { listen } from '@tauri-apps/api/event';

  type GlassMode = 'acrylic' | 'fallback';
  let glassMode = $state<GlassMode>('fallback');

  onMount(() => {
    // Las letras esperan a los ajustes reales: con los de por defecto se pediría una letra no deseada.
    initSettingsStore().catch(() => {}).finally(() => {
      initLyrics();
      clearShelfIfWanted();
      initNews().catch(() => {});
    });
    initPowerStore().catch(() => {});
    initMediaStore().catch(() => {});
    initToasts().catch(() => {});
    initCalendarStore().catch(() => {});
    initClipboardStore().catch(() => {});
    initOcrStore().catch(() => {});
    initChatStore().catch(() => {});
    initVoiceStore().catch(() => {});
    initWeatherStore();
    initUpdates().catch(() => {});
    initNotifyStore().catch(() => {});
    startReminderLoop();
    invoke<GlassMode>('get_glass_mode').then((m) => (glassMode = m)).catch(() => {});
    listen<GlassMode>('nala://glass', (e) => (glassMode = e.payload));
  });
</script>

<Notch {glassMode}>
  {#snippet below()}
    <Mascot />
  {/snippet}
</Notch>

<style>
  :global(html), :global(body) {
    margin: 0;
    background: transparent;
    overflow: hidden;
    font-family: 'Segoe UI Variable', 'Segoe UI', sans-serif;
    user-select: none;
  }
</style>

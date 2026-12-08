<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { ocr, dismissOcr } from './ocrStore';
  import { t } from '../lib/i18n/es';
  import { onMount } from 'svelte';
  import { aiStatus, openChat, refreshAiStatus } from '../features/chat/store';

  onMount(() => void refreshAiStatus());

  function hand(e: MouseEvent, mode: 'ask' | 'translate') {
    stop(e);
    const text = $ocr?.text;
    if (!text) return;
    dismissOcr();
    openChat(mode, text);
  }

  let copied = $state(false);
  const stop = (e: Event) => e.stopPropagation();
  const ERR = { noText: 'ocrNoText', noLanguage: 'ocrNoLanguage', failed: 'ocrFailed' } as const;

  function copy(e: MouseEvent) {
    stop(e);
    if ($ocr?.text) invoke('clipboard_copy', { text: $ocr.text }).then(() => (copied = true)).catch(() => {});
  }
</script>

{#if $ocr}
  <section class="ocr">
    <header>
      <span>🔎 {$ocr.text ? t('ocrCopied') : ''}</span>
      <button aria-label="Cerrar" onclick={(e) => { stop(e); dismissOcr(); }}>✕</button>
    </header>
    {#if $ocr.text}
      <pre class="text">{$ocr.text}</pre>
      <div class="acts">
        <button onclick={copy}>{copied ? t('shelfCopied') : t('ocrCopy')}</button>
        <button disabled={!$aiStatus?.ready} title={$aiStatus?.ready ? '' : t('ocrNeedsChat')} onclick={(e) => hand(e, 'ask')}>{t('ocrAsk')}</button>
        <button disabled={!$aiStatus?.ready} title={$aiStatus?.ready ? '' : t('ocrNeedsChat')} onclick={(e) => hand(e, 'translate')}>{t('ocrTranslate')}</button>
      </div>
    {:else if $ocr.error}
      <p class="err">{t(ERR[$ocr.error])}</p>
    {/if}
  </section>
{/if}

<style>
  .ocr { display: flex; flex-direction: column; gap: 6px; height: 100%; font-size: 12px; }
  header { display: flex; justify-content: space-between; opacity: 0.8; }
  header button, .acts button { background: none; border: 0; color: inherit; font: inherit; cursor: pointer; }
  .text { flex: 1; margin: 0; overflow-y: auto; white-space: pre-wrap; font: inherit; max-height: 4.8em; line-height: 1.2; background: rgba(255, 255, 255, 0.06); border-radius: 8px; padding: 6px 8px; user-select: text; }
  .acts { display: flex; gap: 6px; }
  .acts button { background: rgba(255, 255, 255, 0.12); border-radius: 8px; padding: 3px 10px; }
  .acts button:disabled { opacity: 0.4; cursor: default; }
  .err { margin: auto; text-align: center; opacity: 0.85; max-width: 90%; }
</style>

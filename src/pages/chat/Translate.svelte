<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { translation, translate, LANGS } from '../../features/chat/store';
  import { typingField } from '../../notch/typing';

  let { onback }: { onback: () => void } = $props();

  let source = $state($translation.source);
  let to = $state($translation.to);
  let copied = $state(false);
  const stop = (e: Event) => e.stopPropagation();

  // Solo un texto que llega desde el OCR reemplaza lo escrito; los trozos de la traducción no.
  let seenSeq = $translation.seq;
  $effect(() => {
    if ($translation.seq !== seenSeq) {
      seenSeq = $translation.seq;
      source = $translation.source;
    }
  });

  function key(e: KeyboardEvent) {
    if (e.key === 'Enter' && !e.shiftKey) {
      e.preventDefault();
      translate(source, to);
    } else if (e.key === 'Tab') {
      e.preventDefault();
      onback();
    }
  }
  function copy(e: MouseEvent) {
    stop(e);
    if ($translation.result) invoke('clipboard_copy', { text: $translation.result }).then(() => (copied = true));
  }
</script>

<section class="tr">
  <div class="col">
    <div class="head"><span>Detectar idioma</span><button onclick={(e) => { stop(e); onback(); }}>← Chat</button></div>
    <textarea use:typingField={{ autofocus: true }} bind:value={source} onkeydown={key} placeholder="Escribe y pulsa Enter"></textarea>
  </div>
  <div class="col">
    <div class="head">
      <select bind:value={to} onclick={stop} onchange={() => translate(source, to)}>
        {#each LANGS as l (l.code)}<option value={l.code}>{l.name}</option>{/each}
      </select>
      <button onclick={copy} disabled={!$translation.result}>{copied ? '✓' : 'Copiar'}</button>
    </div>
    <div class="out">
      {#if $translation.error}<span class="err">{$translation.error}</span>
      {:else if $translation.result}{$translation.result}
      {:else if $translation.pendingId !== null}<span class="dim">•••</span>{/if}
    </div>
  </div>
</section>

<style>
  .tr { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; height: 100%; font-size: 12.5px; }
  .col { display: flex; flex-direction: column; gap: 4px; min-height: 0; }
  .head { display: flex; justify-content: space-between; align-items: center; opacity: 0.85; font-size: 11.5px; }
  .head button, select { background: rgba(255, 255, 255, 0.1); border: 0; border-radius: 8px; color: inherit; font: inherit; padding: 2px 8px; cursor: pointer; }
  select option { color: #000; }
  textarea, .out { flex: 1; background: rgba(255, 255, 255, 0.07); border: 0; border-radius: 10px; color: inherit; font: inherit; padding: 6px 8px; resize: none; outline: none; overflow-y: auto; white-space: pre-wrap; user-select: text; }
  .err { color: #ff8a7a; }
  .dim { opacity: 0.6; }
</style>

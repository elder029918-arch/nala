<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { chat, aiStatus, chatRequest, claimRequest, refreshAiStatus, send, newChat, translate } from '../../features/chat/store';
  import { typingField, focusTyping } from '../../notch/typing';
  import Translate from './Translate.svelte';

  let text = $state('');
  let mode = $state<'chat' | 'translate'>('chat');
  let input = $state<HTMLInputElement>();
  let list = $state<HTMLDivElement>();
  let notice = $state<string | null>(null);
  let copied = $state(false);

  const stop = (e: Event) => e.stopPropagation();
  const NEEDS_CHAT = 'Configura el chat en Ajustes → Pregúntale a Nala';

  onMount(() => {
    refreshAiStatus();
  });

  // Peticiones de fuera: atajo Ctrl+Alt+Space o botones del OCR.
  $effect(() => {
    const req = $chatRequest;
    if (!req || !claimRequest(req.n)) return;
    if (req.mode === 'translate') {
      mode = 'translate';
      translate(req.text, 'es', true);
    } else if (req.mode === 'say') {
      // Voz o móvil: la pregunta se envía tal cual, sin tocar lo que estuvieras escribiendo.
      mode = 'chat';
      send(req.text);
    } else {
      mode = 'chat';
      if (req.mode === 'ask') text = `Sobre este texto: «${req.text}» `;
      tick().then(() => focusTyping(input));
    }
  });

  // Baja al último mensaje cuando llega texto nuevo.
  $effect(() => {
    void $chat.messages.length;
    void $chat.messages[$chat.messages.length - 1]?.content;
    tick().then(() => list && (list.scrollTop = list.scrollHeight));
  });

  function key(e: KeyboardEvent) {
    if (e.key === 'Enter' && !e.shiftKey) {
      e.preventDefault();
      const q = text;
      text = '';
      send(q);
    } else if (e.key === 'Tab') {
      e.preventDefault();
      if (!$aiStatus?.ready) {
        notice = NEEDS_CHAT;
        setTimeout(() => (notice = null), 3000);
        return;
      }
      mode = 'translate';
    }
  }

  function copyLast(e: MouseEvent) {
    stop(e);
    const last = [...$chat.messages].reverse().find((m) => m.role === 'assistant' && m.content);
    if (last) invoke('clipboard_copy', { text: last.content }).then(() => {
      copied = true;
      setTimeout(() => (copied = false), 1200);
    });
  }
</script>

{#if mode === 'translate'}
  <Translate onback={() => { mode = 'chat'; tick().then(() => focusTyping(input)); }} />
{:else}
  <section class="chat">
    <div class="list" bind:this={list}>
      {#if $chat.messages.length === 0}
        <p class="hint">
          Pregunta lo que quieras. Prueba <code>12 × 7 =</code> o <code>100 usd a mxn =</code>. Tab: traducir.
          {#if $aiStatus && !$aiStatus.ready}<br /><span class="warn">{NEEDS_CHAT}</span>{/if}
        </p>
      {/if}
      {#each $chat.messages as m, i (i)}
        <div class="msg {m.role}">
          {#if m.error}<span class="err">{m.error}</span>{:else if m.content}{m.content}{:else}<span class="dots">•••</span>{/if}
        </div>
      {/each}
    </div>
    {#if notice}<p class="notice">{notice}</p>{/if}
    <div class="bar">
      <input
        bind:this={input}
        use:typingField
        bind:value={text}
        onkeydown={key}
        placeholder="Pregúntale a Nala…"
        maxlength="4000"
      />
      <button title="Copiar la última respuesta" onclick={copyLast}>{copied ? '✓' : '⧉'}</button>
      <button title="Nuevo chat" onclick={(e) => { stop(e); newChat(); }}>＋</button>
    </div>
  </section>
{/if}

<style>
  .chat { display: flex; flex-direction: column; height: 100%; gap: 6px; font-size: 12.5px; }
  .list { flex: 1; overflow-y: auto; display: flex; flex-direction: column; gap: 4px; padding-right: 2px; }
  .hint { opacity: 0.6; margin: auto; text-align: center; line-height: 1.5; }
  .warn { color: var(--accent); }
  code { background: rgba(255, 255, 255, 0.1); border-radius: 4px; padding: 0 4px; }
  .msg { max-width: 85%; padding: 4px 9px; border-radius: 12px; line-height: 1.35; white-space: pre-wrap; user-select: text; }
  .msg.user { align-self: flex-end; background: rgba(124, 200, 255, 0.22); }
  .msg.assistant { align-self: flex-start; background: rgba(255, 255, 255, 0.08); }
  .err { color: #ff8a7a; }
  .dots { opacity: 0.6; letter-spacing: 2px; }
  .notice { margin: 0; font-size: 11px; color: var(--accent); text-align: center; }
  .bar { display: flex; gap: 4px; }
  .bar input { flex: 1; background: rgba(255, 255, 255, 0.1); border: 0; border-radius: 10px; color: inherit; font: inherit; padding: 5px 10px; outline: none; }
  .bar button { background: rgba(255, 255, 255, 0.1); border: 0; border-radius: 10px; color: inherit; width: 28px; cursor: pointer; }
</style>

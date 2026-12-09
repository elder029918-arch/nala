<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { form, save } from '../controls.svelte';
  import { TRAIN_PHRASES, MAX_WORDS, fixFrom, addFix } from '../voiceTrain';
  import type { VoiceFix } from '../../lib/settings';

  let { groq }: { groq: boolean } = $props();

  let index = $state(0);
  let custom = $state('');
  let phase = $state<'idle' | 'listening' | 'heard' | 'error'>('idle');
  let heard = $state('');
  let message = $state('');
  let pending = $state<VoiceFix | null>(null);
  let newWord = $state('');

  let expected = $derived(custom.trim() || TRAIN_PHRASES[index]);

  async function listen(): Promise<void> {
    phase = 'listening';
    message = '';
    pending = null;
    try {
      heard = await invoke<string>('voice_train_listen');
      pending = fixFrom(heard, expected);
      phase = 'heard';
    } catch (e) {
      message = String(e);
      phase = 'error';
    }
  }

  async function keep(): Promise<void> {
    if (!pending) return;
    form.s.voice.fixes = addFix(form.s.voice.fixes, pending);
    await save();
    const learned = `Aprendido: cuando oiga «${pending.heard}», entiendo «${pending.meant}»`;
    next();
    message = learned;
  }

  function next(): void {
    custom = '';
    index = (index + 1) % TRAIN_PHRASES.length;
    phase = 'idle';
    pending = null;
    message = '';
  }

  async function removeFix(i: number): Promise<void> {
    form.s.voice.fixes = form.s.voice.fixes.filter((_, j) => j !== i);
    await save();
  }

  async function addWord(): Promise<void> {
    const w = newWord.trim().slice(0, 60);
    if (!w || form.s.voice.words.some((x) => x.toLowerCase() === w.toLowerCase())) return;
    form.s.voice.words = [...form.s.voice.words, w].slice(-MAX_WORDS);
    newWord = '';
    await save();
  }

  async function removeWord(i: number): Promise<void> {
    form.s.voice.words = form.s.voice.words.filter((_, j) => j !== i);
    await save();
  }
</script>

<h3>Entrenar a Nala</h3>
<p class="note">
  Lee la frase en voz alta como hablas normalmente. Nala te enseña lo que oyó; si se equivocó, guarda la
  corrección y la próxima vez lo entiende. El audio nunca se guarda: solo las correcciones que tú confirmas.
</p>

{#if !groq}
  <p class="warn">Para entrenar necesito tu clave de Groq e internet (pégala en «Pregúntale a Nala»).</p>
{:else}
  <div class="card">
    <div class="phrase">«{expected}»</div>
    <input class="custom" placeholder="O escribe otra frase que suelas decir" bind:value={custom} maxlength="80" />
    <div class="buttons">
      <button class="primary" onclick={listen} disabled={phase === 'listening'}>
        {phase === 'listening' ? '🎙️ Escuchando… habla y haz una pausa' : '🎙️ Leer en voz alta'}
      </button>
      <button onclick={next} disabled={phase === 'listening'}>Otra frase</button>
    </div>
    {#if phase === 'heard'}
      <div class="heard">Oí: «{heard}»</div>
      {#if pending}
        <div class="fix">
          Cuando oiga «<b>{pending.heard}</b>», entender «<b>{pending.meant}</b>»
          <button class="primary" onclick={keep}>Guardar corrección</button>
        </div>
      {:else}
        <div class="ok">✓ Te entendí perfecto</div>
      {/if}
    {/if}
    {#if message}<div class={phase === 'error' ? 'err' : 'ok'}>{message}</div>{/if}
  </div>
{/if}

{#if form.s.voice.fixes.length}
  <h4>Lo que aprendió ({form.s.voice.fixes.length})</h4>
  <ul class="list">
    {#each form.s.voice.fixes as f, i (f.heard + i)}
      <li><span>«{f.heard}» → «{f.meant}»</span><button class="x" aria-label="Olvidar" onclick={() => removeFix(i)}>✕</button></li>
    {/each}
  </ul>
{/if}

<h4>Mis palabras</h4>
<p class="note">Nombres que Nala debe esperar: artistas, contactos, apps, lugares («Diomedes», «Martina», «Soledad»).</p>
<div class="add">
  <input placeholder="Añade una palabra" bind:value={newWord} maxlength="60" onkeydown={(e) => e.key === 'Enter' && addWord()} />
  <button onclick={addWord}>Añadir</button>
</div>
{#if form.s.voice.words.length}
  <div class="chips">
    {#each form.s.voice.words as w, i (w)}
      <span class="chip">{w}<button class="x" aria-label="Quitar {w}" onclick={() => removeWord(i)}>✕</button></span>
    {/each}
  </div>
{/if}

<style>
  h3 { margin: 22px 0 4px; font-size: 15px; }
  h4 { margin: 16px 0 6px; font-size: 13px; opacity: 0.85; }
  .note { font-size: 12px; opacity: 0.7; line-height: 1.5; margin: 0 0 8px; }
  .warn { font-size: 12px; color: #ffd60a; }
  .card { background: rgba(255, 255, 255, 0.06); border-radius: 12px; padding: 14px; display: flex; flex-direction: column; gap: 10px; }
  .phrase { font-size: 18px; font-weight: 600; }
  .custom { width: 100%; box-sizing: border-box; }
  .buttons { display: flex; gap: 8px; flex-wrap: wrap; }
  .primary { background: #bf5af2; color: #fff; border: 0; }
  .heard { font-size: 13px; opacity: 0.9; }
  .fix { font-size: 13px; display: flex; align-items: center; gap: 10px; flex-wrap: wrap; }
  .ok { color: #30d158; font-size: 13px; }
  .err { color: #ff6b6b; font-size: 13px; }
  .list { list-style: none; padding: 0; margin: 0; font-size: 13px; }
  .list li { display: flex; justify-content: space-between; align-items: center; padding: 4px 0; }
  .add { display: flex; gap: 8px; }
  .chips { display: flex; flex-wrap: wrap; gap: 6px; margin-top: 8px; }
  .chip { background: rgba(255, 255, 255, 0.1); border-radius: 999px; padding: 3px 4px 3px 10px; font-size: 12px; display: inline-flex; align-items: center; gap: 4px; }
  .x { background: none; border: 0; color: inherit; opacity: 0.6; cursor: pointer; padding: 0 4px; }
  .x:hover { opacity: 1; }
</style>

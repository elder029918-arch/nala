<script lang="ts">
  import { onMount } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import Row from '../Row.svelte';
  import { form, save } from '../controls.svelte';
  import { AI_MODELS } from '../../lib/settings';

  let hasKey = $state(false);
  let key = $state('');
  let status = $state<{ text: string; error: boolean } | null>(null);
  let busy = $state(false);

  async function refresh() {
    const s = await invoke<{ hasKey: boolean }>('ai_status').catch(() => null);
    hasKey = !!s?.hasKey;
  }
  onMount(refresh);

  async function saveKey() {
    if (!key.trim()) return;
    busy = true;
    status = { text: 'Comprobando tu clave…', error: false };
    try {
      status = { text: await invoke<string>('ai_set_key', { key }), error: false };
      key = '';
    } catch (e) {
      status = { text: String(e), error: true };
    }
    busy = false;
    refresh();
  }
  async function clearKey() {
    await invoke('ai_clear_key').catch(() => {});
    status = { text: 'Clave quitada', error: false };
    refresh();
  }
</script>

<h2>Pregúntale a Nala</h2>
<Row label="Atajo" hint="Abre el chat desde cualquier sitio">
  <kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>Espacio</kbd>
</Row>
<Row label="Proveedor" hint="«Prueba» responde sin red para probar el chat">
  <select bind:value={form.s.ai.provider} onchange={save}>
    <option value="groq">Groq</option>
    <option value="mock">Prueba (sin red)</option>
  </select>
</Row>
<Row label="Clave de Groq" hint={hasKey ? 'Guardada y cifrada en este PC' : 'Se guarda cifrada solo para tu usuario de Windows'}>
  <input type="password" placeholder={hasKey ? '••••••••' : 'gsk_…'} bind:value={key} autocomplete="off" />
  <button onclick={saveKey} disabled={busy || !key.trim()}>Guardar</button>
  {#if hasKey}<button onclick={clearKey}>Quitar clave</button>{/if}
</Row>
{#if status}<p class="status" class:err={status.error}>{status.text}</p>{/if}
<Row label="Modelo" hint="Modelos de Groq">
  <select bind:value={form.s.ai.model} onchange={save}>
    {#each AI_MODELS as m (m)}<option value={m}>{m}</option>{/each}
  </select>
</Row>
<p class="note">Las matemáticas (<code>12 × 7 =</code>) funcionan sin conexión. Las divisas (<code>100 usd a mxn =</code>) usan Frankfurter u open.er-api.com. La conexión con Groq se completa en <code>src-tauri/src/ai/groq.rs</code>.</p>

<style>
  kbd { border: 1px solid rgba(127, 127, 127, 0.5); border-radius: 4px; padding: 0 5px; font-size: 12px; }
  .status { font-size: 12px; opacity: 0.8; margin: -4px 0 10px; }
  .err { color: #ff8a7a; opacity: 1; }
  .note { font-size: 12px; opacity: 0.7; margin-top: 14px; line-height: 1.5; }
  code { font-size: 11px; }
</style>

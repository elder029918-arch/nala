<script lang="ts">
  import { onMount } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import Row from '../Row.svelte';
  import { form, save } from '../controls.svelte';

  let languages = $state<string[] | null>(null);
  let cleared = $state(false);
  onMount(() => {
    invoke<string[]>('ocr_languages').then((l) => (languages = l)).catch(() => (languages = []));
  });
  function clear() {
    invoke('clipboard_clear').then(() => (cleared = true)).catch(() => {});
  }
</script>

<h2>Estantería y OCR</h2>
<Row label="Vaciar la estantería al iniciar" hint="Empieza cada sesión con la estantería limpia">
  <input type="checkbox" bind:checked={form.s.shelf.clearOnStart} onchange={save} />
</Row>
<Row label="Historial del portapapeles" hint="Guarda los últimos 50 textos que copies (no los de gestores de contraseñas)">
  <input type="checkbox" bind:checked={form.s.clipboard.enabled} onchange={save} />
</Row>
<Row label="Recordar tras reiniciar" hint="Guarda el historial solo en este PC; al apagarlo se borra el archivo">
  <input type="checkbox" bind:checked={form.s.clipboard.remember} onchange={save} disabled={!form.s.clipboard.enabled} />
</Row>
<Row label="Borrar historial" hint="Quita todos los textos guardados">
  <button onclick={clear}>{cleared ? 'Borrado' : 'Borrar'}</button>
</Row>

<h3>OCR</h3>
<Row label="Atajo" hint="Elige un área de la pantalla y su texto se copia, sin conexión">
  <kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>T</kbd>
</Row>
<Row label="Idiomas de reconocimiento" hint="Los que tiene instalados Windows">
  {#if languages === null}
    <span>…</span>
  {:else if languages.length}
    <span>{languages.join(', ')}</span>
  {:else}
    <span class="warn">Ninguno. Instala un idioma con reconocimiento de texto en Configuración → Hora e idioma → Idioma y región.</span>
  {/if}
</Row>

<style>
  kbd { border: 1px solid rgba(127, 127, 127, 0.5); border-radius: 4px; padding: 0 5px; font-size: 12px; }
  .warn { color: #ff8a7a; font-size: 12px; }
  h3 { margin: 16px 0 6px; font-size: 14px; }
</style>

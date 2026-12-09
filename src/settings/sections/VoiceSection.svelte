<script lang="ts">
  import { onMount } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import Row from '../Row.svelte';
  import VoiceTraining from './VoiceTraining.svelte';
  import { form, save } from '../controls.svelte';

  type Speech = 'ok' | 'noSpanish' | 'noMic';
  type Wake = { state: 'off' | 'listening' | 'noSpanish' | 'error'; lang: string | null; heard: string | null; accepted: boolean };
  type Status = { speech: Speech; groq: boolean; wake: Wake };
  let status = $state<Status | null>(null);
  const refresh = async () => (status = await invoke<Status>('voice_status').catch(() => null));
  onMount(() => {
    void refresh();
    // Para ver en vivo si oye «oye Nala» mientras pruebas.
    const t = setInterval(refresh, 2000);
    return () => clearInterval(t);
  });

  function wakeHint(w: Wake | undefined): string {
    if (!w) return 'Comprobando…';
    const base = {
      off: 'Apagada',
      listening: `Escuchando (reconocedor ${w.lang ?? 'de Windows'}). Di «Nala» (o «oye Nala») y luego la orden`,
      noSpanish: 'Falta el paquete de voz en español de Windows',
      error: 'Windows no dejó usar el micrófono para escuchar',
    }[w.state];
    if (!w.heard || w.state !== 'listening') return base;
    return `${base}. Última vez oí «${w.heard}»${w.accepted ? ' ✓' : ' (no estaba seguro, la ignoré)'}`;
  }

  const SHORTCUTS = [
    { value: 'Ctrl+Space', label: 'Ctrl + Espacio' },
    { value: 'Ctrl+Shift+Space', label: 'Ctrl + Mayús + Espacio' },
    { value: 'Ctrl+Alt+KeyV', label: 'Ctrl + Alt + V' },
  ];
  const SPEECH: Record<Speech, string> = {
    ok: 'Listo: entiende español sin internet',
    noSpanish: 'Falta el paquete de voz en español',
    noMic: 'No encuentro un micrófono',
  };
</script>

<h2>Voz</h2>
<Row label="Hablar con Nala" hint="Abre apps, controla la música y el volumen, o pregunta lo que quieras">
  <input type="checkbox" bind:checked={form.s.voice.enabled} onchange={save} />
</Row>
<Row label="Atajo (mantener pulsado)" hint="Mantén las teclas, habla y suelta">
  <select bind:value={form.s.voice.shortcut} onchange={save} disabled={!form.s.voice.enabled}>
    {#each SHORTCUTS as s (s.value)}<option value={s.value}>{s.label}</option>{/each}
  </select>
</Row>
{#if form.s.voice.shortcut === 'Ctrl+Space'}
  <p class="warn">En VS Code y otros editores, Ctrl + Espacio es el autocompletado, y en algunos teclados cambia el idioma. Nala lo usa en todo el sistema; si te estorba, elige otro atajo.</p>
{/if}
<Row label="«Nala» / «Oye Nala»" hint={form.s.voice.wakeWord && form.s.voice.enabled ? wakeHint(status?.wake) : 'Escucha solo esa frase, en este PC y sin internet'}>
  <input type="checkbox" bind:checked={form.s.voice.wakeWord} onchange={save} disabled={!form.s.voice.enabled} />
</Row>
<Row label="Nala te contesta en voz alta" hint="Cuando le hablas, te dice lo que hizo o te lee la respuesta (voz de Windows, sin internet)">
  <input type="checkbox" bind:checked={form.s.voice.speak} onchange={save} disabled={!form.s.voice.enabled} />
</Row>
{#if status?.wake.lang?.toLowerCase() === 'es-es'}
  <p class="note tight">
    Tu Windows solo tiene el español de España para voz. Para que te entienda y te hable con acento latino, instala
    «Español (México)» en Configuración → Hora e idioma → Idioma y región, con la opción de voz, y reinicia Nala.
    <button class="link" onclick={() => invoke('voice_open_speech_settings')}>Abrir Configuración de voz</button>
  </p>
{/if}
<Row label="Reconocimiento sin internet" hint={status ? SPEECH[status.speech] : 'Comprobando…'}>
  {#if status && status.speech === 'noSpanish'}
    <button onclick={() => invoke('voice_open_speech_settings')}>Instalar paquete de voz</button>
  {:else if status?.speech === 'ok'}
    <span class="ok">✓</span>
  {/if}
</Row>
{#if status && status.speech === 'noSpanish'}
  <p class="note">Configuración → Hora e idioma → Voz → Agregar idiomas → Español. Después reinicia Nala.</p>
{/if}
<p class="note">
  {#if status?.groq}
    Con internet, tu voz se transcribe con Groq Whisper (el audio solo vive en memoria; nunca se guarda).
  {:else}
    Sin clave de Groq, Nala entiende órdenes fijas sin internet. Pega tu clave en «Pregúntale a Nala» para entender cualquier frase.
  {/if}
  Ejemplos: «ábreme Spotify», «cierra Chrome», «pásala», «bájale», «ponme música de Diomedes», «pon La gota fría en YouTube Music».
</p>

<VoiceTraining groq={status?.groq ?? false} />

<style>
  .warn { font-size: 12px; color: #ffd60a; opacity: 0.9; margin: -4px 0 10px; line-height: 1.5; }
  .note { font-size: 12px; opacity: 0.7; margin-top: 12px; line-height: 1.5; }
  .ok { color: #30d158; font-weight: 700; }
  .tight { margin: -4px 0 10px; }
  .link { background: none; border: none; color: #0a84ff; padding: 0; cursor: pointer; font: inherit; text-decoration: underline; }
</style>

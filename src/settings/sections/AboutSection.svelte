<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { onMount } from 'svelte';
  import Row from '../Row.svelte';

  let version = $state('');
  let enabled = $state(false);
  let status = $state('');

  onMount(async () => {
    const st = await invoke<{ enabled: boolean; current: string }>('updates_status').catch(() => null);
    if (st) ({ current: version, enabled } = st);
  });

  async function check() {
    status = 'Comprobando…';
    try {
      const u = await invoke<{ version: string } | null>('updates_check');
      status = u ? `Nala ${u.version} está lista: ábrela desde el notch` : 'Tienes la última versión';
    } catch (e) {
      status = String(e);
    }
  }
</script>

<h2>Acerca de</h2>
<Row label="Versión" hint="Nala para Windows">
  <strong>{version || '—'}</strong>
</Row>
<Row label="Actualizaciones" hint={enabled ? 'Desde las releases de GitHub, con firma verificada' : 'Se activan cuando generes la clave del updater (ver README)'}>
  <button disabled={!enabled} onclick={check}>Buscar actualizaciones</button>
</Row>
{#if status}<p class="status">{status}</p>{/if}
<h3>Créditos</h3>
<ul>
  <li>LRCLIB (lrclib.net): letras sincronizadas</li>
  <li>Open-Meteo (open-meteo.com): clima</li>
  <li>Frankfurter (frankfurter.dev) y open.er-api.com: divisas</li>
</ul>
<p class="by">Hecha por y para Elder.</p>

<style>
  .status { font-size: 12px; opacity: 0.75; }
  ul { font-size: 13px; line-height: 1.7; }
  .by { font-size: 12px; opacity: 0.6; }
</style>

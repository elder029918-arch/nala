<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import Row from '../Row.svelte';
  import { form, save } from '../controls.svelte';
  import type { Location } from '../../lib/settings';

  let query = $state('');
  let results = $state<Location[]>([]);
  let status = $state('');
  let timer: ReturnType<typeof setTimeout> | undefined;

  function search() {
    clearTimeout(timer);
    const q = query.trim();
    if (q.length < 2) {
      results = [];
      status = '';
      return;
    }
    timer = setTimeout(async () => {
      status = 'Buscando…';
      try {
        results = await invoke<Location[]>('weather_search', { query: q });
        status = results.length ? '' : 'No encontré esa ciudad';
      } catch (e) {
        results = [];
        status = String(e);
      }
    }, 400);
  }

  async function choose(l: Location) {
    form.s.location = l;
    results = [];
    query = '';
    status = '';
    await save();
  }

  async function locate() {
    status = 'Pidiendo tu ubicación a Windows…';
    try {
      const timezone = Intl.DateTimeFormat().resolvedOptions().timeZone;
      await choose(await invoke<Location>('locate_me', { timezone }));
    } catch (e) {
      status = String(e);
    }
  }
</script>

<h2>Clima</h2>
<p class="note">La ubicación la usan el clima, las horas de oración y los widgets. Solo Open-Meteo la recibe, redondeada (~1 km).</p>
<Row label="Ubicación" hint={form.s.location ? `${form.s.location.country || ''} · ${form.s.location.timezone}` : 'Sin elegir'}>
  <strong>{form.s.location?.name ?? '—'}</strong>
</Row>
<Row label="Buscar ciudad" hint="Escribe al menos 2 letras">
  <input type="text" placeholder="Madrid, Lima…" bind:value={query} oninput={search} />
</Row>
{#if results.length}
  <ul class="results">
    {#each results as r (r.lat + ',' + r.lon)}
      <li><button onclick={() => choose(r)}>{r.name}{r.country ? `, ${r.country}` : ''} <small>{r.timezone}</small></button></li>
    {/each}
  </ul>
{/if}
<Row label="Usar mi ubicación" hint="La posición aproximada de Windows">
  <button onclick={locate}>Usar mi ubicación</button>
</Row>
{#if status}<p class="status">{status}</p>{/if}
<Row label="Unidad" hint="Temperatura">
  <select bind:value={form.s.weather.unit} onchange={save}>
    <option value="c">°C</option>
    <option value="f">°F</option>
  </select>
</Row>

<style>
  .note, .status { font-size: 12px; opacity: 0.75; margin: 4px 0 10px; }
  .results { list-style: none; padding: 0; margin: 0 0 10px; display: flex; flex-direction: column; gap: 4px; }
  .results button { width: 100%; text-align: left; }
  small { opacity: 0.6; margin-left: 6px; }
</style>

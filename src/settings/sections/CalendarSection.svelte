<script lang="ts">
  import { onMount } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { listen } from '@tauri-apps/api/event';
  import Row from '../Row.svelte';
  import { form, save } from '../controls.svelte';

  let error = $state<string | null>(null);
  let count = $state(0);
  onMount(() => {
    type P = { events: unknown[]; error: string | null };
    const apply = (p: P) => { error = p.error; count = p.events.length; };
    invoke<P>('calendar_events').then(apply).catch(() => {});
    const un = listen<P>('nala://calendar', (e) => apply(e.payload));
    return () => { un.then((f) => f()); };
  });
</script>

<h2>Calendario</h2>
<Row label="Enlace iCal" hint="Google: Configuración → tu calendario → Dirección secreta en formato iCal">
  <input type="password" placeholder="https://… .ics" bind:value={form.s.calendar.icalUrl} onchange={save} autocomplete="off" />
</Row>
{#if form.s.calendar.icalUrl}
  <p class="status" class:err={!!error}>{error ?? `${count} eventos cargados`}</p>
{/if}
<Row label="La semana empieza" hint="Primer día en la vista de mes y semana">
  <select bind:value={form.s.calendar.weekStart} onchange={save}>
    <option value="monday">Lunes</option>
    <option value="sunday">Domingo</option>
  </select>
</Row>
<Row label="Avisar antes de un evento" hint="Minutos antes (0 = al empezar)">
  <input type="number" min="0" max="120" bind:value={form.s.calendar.reminderMin} onchange={save} /> min
</Row>

<style>
  .status { font-size: 12px; opacity: 0.75; margin: -4px 0 10px; }
  .err { color: #ff8a7a; opacity: 1; }
</style>

<script lang="ts">
  import Row from '../Row.svelte';
  import { form, save } from '../controls.svelte';
  import type { WidgetKind } from '../../lib/settings';

  const KINDS: { id: WidgetKind; label: string }[] = [
    { id: 'sky', label: 'Cielo (fecha y clima)' },
    { id: 'battery', label: 'Batería' },
    { id: 'water', label: 'Agua de hoy' },
    { id: 'tasks', label: 'Tareas de hoy' },
    { id: 'week', label: 'Esta semana' },
    { id: 'prayer', label: 'Próxima oración' },
    { id: 'focus', label: 'Foco de hoy' },
    { id: 'clocks', label: 'Reloj mundial' },
    { id: 'moon', label: 'Fase lunar' },
    { id: 'countdown', label: 'Cuenta atrás' },
  ];
  const zones: string[] = (Intl as unknown as { supportedValuesOf?: (k: string) => string[] }).supportedValuesOf?.('timeZone') ?? [];
</script>

<h2>Widgets</h2>
<Row label="Widget 1" hint="Izquierda">
  <select bind:value={form.s.widgets.slots[0]} onchange={save}>
    {#each KINDS as k (k.id)}<option value={k.id}>{k.label}</option>{/each}
  </select>
</Row>
<Row label="Widget 2" hint="Derecha">
  <select bind:value={form.s.widgets.slots[1]} onchange={save}>
    {#each KINDS as k (k.id)}<option value={k.id}>{k.label}</option>{/each}
  </select>
</Row>
<datalist id="zones">{#each zones as z (z)}<option value={z}></option>{/each}</datalist>
<Row label="Reloj mundial 1" hint="Zona horaria, p. ej. America/Lima">
  <input type="text" list="zones" bind:value={form.s.widgets.clocks[0]} onchange={save} />
</Row>
<Row label="Reloj mundial 2" hint="Zona horaria">
  <input type="text" list="zones" bind:value={form.s.widgets.clocks[1]} onchange={save} />
</Row>
<Row label="Cuenta atrás" hint="Hasta qué fecha">
  <select bind:value={form.s.widgets.countdown.target} onchange={save}>
    <option value="newYear">Año Nuevo</option>
    <option value="christmas">Navidad</option>
    <option value="ramadan">Ramadán</option>
    <option value="eidFitr">Eid al-Fitr</option>
    <option value="eidAdha">Eid al-Adha</option>
    <option value="custom">Fecha propia</option>
  </select>
</Row>
{#if form.s.widgets.countdown.target === 'custom'}
  <Row label="Fecha" hint="Si ya pasó, cuenta hasta el año siguiente">
    <input type="date" bind:value={form.s.widgets.countdown.date} onchange={save} />
  </Row>
  <Row label="Nombre" hint="Lo que se muestra en el widget">
    <input type="text" maxlength="40" bind:value={form.s.widgets.countdown.label} onchange={save} />
  </Row>
{/if}

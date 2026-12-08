<script lang="ts">
  import Row from '../Row.svelte';
  import { form, save } from '../controls.svelte';
</script>

<h2>Agua</h2>
<Row label="Recordatorios de agua" hint="Te avisa a lo largo del día">
  <input type="checkbox" bind:checked={form.s.water.enabled} onchange={save} />
</Row>
<Row label="Meta diaria" hint="Entre 1500 y 3000 ml">
  <input type="number" min="1500" max="3000" step="100" bind:value={form.s.water.goalMl} onchange={save} /> ml
</Row>
<Row label="Tamaño de la botella" hint="Lo que suma cada toque">
  <input type="number" min="100" max="2000" step="50" bind:value={form.s.water.bottleMl} onchange={save} /> ml
</Row>
<Row label="Desde" hint="Hora del primer aviso">
  <input type="number" min="0" max="23" bind:value={form.s.water.startHour} onchange={save} /> h
</Row>
<Row label="Hasta" hint="Hora del último aviso">
  <input type="number" min="1" max="24" bind:value={form.s.water.endHour} onchange={save} /> h
</Row>

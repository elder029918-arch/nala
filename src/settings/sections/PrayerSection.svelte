<script lang="ts">
  import Row from '../Row.svelte';
  import { form, save } from '../controls.svelte';
  import { PRAYER_METHODS } from '../../features/prayer/times';
</script>

<h2>Oración</h2>
<p class="note">Las horas se calculan en este PC, sin conexión, con la ubicación de Clima. Activa la página en Ajustes → Páginas: con ella apagada no hay avisos ni pausa de música.</p>
<Row label="Método" hint="Según tu país o mezquita">
  <select bind:value={form.s.prayer.method} onchange={save}>
    {#each PRAYER_METHODS as m (m.id)}<option value={m.id}>{m.label}</option>{/each}
  </select>
</Row>
<Row label="Asr" hint="Escuela para la hora de Asr">
  <select bind:value={form.s.prayer.asr} onchange={save}>
    <option value="shafi">Shafi, Maliki, Hanbali</option>
    <option value="hanafi">Hanafi</option>
  </select>
</Row>
<Row label="Aviso" hint="Fajr, Dhuhr, Asr, Maghrib e Isha">
  <select bind:value={form.s.prayer.remind} onchange={save}>
    <option value="atTime">A la hora</option>
    <option value="tenBefore">10 min antes</option>
    <option value="off">No avisar</option>
  </select>
</Row>
<Row label="Sonido" hint="Un tono con el aviso">
  <input type="checkbox" bind:checked={form.s.prayer.sound} onchange={save} />
</Row>
<Row label="Pausar la música" hint="A la hora de la oración, si está sonando">
  <input type="checkbox" bind:checked={form.s.prayer.pauseMusic} onchange={save} />
</Row>

<style>
  .note { font-size: 12px; opacity: 0.75; margin: 4px 0 10px; }
</style>

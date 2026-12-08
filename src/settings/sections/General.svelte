<script lang="ts">
  import Row from '../Row.svelte';
  import { form, save } from '../controls.svelte';
</script>

<h2>General</h2>
<Row label="Iniciar con Windows" hint="Nala se abre sola cada vez que entras">
  <input type="checkbox" bind:checked={form.s.startWithWindows} onchange={save} />
</Row>
<Row label="Tu nombre" hint="La mascota te saluda con él">
  <input type="text" maxlength="24" bind:value={form.s.userName} onchange={save} />
</Row>
<Row label="Fecha y hora" hint="El reloj junto al anillo de estado">
  <input type="checkbox" bind:checked={form.s.showClock} onchange={save} />
</Row>
<Row label="Iconos de página" hint="Muestra el icono al pasar por los puntos de página">
  <input type="checkbox" bind:checked={form.s.pageIcons} onchange={save} />
</Row>
<Row label="Sonidos de recordatorio" hint="Un tono suave con cada aviso">
  <input type="checkbox" bind:checked={form.s.reminderSounds} onchange={save} />
</Row>

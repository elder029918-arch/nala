<script lang="ts">
  import Row from '../Row.svelte';
  import Segmented from '../Segmented.svelte';
  import { form, save } from '../controls.svelte';
  import type { NotchSize } from '../../lib/settings';

  const SIZES: { value: NotchSize; label: string }[] = [
    { value: 'auto', label: 'Auto' },
    { value: 'small', label: '100 %' },
    { value: 'medium', label: '115 %' },
    { value: 'large', label: '130 %' },
    { value: 'extraLarge', label: '150 %' },
  ];
</script>

<h2>General</h2>
<h3>Inicio</h3>
<Row label="Iniciar con Windows" hint="Nala se abre sola cada vez que entras">
  <input type="checkbox" bind:checked={form.s.startWithWindows} onchange={save} />
</Row>

<h3>Notch</h3>
<Row label="Tamaño" hint="Qué tan grande se ve el notch" stack>
  <Segmented label="Tamaño del notch" options={SIZES} bind:value={form.s.notchSize} onchange={save} />
</Row>
<Row label="Notch mínimo" hint="Sin nada sonando se esconde y solo aparece con avisos, la batería o la música">
  <input type="checkbox" bind:checked={form.s.minimalNotch} onchange={save} />
</Row>
<Row label="Mascota de Nala" hint="Vive dentro del notch; elige cuál en Mascota">
  <input type="checkbox" bind:checked={form.s.mascot.enabled} onchange={save} />
</Row>
<Row label="Fecha y hora" hint="El reloj junto al anillo de estado">
  <input type="checkbox" bind:checked={form.s.showClock} onchange={save} />
</Row>

<h3>Sonidos</h3>
<Row label="Sonidos de recordatorio" hint="Avisos de Pomodoro, Tareas y Agua">
  <input type="checkbox" bind:checked={form.s.reminderSounds} onchange={save} />
</Row>

<h3>Pantalla completa</h3>
<Row label="Ocultar en pantalla completa" hint="Juegos, videos y presentaciones que llenan la pantalla">
  <input type="checkbox" bind:checked={form.s.hideInFullscreen} onchange={save} />
</Row>

<h3>Tú</h3>
<Row label="Tu nombre" hint="La mascota te saluda con él">
  <input type="text" maxlength="24" bind:value={form.s.userName} onchange={save} />
</Row>
<Row label="Iconos de página" hint="Muestra el icono al pasar por los puntos de página">
  <input type="checkbox" bind:checked={form.s.pageIcons} onchange={save} />
</Row>

<script lang="ts">
  import Row from '../Row.svelte';
  import { form, save } from '../controls.svelte';
</script>

<h2>HUD y avisos</h2>
<p class="hint">Aparecen en el notch junto a los indicadores de Windows. Nunca sobre apps a pantalla completa.</p>
<Row label="Volumen"><input type="checkbox" bind:checked={form.s.hud.volume} onchange={save} /></Row>
<Row label="Brillo" hint="Solo en pantallas que lo permiten"><input type="checkbox" bind:checked={form.s.hud.brightness} onchange={save} /></Row>
<Row label="Bloq Mayús"><input type="checkbox" bind:checked={form.s.hud.capsLock} onchange={save} /></Row>
<Row label="Idioma del teclado"><input type="checkbox" bind:checked={form.s.hud.keyboardLayout} onchange={save} /></Row>
<Row label="Batería" hint="Baja, crítica, cargador conectado o desconectado, llena"><input type="checkbox" bind:checked={form.s.hud.battery} onchange={save} /></Row>
<Row label="Wi‑Fi e internet"><input type="checkbox" bind:checked={form.s.hud.wifi} onchange={save} /></Row>
<Row label="Auriculares Bluetooth"><input type="checkbox" bind:checked={form.s.hud.bluetooth} onchange={save} /></Row>

<style>
  .hint { opacity: 0.6; font-size: 13px; margin: 0 0 8px; }
</style>

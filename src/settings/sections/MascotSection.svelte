<script lang="ts">
  import Row from '../Row.svelte';
  import { form, save } from '../controls.svelte';
</script>

<h2>Mascota</h2>
<Row label="Mascota activada" hint="Una cachorrita golden que vive en el notch">
  <input type="checkbox" bind:checked={form.s.mascot.enabled} onchange={save} />
</Row>
<fieldset disabled={!form.s.mascot.enabled}>
  <Row label="Dentro del notch" hint="Acostada con los ojos abiertos mientras usas el PC; se duerme cuando dejas el teclado y el mouse">
    <input type="checkbox" bind:checked={form.s.mascot.inNotch} onchange={save} />
  </Row>
  <Row label="Asomarse tras" hint="Minutos sin teclado ni ratón">
    <input type="number" min="1" max="10" bind:value={form.s.mascot.idleMinutes} onchange={save} />
  </Row>
  <Row label="Saludar al iniciar">
    <input type="checkbox" bind:checked={form.s.mascot.greetOnStart} onchange={save} />
  </Row>
  <Row label="Asomarse cuando no estás">
    <input type="checkbox" bind:checked={form.s.mascot.peekWhenAway} onchange={save} />
  </Row>
  <Row label="Dormirse si tardas mucho" hint="Tras 10 minutos fuera">
    <input type="checkbox" bind:checked={form.s.mascot.sleepWhenLongAway} onchange={save} />
  </Row>
  <Row label="Saludar cuando vuelves">
    <input type="checkbox" bind:checked={form.s.mascot.waveOnReturn} onchange={save} />
  </Row>
  <Row label="Reaccionar a la batería" hint="Al enchufar, desenchufar y con la batería llena">
    <input type="checkbox" bind:checked={form.s.mascot.batteryReactions} onchange={save} />
  </Row>
  <Row label="Reaccionar a lo que hace Nala" hint="Te escucha, celebra, se pone triste si algo falla, atrapa archivos y baila con la música">
    <input type="checkbox" bind:checked={form.s.mascot.nalaReactions} onchange={save} />
  </Row>
</fieldset>

<style>
  fieldset { border: 0; margin: 0; padding: 0; }
  fieldset:disabled { opacity: 0.45; }
</style>

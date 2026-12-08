<script lang="ts">
  import Row from '../Row.svelte';
  import { form, save } from '../controls.svelte';
</script>

<h2>Pomodoro</h2>
<Row label="Foco" hint="Minutos de trabajo concentrado">
  <input type="number" min="1" max="120" bind:value={form.s.pomodoro.focusMin} onchange={save} />
</Row>
<Row label="Descanso corto" hint="Minutos entre sesiones">
  <input type="number" min="1" max="60" bind:value={form.s.pomodoro.shortMin} onchange={save} />
</Row>
<Row label="Descanso largo" hint="Minutos al terminar una ronda">
  <input type="number" min="1" max="60" bind:value={form.s.pomodoro.longMin} onchange={save} />
</Row>
<Row label="Sesiones por ronda" hint="Cuántos focos antes del descanso largo">
  <input type="number" min="2" max="8" bind:value={form.s.pomodoro.sessionsPerRound} onchange={save} />
</Row>

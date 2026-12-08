<script lang="ts">
  import Row from '../Row.svelte';
  import { form, save } from '../controls.svelte';
</script>

<h2>Tareas</h2>
<Row label="Avisar antes del final" hint="Recordatorio antes de que termine una tarea con hora">
  <select bind:value={form.s.todo.reminderLeadMin} onchange={save}>
    <option value={5}>5 min</option>
    <option value={10}>10 min</option>
    <option value={15}>15 min</option>
  </select>
</Row>

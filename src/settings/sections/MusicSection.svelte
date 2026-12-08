<script lang="ts">
  import Row from '../Row.svelte';
  import { form, save } from '../controls.svelte';
</script>

<h2>Música y letras</h2>
<Row label="Mostrar lo que suena" hint="Spotify, navegadores y otras apps con controles multimedia">
  <input type="checkbox" bind:checked={form.s.music.enabled} onchange={save} />
</Row>
<Row label="Letras sincronizadas" hint="Desde LRCLIB (necesita internet la primera vez)">
  <input type="checkbox" bind:checked={form.s.music.lyrics} onchange={save} />
</Row>
<Row label="Píldora de letra" hint="La línea actual en el notch cerrado">
  <input type="checkbox" bind:checked={form.s.music.lyricsPill} onchange={save} disabled={!form.s.music.lyrics} />
</Row>
<Row label="Mostrar letras antes" hint="Adelanta cada línea para leerla a tiempo">
  <select bind:value={form.s.music.lyricsLeadMs} onchange={save}>
    <option value={0}>0 s</option>
    <option value={300}>0,3 s</option>
    <option value={600}>0,6 s</option>
    <option value={1000}>1 s</option>
  </select>
</Row>

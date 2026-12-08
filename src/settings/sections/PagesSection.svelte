<script lang="ts">
  import { form, save } from '../controls.svelte';
  import { moveEntry } from '../../pages/order';
  import { PAGE_META } from '../../pages/meta';

  let dragFrom = $state<number | null>(null);

  // Las páginas conocidas que aún no están en los ajustes se muestran al final.
  $effect(() => {
    const missing = Object.keys(PAGE_META).filter((id) => !form.s.pages.some((p) => p.id === id));
    if (missing.length) form.s.pages = [...form.s.pages, ...missing.map((id) => ({ id, enabled: true }))];
  });

  function move(from: number, to: number): void {
    if (to < 0 || to >= form.s.pages.length || from === to) return;
    form.s.pages = moveEntry($state.snapshot(form.s.pages), from, to);
    save();
  }
</script>

<h2>Páginas</h2>
<p class="hint">El notch muestra estas páginas en este orden. Arrastra para reordenar.</p>
<ul>
  {#each form.s.pages as p, i (p.id)}
    {@const meta = PAGE_META[p.id]}
    {#if meta}
      <li
        draggable="true"
        class:dragging={dragFrom === i}
        ondragstart={() => (dragFrom = i)}
        ondragover={(e) => e.preventDefault()}
        ondrop={() => { if (dragFrom !== null) move(dragFrom, i); dragFrom = null; }}
        ondragend={() => (dragFrom = null)}
      >
        <span class="num">{i + 1}</span>
        <span class="icon">{meta.icon}</span>
        <span class="title">{meta.title}</span>
        <button aria-label="Subir" onclick={() => move(i, i - 1)} disabled={i === 0}>↑</button>
        <button aria-label="Bajar" onclick={() => move(i, i + 1)} disabled={i === form.s.pages.length - 1}>↓</button>
        <input type="checkbox" bind:checked={p.enabled} onchange={save} aria-label="Mostrar {meta.title}" />
      </li>
    {/if}
  {/each}
</ul>

<style>
  .hint { opacity: 0.6; font-size: 13px; margin: 0 0 12px; }
  ul { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 6px; }
  li { display: flex; align-items: center; gap: 10px; padding: 10px 12px; background: #1c1c2c; border-radius: 10px; cursor: grab; }
  li.dragging { opacity: 0.5; }
  .num { width: 18px; opacity: 0.5; }
  .title { flex: 1; }
  li button { background: #23233a; color: #ddd; border: 0; border-radius: 6px; width: 26px; height: 26px; cursor: pointer; }
  li button:disabled { opacity: 0.3; cursor: default; }
</style>

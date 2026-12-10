<script lang="ts">
  import type { Snippet } from 'svelte';
  /** `stack`: el control va debajo del texto, a todo el ancho (selectores de botones). */
  let { label, hint = '', stack = false, children }: { label: string; hint?: string; stack?: boolean; children: Snippet } = $props();
</script>

<div class="row" class:stack>
  <div class="label"><span>{label}</span>{#if hint}<small>{hint}</small>{/if}</div>
  <div class="control">{@render children()}</div>
</div>

<style>
  .row { display: flex; align-items: center; justify-content: space-between; gap: 16px; padding: 12px 0; }
  .row.stack { flex-direction: column; align-items: stretch; gap: 10px; }
  .label { display: flex; flex-direction: column; gap: 2px; }
  small { opacity: 0.6; font-size: 12px; }
  .control { flex-shrink: 0; }
</style>

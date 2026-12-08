<script lang="ts">
  import type { Snippet } from 'svelte';
  let { label, hint = '', children }: { label: string; hint?: string; children: Snippet } = $props();
</script>

<div class="row">
  <div class="label"><span>{label}</span>{#if hint}<small>{hint}</small>{/if}</div>
  <div class="control">{@render children()}</div>
</div>

<style>
  .row { display: flex; align-items: center; justify-content: space-between; gap: 16px; padding: 12px 0; border-bottom: 1px solid rgba(255,255,255,0.06); }
  .label { display: flex; flex-direction: column; gap: 2px; }
  small { opacity: 0.6; font-size: 12px; }
  .control { flex-shrink: 0; }
</style>

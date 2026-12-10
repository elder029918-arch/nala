<script lang="ts" generics="T extends string">
  // Selector de botones pegados, estilo macOS.
  let { options, value = $bindable(), onchange, label }: {
    options: { value: T; label: string }[]; value: T; onchange?: () => void; label: string;
  } = $props();
</script>

<div class="seg" role="radiogroup" aria-label={label}>
  {#each options as o (o.value)}
    <button
      type="button"
      class="opt"
      class:on={value === o.value}
      role="radio"
      aria-checked={value === o.value}
      onclick={() => { value = o.value; onchange?.(); }}
    >{o.label}</button>
  {/each}
</div>

<style>
  .seg { display: flex; gap: 2px; padding: 2px; background: #1e1f23; border-radius: 8px; box-shadow: inset 0 0 0 1px #3a3b41; }
  .opt { flex: 1; padding: 5px 8px; border: 0; border-radius: 6px; background: transparent; color: #d6d6dc; font: inherit; font-size: 13px; cursor: pointer; }
  .opt:hover:not(.on) { background: #2f3036; }
  .opt.on { background: #5b5c64; color: #fff; box-shadow: 0 1px 2px rgba(0, 0, 0, 0.35); }
  .opt:focus-visible { outline: 2px solid #0a84ff; outline-offset: 1px; }
</style>

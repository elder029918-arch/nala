<script lang="ts">
  import { onMount } from 'svelte';
  import Notch from './notch/Notch.svelte';
  import { initSettingsStore } from './lib/settings';

  onMount(() => {
    initSettingsStore().catch(() => {});
  });
</script>

<Notch />

<style>
  :global(html), :global(body) {
    margin: 0;
    background: transparent;
    overflow: hidden;
    font-family: 'Segoe UI Variable', 'Segoe UI', sans-serif;
    user-select: none;
  }
</style>

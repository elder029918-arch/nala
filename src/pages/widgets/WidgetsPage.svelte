<script lang="ts">
  import { settings } from '../../lib/settings';
  import Widget from './Widget.svelte';
</script>

<section class="widgets">
  {#each $settings.widgets.slots as kind, i (i)}
    <Widget {kind} />
  {/each}
</section>

<style>
  .widgets { display: flex; gap: 10px; height: 100%; padding-bottom: 10px; box-sizing: border-box; }
</style>

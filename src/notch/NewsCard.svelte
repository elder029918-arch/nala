<script lang="ts">
  import { appVersion, markNewsSeen } from '../features/updates/store';
  import { newsFor } from '../lib/changelog';

  let items = $derived(newsFor($appVersion));
</script>

<div class="card">
  <div class="text">
    <strong>Novedades de Nala {$appVersion}</strong>
    <ul>{#each items as it (it)}<li>{it}</li>{/each}</ul>
  </div>
  <button onclick={(e) => { e.stopPropagation(); markNewsSeen(); }}>Entendido</button>
</div>

<style>
  .card { height: 100%; display: flex; align-items: center; justify-content: space-between; gap: 16px; padding: 0 8px; }
  .text { display: flex; flex-direction: column; gap: 4px; min-width: 0; }
  strong { font-size: 17px; }
  ul { margin: 0; padding-left: 18px; font-size: 12px; opacity: 0.8; display: grid; grid-template-columns: 1fr 1fr; gap: 2px 16px; }
  button { border: 0; border-radius: 999px; padding: 8px 16px; font: inherit; font-size: 13px; font-weight: 600; cursor: pointer; background: #fff; color: #1a1a2e; flex-shrink: 0; }
</style>

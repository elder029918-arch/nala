<script lang="ts">
  import { update, dismissUpdate, installUpdate } from '../features/updates/store';

  let busy = $state(false);
  let error = $state('');

  async function now(e: MouseEvent) {
    e.stopPropagation();
    busy = true;
    error = (await installUpdate()) ?? '';
    busy = false;
  }
</script>

{#if $update}
  <div class="card">
    <div class="text">
      <strong>Nala {$update.version} está lista</strong>
      <span>{error || (busy ? 'Descargando e instalando…' : 'Se instala y Nala se reinicia sola')}</span>
    </div>
    <div class="actions">
      <button class="ghost" disabled={busy} onclick={(e) => { e.stopPropagation(); dismissUpdate(); }}>Después</button>
      <button class="primary" disabled={busy} onclick={now}>Actualizar ahora</button>
    </div>
  </div>
{/if}

<style>
  .card { height: 100%; display: flex; align-items: center; justify-content: space-between; gap: 16px; padding: 0 8px; }
  .text { display: flex; flex-direction: column; gap: 4px; min-width: 0; }
  strong { font-size: 18px; }
  span { font-size: 13px; opacity: 0.7; }
  .actions { display: flex; gap: 8px; flex-shrink: 0; }
  button { border: 0; border-radius: 999px; padding: 8px 16px; font: inherit; font-size: 13px; font-weight: 600; cursor: pointer; }
  button:disabled { opacity: 0.5; cursor: default; }
  .ghost { background: rgba(255, 255, 255, 0.12); color: #fff; }
  .primary { background: #fff; color: #1a1a2e; }
</style>

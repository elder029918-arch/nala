<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import type { Toast } from './toasts';
  let { toast, strip = false }: { toast: Toast; strip?: boolean } = $props();
  // Color del icono según el tipo de aviso (estilo "Negro y color").
  const ACCENT: Record<string, string> = { notif: '#ff453a', reminder: '#ff9f0a' };

  function open(e: MouseEvent) {
    if (!toast.aumid) return;
    e.stopPropagation();
    invoke('notify_open', { aumid: toast.aumid }).catch(() => {});
  }
</script>

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
<div class="toast" class:strip class:link={!!toast.aumid} onclick={open} style:--accent={ACCENT[toast.kind] ?? '#ffffff'}>
  <span class="icon">{toast.icon}</span>
  <span class="text">{toast.text}</span>
  {#if toast.value !== undefined}
    <span class="bar"><span class="fill" style:width="{Math.round(toast.value * 100)}%"></span></span>
  {/if}
</div>

<style>
  .toast { display: flex; align-items: center; gap: 8px; height: 100%; padding: 0 14px; box-sizing: border-box; font-weight: 600; white-space: nowrap; animation: in 0.2s ease both; min-width: 0; max-width: 100%; }
  .toast.strip { position: absolute; top: 6px; left: 50%; transform: translateX(-50%); height: 26px; border-radius: 13px; background: #1c1c1f; font-size: 12px; z-index: 3; }
  .icon { color: var(--accent); }
  .text { overflow: hidden; text-overflow: ellipsis; min-width: 0; }
  .toast.strip { max-width: 90%; }
  .toast.link { cursor: pointer; }
  .bar { flex: 1; min-width: 60px; height: 4px; border-radius: 2px; background: rgba(255,255,255,0.2); overflow: hidden; }
  .fill { display: block; height: 100%; background: #fff; transition: width 0.15s ease; }
  @keyframes in { from { opacity: 0; } to { opacity: 1; } }
</style>

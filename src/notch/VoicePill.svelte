<script lang="ts">
  import type { VoiceView } from '../features/voice/model';
  let { view, strip = false }: { view: VoiceView; strip?: boolean } = $props();
  const ACCENT = '#bf5af2';
  // Cinco barras: la del centro sigue el nivel y las demás lo siguen más suave.
  const SHAPE = [0.45, 0.75, 1, 0.75, 0.45];
  let lv = $derived(Math.min(1, view.level * 6));
  let label = $derived(
    view.state === 'listening' ? 'Escuchando…' : view.state === 'thinking' ? (view.text ? `«${view.text}»` : 'Pensando…') : view.result,
  );
</script>

<div class="voice" class:strip class:err={view.state === 'error'} style:--accent={ACCENT}>
  {#if view.state === 'listening'}
    <span class="bars" aria-hidden="true">
      {#each SHAPE as k, i (i)}<i style:transform="scaleY({0.18 + lv * k * 0.82})"></i>{/each}
    </span>
  {:else if view.state === 'thinking'}
    <span class="dots" aria-hidden="true"><i></i><i></i><i></i></span>
  {:else}
    <span class="icon">{view.state === 'error' ? '!' : '✓'}</span>
  {/if}
  <span class="text">{label}</span>
</div>

<style>
  .voice { display: flex; align-items: center; gap: 9px; height: 100%; padding: 0 14px; box-sizing: border-box; font-weight: 600; white-space: nowrap; min-width: 0; max-width: 100%; animation: in 0.22s cubic-bezier(0.2, 0.9, 0.3, 1.2) both; }
  .voice.strip { position: absolute; top: 6px; left: 50%; transform: translateX(-50%); height: 26px; border-radius: 13px; background: #1c1c1f; font-size: 12px; z-index: 4; max-width: 90%; }
  .text { overflow: hidden; text-overflow: ellipsis; min-width: 0; }
  .icon { color: var(--accent); font-weight: 800; }
  .err .icon { color: #ff453a; }
  .bars { display: inline-flex; align-items: center; gap: 2px; height: 14px; }
  .bars i { display: block; width: 3px; height: 14px; border-radius: 2px; background: var(--accent); transform-origin: center; transition: transform 0.08s linear; }
  .dots { display: inline-flex; gap: 3px; }
  .dots i { width: 4px; height: 4px; border-radius: 50%; background: var(--accent); animation: blink 1s infinite ease-in-out; }
  .dots i:nth-child(2) { animation-delay: 0.15s; }
  .dots i:nth-child(3) { animation-delay: 0.3s; }
  @keyframes blink { 0%, 100% { opacity: 0.25; } 50% { opacity: 1; } }
  @keyframes in { from { opacity: 0; filter: blur(3px); } to { opacity: 1; filter: none; } }
</style>

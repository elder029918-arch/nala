<script lang="ts">
  import { onMount } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { selectionRect, tooSmall, type Pt, type RectPx } from './rect';

  const q = new URLSearchParams(location.search);
  const origin: Pt = { x: Number(q.get('x') ?? 0), y: Number(q.get('y') ?? 0) };
  const dpr = Number(q.get('s')) || window.devicePixelRatio || 1;

  let a = $state<Pt | null>(null);
  let b = $state<Pt | null>(null);
  let done = false;

  // Rectángulo en CSS para dibujarlo.
  let box = $derived(
    a && b
      ? { left: Math.min(a.x, b.x), top: Math.min(a.y, b.y), width: Math.abs(a.x - b.x), height: Math.abs(a.y - b.y) }
      : null,
  );

  function finish(rect: RectPx | null) {
    if (done) return;
    done = true;
    invoke('ocr_finish', { rect }).catch(() => {});
  }

  function down(e: PointerEvent) {
    if (e.button === 2) return finish(null);
    if (e.button !== 0) return;
    a = b = { x: e.clientX, y: e.clientY };
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
  }
  function move(e: PointerEvent) {
    if (a) b = { x: e.clientX, y: e.clientY };
  }
  function up() {
    if (!a || !b) return;
    const r = selectionRect(a, b, dpr, origin);
    finish(tooSmall(r) ? null : r);
  }

  onMount(() => {
    const key = (e: KeyboardEvent) => e.key === 'Escape' && finish(null);
    window.addEventListener('keydown', key);
    // Rust muestra la ventana solo cuando la página ya está lista.
    invoke('ocr_ready').catch(() => {});
    window.focus();
    return () => window.removeEventListener('keydown', key);
  });
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="layer" onpointerdown={down} onpointermove={move} onpointerup={up} oncontextmenu={(e) => e.preventDefault()}>
  {#if box}
    <div class="sel" style:left="{box.left}px" style:top="{box.top}px" style:width="{box.width}px" style:height="{box.height}px"></div>
  {:else}
    <div class="dim"></div>
    <p class="hint">Arrastra para elegir el texto · Esc para cancelar</p>
  {/if}
</div>

<style>
  :global(html, body) { margin: 0; height: 100%; }
  .layer { position: fixed; inset: 0; cursor: crosshair; user-select: none; }
  .dim { position: absolute; inset: 0; background: rgba(0, 0, 0, 0.28); }
  /* El hueco claro se hace con una sombra enorme alrededor de la selección. */
  .sel { position: absolute; border: 1.5px solid #fff; border-radius: 3px; box-shadow: 0 0 0 9999px rgba(0, 0, 0, 0.28); }
  .hint {
    position: absolute; top: 24px; left: 50%; transform: translateX(-50%); margin: 0;
    padding: 6px 14px; border-radius: 999px; background: rgba(20, 20, 30, 0.85); color: #fff;
    font: 13px system-ui, sans-serif;
  }
</style>

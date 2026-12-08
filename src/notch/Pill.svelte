<script lang="ts">
  import type { Snippet } from 'svelte';
  import { hitArea } from './hitRect';
  import { springCurve } from './spring';
  const SPRING = springCurve();

  let {
    width, height, radius, tint, glass, durationMs, hidden = false,
    onenter, onleave, onclick, oncontextmenu, children,
  }: {
    width: number; height: number; radius: number; tint: string; glass: 'acrylic' | 'fallback';
    durationMs: number; hidden?: boolean; onenter: () => void; onleave: () => void; onclick: () => void;
    oncontextmenu: (e: MouseEvent) => void; children: Snippet;
  } = $props();

  function rgba(hex: string, a: number): string {
    const n = parseInt(hex.slice(1), 16);
    return `rgba(${(n >> 16) & 255}, ${(n >> 8) & 255}, ${n & 255}, ${a})`;
  }
  // Sin vidrio: negro puro (estilo "Negro y color").
  let bg = $derived(glass === 'acrylic' ? rgba(tint, 0.55) : '#000');
</script>

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
<div
  class="pill"
  class:hidden
  use:hitArea={!hidden}
  style:width="{width}px"
  style:height="{height}px"
  style:border-radius="0 0 {radius}px {radius}px"
  style:background={bg}
  style:--dur="{durationMs}ms"
  style:--spring={SPRING}
  onmouseenter={onenter}
  onmouseleave={onleave}
  onclick={onclick}
  oncontextmenu={oncontextmenu}
>
  {@render children()}
</div>

<style>
  .pill {
    position: relative;
    z-index: 2;
    color: #fff;
    overflow: hidden;
    box-shadow: 0 10px 28px rgba(0, 0, 0, 0.45);
    transition:
      width calc(var(--dur) * 1.6) var(--spring),
      height calc(var(--dur) * 1.6) var(--spring),
      border-radius calc(var(--dur) * 1.6) var(--spring),
      background var(--dur) ease,
      opacity var(--dur) ease;
    cursor: default;
  }
  .pill.hidden { opacity: 0; box-shadow: none; pointer-events: none; }
</style>

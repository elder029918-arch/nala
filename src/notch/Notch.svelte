<script lang="ts">
  import Pill from './Pill.svelte';
  import StatusRing from './StatusRing.svelte';
  import { nextOpen, OPEN_DELAY_MS, CLOSE_DELAY_MS, type OpenEvent } from './openState';
  import { settings, SIZE_SCALE } from '../lib/settings';
  import { power } from '../lib/power';
  import { now, formatTime } from '../lib/clock';
  import { pages } from '../pages/registry';
  import { orderedPages } from '../pages/order';
  import StartupCard from './StartupCard.svelte';
  import { shouldShowStartupCard } from '../settings/sections/autostart';
  import '../pages/index';

  // Medidas base (escala 1.0) de la píldora.
  const CLOSED = { w: 200, h: 34, r: 17 };
  const MINIMAL = { w: 140, h: 28, r: 14 };
  const OPEN = { w: 560, h: 180, r: 28 };
  const BASE_DURATION_MS = 280;

  import type { Snippet } from 'svelte';

  let { glassMode = 'fallback', below }: { glassMode?: 'acrylic' | 'fallback'; below?: Snippet } = $props();

  let open = $state(false);
  let pageIndex = $state(0);
  let timer: ReturnType<typeof setTimeout> | undefined;
  const registered = pages();
  let allPages = $derived(orderedPages(registered, $settings.pages));
  let hoverDot = $state<number | null>(null);

  let scale = $derived(SIZE_SCALE[$settings.notchSize]);
  let durationMs = $derived(BASE_DURATION_MS / $settings.animationSpeed);
  // En fase 1 nunca suena nada, así que el notch mínimo aplica siempre que esté activado.
  let shape = $derived(open ? OPEN : $settings.minimalNotch ? MINIMAL : CLOSED);
  let page = $derived(allPages[Math.min(pageIndex, allPages.length - 1)]);

  function handle(ev: OpenEvent): void {
    clearTimeout(timer);
    const mode = $settings.openOn;
    const target = nextOpen(open, ev, mode);
    if (target === open) return;
    if (ev === 'enter') timer = setTimeout(() => (open = true), OPEN_DELAY_MS);
    else if (ev === 'leave') timer = setTimeout(() => (open = false), CLOSE_DELAY_MS);
    else open = target;
  }

  function openSettings(e: MouseEvent): void {
    e.preventDefault();
    import('@tauri-apps/api/core').then(({ invoke }) => invoke('open_settings_cmd').catch(() => {}));
  }
</script>

<div class="stage" class:floating={$settings.attach === 'floating'}>
  <Pill
    width={shape.w * scale}
    height={shape.h * scale}
    radius={shape.r * scale}
    tint={$settings.glassTint}
    glass={glassMode}
    {durationMs}
    onenter={() => handle('enter')}
    onleave={() => handle('leave')}
    onclick={() => handle('click')}
    oncontextmenu={openSettings}
  >
    {#if open}
      <div class="content" class:blur={$settings.motionBlur} style:--dur="{durationMs}ms" style:font-size="{scale}em">
        {#if shouldShowStartupCard($settings)}
          <StartupCard />
        {:else}
          {#if page}<page.component />{/if}
        {/if}
        {#if allPages.length > 1}
          <div class="dots">
            {#each allPages as p, i (p.id)}
              <button
                class="dot"
                class:active={i === pageIndex}
                aria-label={p.title}
                onmouseenter={() => (hoverDot = i)}
                onmouseleave={() => (hoverDot = null)}
                onclick={(e) => { e.stopPropagation(); pageIndex = i; }}
              >
                {#if $settings.pageIcons && hoverDot === i}<span class="dot-icon">{p.icon}</span>{/if}
              </button>
            {/each}
          </div>
        {/if}
      </div>
    {:else}
      <div class="compact" style:font-size="{12 * scale}px">
        {#if $settings.showClock}<span>{formatTime($now)}</span>{/if}
        {#if $settings.ring === 'battery' && $power.hasBattery && !$settings.minimalNotch}
          <StatusRing value={$power.percent} charging={$power.ac === true} size={14 * scale} />
        {/if}
      </div>
    {/if}
  </Pill>
  {@render below?.()}
</div>

<style>
  .stage { display: flex; flex-direction: column; align-items: center; width: 100vw; }
  .stage.floating :global(.pill) { border-radius: 999px !important; }
  .compact {
    height: 100%; display: flex; align-items: center; justify-content: center; gap: 8px;
    font-weight: 600; font-variant-numeric: tabular-nums; opacity: 0.92;
  }
  .content { height: 100%; padding: 14px 20px; box-sizing: border-box; animation: appear var(--dur) ease both; }
  .content.blur { animation-name: appear-blur; }
  .dots { position: absolute; bottom: 8px; left: 0; right: 0; display: flex; justify-content: center; gap: 6px; }
  .dot { width: 6px; height: 6px; padding: 0; border: 0; border-radius: 50%; background: rgba(255,255,255,0.35); }
  .dot { position: relative; }
  .dot.active { background: #fff; }
  .dot-icon { position: absolute; bottom: 10px; left: 50%; transform: translateX(-50%); font-size: 13px; pointer-events: none; }
  @keyframes appear { from { opacity: 0; transform: translateY(-4px); } to { opacity: 1; transform: none; } }
  @keyframes appear-blur { from { opacity: 0; filter: blur(6px); } to { opacity: 1; filter: blur(0); } }
</style>

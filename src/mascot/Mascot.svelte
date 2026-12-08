<script lang="ts">
  import { onMount } from 'svelte';
  import { get } from 'svelte/store';
  import { invoke } from '@tauri-apps/api/core';
  import { listen } from '@tauri-apps/api/event';
  import { initial, step, type MascotEvent, type MascotState } from './machine';
  import { mascotVisible, mascotReacting } from './visible';
  import { settings, SIZE_SCALE } from '../lib/settings';
  import type { PowerPayload } from '../lib/power';
  import { hitArea, refreshHitArea } from '../notch/hitRect';
  import { t } from '../lib/i18n/es';

  const TICK_MS = 250;
  const SIZE = 64;

  let st = $state<MascotState>(initial());
  let fullscreen = $state(false);
  let charging = $state(false);
  let timer: ReturnType<typeof setInterval> | undefined;

  let scale = $derived(SIZE_SCALE[$settings.notchSize]);
  let speed = $derived($settings.animationSpeed);

  function dispatch(ev: MascotEvent): void {
    st = step(st, ev, Date.now(), get(settings).mascot);
    const needsTick = st.reaction !== null || st.awaySince !== null;
    if (needsTick && !timer) timer = setInterval(() => dispatch({ kind: 'tick' }), TICK_MS);
    if (!needsTick && timer) { clearInterval(timer); timer = undefined; }
  }

  function onPower(p: PowerPayload): void {
    charging = p.ac === true && p.hasBattery;
    if (p.hasBattery) dispatch({ kind: 'battery', events: p.events, percent: p.percent, ac: p.ac });
  }

  onMount(() => {
    const unlisten: Array<Promise<() => void>> = [
      listen<{ kind: 'away' | 'returned' }>('nala://presence', (e) => dispatch({ kind: e.payload.kind })),
      listen<PowerPayload>('nala://battery', (e) => onPower(e.payload)),
      listen<boolean>('nala://fullscreen', (e) => (fullscreen = e.payload)),
    ];
    invoke<PowerPayload | null>('get_power').then((p) => p && onPower({ ...p, events: [] })).catch(() => {});
    // Espera a que lleguen los ajustes reales antes de saludar; si ya estaba fuera, se asoma.
    setTimeout(() => {
      dispatch({ kind: 'start' });
      invoke<boolean>('get_presence').then((away) => away && dispatch({ kind: 'away' })).catch(() => {});
    }, 600);
    return () => {
      clearInterval(timer);
      unlisten.forEach((u) => u.then((f) => f()));
    };
  });

  // Qué se ve: la reacción manda; si no hay, el fondo.
  let pose = $derived(st.reaction ?? st.background);
  // Con el notch oculto la mascota solo aparece para reaccionar.
  let visible = $derived($settings.mascot.enabled && !fullscreen && mascotVisible(st, $settings.hideWhenIdle));
  let out = $derived(!visible ? 'hidden' : pose === 'peek' || pose === 'sleep' ? 'peek' : 'full');
  $effect(() => mascotReacting.set(visible && st.reaction !== null));
  let eyes = $derived(
    pose === 'sleep' ? 'closed'
    : pose === 'charge' || pose === 'full' || pose === 'greet' || pose === 'wave' ? 'happy'
    : pose === 'discharge' ? 'wide'
    : 'open',
  );
  let mouth = $derived(pose === 'discharge' ? 'o' : pose === 'full' || pose === 'greet' ? 'grin' : 'smile');
  let bubble = $derived(
    pose === 'greet' ? t('mascotGreet', { name: $settings.userName || 'amigo' })
    : pose === 'wave' ? t('mascotWave')
    : pose === 'charge' ? t('mascotCharge')
    : pose === 'discharge' ? t('mascotDischarge')
    : pose === 'full' ? t('mascotFull')
    : '',
  );
  let waving = $derived(pose === 'greet' || pose === 'wave');

  $effect(() => {
    // Tras mover la mascota, recalcula el área clicable cuando termine la animación.
    void out;
    const id = setTimeout(refreshHitArea, 700 / speed);
    return () => clearTimeout(id);
  });
</script>

<div class="well" style:--s={scale} style:--speed={speed}>
  {#if charging && $settings.mascot.enabled && !fullscreen}
    <svg class="mini-bolt" viewBox="0 0 10 14" aria-hidden="true"><path d="M6 0 0 8h4l-1 6 7-9H6z" fill="#FFD84A" /></svg>
  {/if}
  <div class="mascot {out} mood-{st.mood}" class:bounce={pose === 'charge'} use:hitArea={visible}>
    <svg viewBox="0 0 {SIZE} {SIZE}" width={SIZE * scale} height={SIZE * scale} aria-label="Nala">
      <!-- orejitas -->
      <circle cx="15" cy="15" r="8" fill="#FFE8C7" stroke="#E7C49A" stroke-width="1.5" />
      <circle cx="49" cy="15" r="8" fill="#FFE8C7" stroke="#E7C49A" stroke-width="1.5" />
      <circle cx="15" cy="15" r="4" fill="#FFC2CB" />
      <circle cx="49" cy="15" r="4" fill="#FFC2CB" />
      <!-- cara -->
      <circle cx="32" cy="35" r="25" fill="#FFE8C7" stroke="#E7C49A" stroke-width="1.5" class="face" />
      <!-- mejillas -->
      <ellipse cx="17" cy="42" rx="5" ry="3.2" fill="#FF9EAA" opacity="0.75" />
      <ellipse cx="47" cy="42" rx="5" ry="3.2" fill="#FF9EAA" opacity="0.75" />
      <!-- ojos -->
      <g class="eyes" class:look={pose === 'peek'}>
        {#if eyes === 'closed'}
          <path d="M19 34 q4 3 8 0 M37 34 q4 3 8 0" stroke="#2B2140" stroke-width="2.2" fill="none" stroke-linecap="round" />
        {:else if eyes === 'happy'}
          <path d="M19 35 q4 -5 8 0 M37 35 q4 -5 8 0" stroke="#2B2140" stroke-width="2.4" fill="none" stroke-linecap="round" />
        {:else}
          <g class="blink">
            <ellipse cx="23" cy="34" rx={eyes === 'wide' ? 5 : 4.2} ry={eyes === 'wide' ? 6 : 5.2} fill="#2B2140" />
            <ellipse cx="41" cy="34" rx={eyes === 'wide' ? 5 : 4.2} ry={eyes === 'wide' ? 6 : 5.2} fill="#2B2140" />
            <circle cx="24.6" cy="32" r="1.6" fill="#fff" />
            <circle cx="42.6" cy="32" r="1.6" fill="#fff" />
          </g>
          {#if st.mood !== 'ok'}
            <!-- párpados cansados -->
            <rect x="17" y="27" width="12" height="6" rx="2" fill="#FFE8C7" />
            <rect x="35" y="27" width="12" height="6" rx="2" fill="#FFE8C7" />
          {/if}
        {/if}
      </g>
      <!-- boca -->
      {#if mouth === 'o'}
        <ellipse cx="32" cy="46" rx="3" ry="3.6" fill="#8A3B4A" />
      {:else if mouth === 'grin'}
        <path d="M26 44 q6 7 12 0 z" fill="#8A3B4A" />
      {:else}
        <path d="M28 45 q4 3.5 8 0" stroke="#8A3B4A" stroke-width="2" fill="none" stroke-linecap="round" />
      {/if}
      {#if st.mood === 'alert'}
        <path d="M53 22 q3 5 0 7 q-3 -2 0 -7z" fill="#7CC8FF" />
      {/if}
      {#if waving}
        <g class="hand"><circle cx="57" cy="46" r="5.5" fill="#FFE8C7" stroke="#E7C49A" stroke-width="1.5" /></g>
      {/if}
      {#if pose === 'charge'}
        <path class="bolt" d="M6 22 1 32h5l-2 8 8-11H7z" fill="#FFD84A" stroke="#E0A800" stroke-width="0.8" />
      {/if}
    </svg>
    {#if pose === 'sleep'}
      <span class="zzz">z<span>z</span><span>z</span></span>
    {/if}
    {#if bubble && out === 'full'}
      <div class="bubble">{bubble}</div>
    {/if}
  </div>
</div>

<style>
  .well {
    position: relative;
    display: flex;
    justify-content: center;
    width: 100%;
    height: calc(110px * var(--s));
    margin-top: calc(-6px * var(--s));
    overflow: hidden;
    pointer-events: none;
  }
  .mini-bolt {
    position: absolute; top: 2px; left: calc(50% + 74px * var(--s));
    width: calc(10px * var(--s)); height: calc(14px * var(--s));
    animation: pulse calc(1.6s / var(--speed)) ease-in-out infinite;
  }
  .mascot {
    position: relative;
    display: flex;
    align-items: flex-start;
    pointer-events: auto;
    transition: transform calc(0.6s / var(--speed)) cubic-bezier(0.3, 1.4, 0.5, 1), opacity calc(0.3s / var(--speed));
    filter: drop-shadow(0 3px 4px rgba(0, 0, 0, 0.25));
  }
  .mascot.hidden { transform: translateY(-110%); opacity: 0; pointer-events: none; }
  .mascot.peek { transform: translateY(-26%); }
  .mascot.full { transform: translateY(0); }
  .mascot.bounce svg { animation: bounce calc(0.5s / var(--speed)) ease-in-out 4; }
  .mascot.mood-alert .face { stroke: #FF8A7A; }
  .blink { transform-origin: 32px 34px; animation: blink calc(4.2s / var(--speed)) infinite; }
  .look { animation: look calc(6s / var(--speed)) ease-in-out infinite; }
  .hand { transform-origin: 52px 50px; animation: wave calc(0.45s / var(--speed)) ease-in-out 6 alternate; }
  .bolt { animation: pulse calc(0.6s / var(--speed)) ease-in-out infinite; }
  .zzz { position: absolute; left: 100%; top: 40%; color: #fff; font-weight: 700; font-size: calc(12px * var(--s)); opacity: 0.85; }
  .zzz span { display: inline-block; animation: float calc(2s / var(--speed)) ease-in-out infinite; }
  .zzz span:nth-child(2) { animation-delay: 0.6s; }
  .bubble {
    position: absolute;
    left: 100%;
    top: calc(14px * var(--s));
    margin-left: calc(6px * var(--s));
    padding: calc(5px * var(--s)) calc(10px * var(--s));
    border-radius: calc(12px * var(--s));
    background: #fff;
    color: #2B2140;
    font-weight: 600;
    font-size: calc(13px * var(--s));
    white-space: nowrap;
    animation: pop calc(0.35s / var(--speed)) cubic-bezier(0.3, 1.6, 0.5, 1) both;
  }
  @keyframes blink { 0%, 92%, 100% { transform: scaleY(1); } 95% { transform: scaleY(0.1); } }
  @keyframes look { 0%, 30%, 100% { transform: translateX(0); } 40%, 55% { transform: translateX(-2.5px); } 65%, 80% { transform: translateX(2.5px); } }
  @keyframes wave { from { transform: rotate(-25deg); } to { transform: rotate(25deg); } }
  @keyframes bounce { 0%, 100% { transform: translateY(0); } 50% { transform: translateY(-5px); } }
  @keyframes pulse { 0%, 100% { opacity: 1; } 50% { opacity: 0.45; } }
  @keyframes float { 0% { transform: translateY(0); opacity: 0; } 50% { opacity: 1; } 100% { transform: translateY(-8px); opacity: 0; } }
  @keyframes pop { from { transform: scale(0.6); opacity: 0; } to { transform: scale(1); opacity: 1; } }
</style>

<script lang="ts">
  import { onMount } from 'svelte';
  import { get } from 'svelte/store';
  import { invoke } from '@tauri-apps/api/core';
  import { listen } from '@tauri-apps/api/event';
  import { initial, step, type IdleAnim, type MascotEvent, type MascotState, type VoiceStateName } from './machine';
  import { mascotVisible, mascotReacting, idleGesture } from './visible';
  import { settings, notchScale } from '../lib/settings';
  import { media } from '../lib/media';
  import type { PowerPayload } from '../lib/power';
  import type { AiEvent } from '../features/chat/logic';
  import { hitArea, refreshHitArea } from '../notch/hitRect';
  import Pup from './Pup.svelte';
  import { t } from '../lib/i18n/es';

  const TICK_MS = 250;
  const SIZE = 76;
  const IDLE_ANIMS: IdleAnim[] = ['yawn', 'scratch', 'sniff'];

  let st = $state<MascotState>(initial());
  let fullscreen = $state(false);
  let charging = $state(false);
  let timer: ReturnType<typeof setInterval> | undefined;

  let scale = $derived(notchScale($settings.notchSize, window.screen.width));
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
      listen<{ state: VoiceStateName }>('nala://voice', (e) => dispatch({ kind: 'voice', state: e.payload.state })),
      listen<string[]>('nala://drop', () => dispatch({ kind: 'drop' })),
      listen<AiEvent>('nala://ai', (e) => {
        if (e.payload.error) dispatch({ kind: 'voice', state: 'error' });
        else if (e.payload.done) dispatch({ kind: 'chat' });
      }),
    ];
    // Al empezar a sonar música, baila un rato.
    let wasPlaying = get(media)?.playing ?? false;
    const unMedia = media.subscribe((m) => {
      const playing = m?.playing ?? false;
      if (playing && !wasPlaying) dispatch({ kind: 'music', playing: true });
      wasPlaying = playing;
    });
    invoke<PowerPayload | null>('get_power').then((p) => p && onPower({ ...p, events: [] })).catch(() => {});
    // Espera a que lleguen los ajustes reales antes de saludar; si ya estaba fuera, se asoma.
    setTimeout(() => {
      dispatch({ kind: 'start' });
      invoke<boolean>('get_presence').then((away) => away && dispatch({ kind: 'away' })).catch(() => {});
    }, 600);
    // De vez en cuando bosteza, se rasca u olfatea; con el notch oculto, se asoma para hacerlo.
    let idleTimer: ReturnType<typeof setTimeout>;
    const gesture = () => idleGesture({
      enabled: get(settings).mascot.enabled, fullscreen, pose, visible, hideWhenIdle: get(settings).hideWhenIdle,
    });
    const scheduleIdle = () => {
      const g = gesture();
      idleTimer = setTimeout(() => {
        if (gesture().allowed) {
          dispatch({ kind: 'idle', which: IDLE_ANIMS[Math.floor(Math.random() * IDLE_ANIMS.length)] });
        }
        scheduleIdle();
      }, g.minMs + Math.random() * g.spreadMs);
    };
    scheduleIdle();
    return () => {
      clearInterval(timer);
      clearTimeout(idleTimer);
      unMedia();
      unlisten.forEach((u) => u.then((f) => f()));
    };
  });

  // Qué se ve: la reacción manda; luego lo que Nala está haciendo; si no, el fondo.
  let pose = $derived(st.reaction ?? st.activity ?? st.background);
  // Con el notch oculto la mascota solo aparece para reaccionar.
  let visible = $derived($settings.mascot.enabled && !fullscreen && mascotVisible(st, $settings.hideWhenIdle));
  let out = $derived(!visible ? 'hidden' : pose === 'peek' || pose === 'sleep' ? 'peek' : 'full');
  $effect(() => mascotReacting.set(visible && (st.reaction !== null || st.activity !== null)));

  let bubble = $derived(
    pose === 'greet' ? t('mascotGreet', { name: $settings.userName || 'amigo' })
    : pose === 'wave' ? t('mascotWave')
    : pose === 'charge' ? t('mascotCharge')
    : pose === 'discharge' ? t('mascotDischarge')
    : pose === 'full' ? t('mascotFull')
    : '',
  );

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
  <!-- svelte-ignore a11y_click_events_have_key_events -->
  <div
    class="mascot {out} mood-{st.mood}"
    role="button"
    tabindex="-1"
    aria-label="Acariciar a Nala"
    use:hitArea={visible}
    onclick={() => dispatch({ kind: 'pet' })}
  >
    <Pup {pose} mood={st.mood} size={SIZE * scale} />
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
    cursor: pointer;
    outline: none;
    transition: transform calc(0.6s / var(--speed)) cubic-bezier(0.3, 1.4, 0.5, 1), opacity calc(0.3s / var(--speed));
    filter: drop-shadow(0 3px 4px rgba(0, 0, 0, 0.25));
  }
  .mascot.hidden { transform: translateY(-110%); opacity: 0; pointer-events: none; }
  .mascot.peek { transform: translateY(-30%); }
  .mascot.full { transform: translateY(0); }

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

  @keyframes pulse { 0%, 100% { opacity: 1; } 50% { opacity: 0.35; } }
  @keyframes float { 0% { transform: translateY(0); opacity: 0; } 50% { opacity: 1; } 100% { transform: translateY(-8px); opacity: 0; } }
  @keyframes pop { from { transform: scale(0.6); opacity: 0; } to { transform: scale(1); opacity: 1; } }
</style>

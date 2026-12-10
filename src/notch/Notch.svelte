<script lang="ts">
  import Pill from './Pill.svelte';
  import StatusRing from './StatusRing.svelte';
  import { ring } from './ringStore';
  import { nextOpen, OPEN_DELAY_MS, CLOSE_DELAY_MS, type OpenEvent } from './openState';
  import { settings, notchScale } from '../lib/settings';
  import { power } from '../lib/power';
  import { now, formatTime } from '../lib/clock';
  import { pages } from '../pages/registry';
  import { orderedPages } from '../pages/order';
  import StartupCard from './StartupCard.svelte';
  import LyricPill from './LyricPill.svelte';
  import ToastPill from './ToastPill.svelte';
  import { toasts } from './toastStore';
  import { typing } from './typing';
  import { compactMode } from './compactMode';
  import { media } from '../lib/media';
  import { lyricLines, currentLine } from '../lib/lyrics';
  import { shouldShowStartupCard } from '../settings/sections/autostart';
  import '../pages/index';
  import { onMount, untrack } from 'svelte';
  import { get } from 'svelte/store';
  import { listen } from '@tauri-apps/api/event';
  import { dropPaths } from '../features/shelf/store';
  import OcrCard from './OcrCard.svelte';
  import UpdateCard from './UpdateCard.svelte';
  import NewsCard from './NewsCard.svelte';
  import { update, showNews } from '../features/updates/store';
  import { notchCard } from '../features/updates/model';
  import { ocr, dismissOcr } from './ocrStore';
  import VoicePill from './VoicePill.svelte';
  import { voice } from '../features/voice/store';
  import { chatRequest } from '../features/chat/store';
  import { initialSwipe, swipeStep, stepPage } from './swipe';
  import { notchHidden } from './hideState';
  import { mascotReacting } from '../mascot/visible';
  import { hitArea } from './hitRect';
  import Glyph from '../lib/Glyph.svelte';
  import { PAGE_ACCENT, PAGE_META } from '../pages/meta';
  import NotchPet from '../mascot/NotchPet.svelte';
  import { notchPup } from '../mascot/notchPup';
  import { petMood, flashFor, type Flash, type PetEvent } from '../mascot/petMood';
  import type { VoiceStateName } from '../mascot/machine';
  import { away, initPresence } from '../lib/presence';

  // Medidas base (escala 1.0) de la píldora.
  const CLOSED = { w: 200, h: 34, r: 17 };
  const MINIMAL = { w: 140, h: 28, r: 14 };
  const OPEN = { w: 500, h: 178, r: 30 };
  const MUSIC = { w: 240, h: 34, r: 17 };
  const LYRIC = { w: 360, h: 34, r: 17 };
  const TOAST = { w: 300, h: 34, r: 17 };
  const VOICE = { w: 320, h: 36, r: 18 };
  const BASE_DURATION_MS = 280;

  import type { Snippet } from 'svelte';

  let { glassMode = 'fallback', below }: { glassMode?: 'acrylic' | 'fallback'; below?: Snippet } = $props();

  let open = $state(false);
  let pageIndex = $state(0);
  let timer: ReturnType<typeof setTimeout> | undefined;
  const registered = pages();
  let allPages = $derived(orderedPages(registered, $settings.pages));
  let barHover = $state(false);
  let swipe = initialSwipe();

  function go(step: -1 | 1) {
    pageIndex = stepPage(pageIndex, allPages.length, step);
  }

  // Dos dedos en horizontal en el touchpad: una página por gesto (no mientras se escribe).
  function onWheel(e: WheelEvent) {
    if ($typing || $ocr || allPages.length < 2 || Math.abs(e.deltaX) <= Math.abs(e.deltaY)) return;
    e.preventDefault();
    const r = swipeStep(swipe, { dx: e.deltaX, dy: e.deltaY, t: e.timeStamp });
    swipe = r.state;
    if (r.step !== 0) pageIndex = stepPage(pageIndex, allPages.length, r.step);
  }

  let scale = $derived(notchScale($settings.notchSize, window.screen.width));
  let durationMs = $derived(BASE_DURATION_MS / $settings.animationSpeed);
  let mode = $derived(
    compactMode({
      media: $media,
      minimalNotch: $settings.minimalNotch,
      lyricsPill: $settings.music.lyrics && $settings.music.lyricsPill,
      hasLyricLine: $currentLine >= 0 && !!$lyricLines[$currentLine]?.text,
      musicEnabled: $settings.music.enabled,
    }),
  );
  const SHAPES = { minimal: MINIMAL, clock: CLOSED, music: MUSIC, lyric: LYRIC };
  let toast = $derived($toasts[$toasts.length - 1]);
  initPresence();
  let nap = $derived(notchPup({ enabled: $settings.mascot.enabled, inNotch: $settings.mascot.inNotch, away: $away, mode }));
  let talking = $derived($voice.state !== 'idle');

  // Ánimo de la mascota: habla con la voz, baila con la música, se enoja si algo falla y se
  // alegra cuando algo sale bien. Los sucesos duran unos segundos (petNow los hace caducar).
  let petFlash = $state<Flash>(null);
  let petNow = $state(Date.now());
  function petEvent(ev: PetEvent) {
    const t = Date.now();
    petFlash = flashFor(ev, t);
    petNow = t;
    if (petFlash) setTimeout(() => (petNow = Date.now()), petFlash.until - t + 50);
  }
  let lastVoice = 'idle';
  $effect(() => {
    const st = $voice.state;
    if (st !== lastVoice) {
      if (st === 'done') petEvent('done');
      else if (st === 'error') petEvent('error');
      lastVoice = st;
    }
  });
  $effect(() => {
    if ($power.events.includes('Plugged')) untrack(() => petEvent('plugged'));
  });
  let mood = $derived(
    petMood({ voice: $voice.state as VoiceStateName, musicPlaying: !!$media?.playing, flash: petFlash, now: petNow }),
  );
  // Si se alegra o se enoja con el notch escondido, el notch se asoma para que se vea.
  $effect(() => mascotReacting.set(!!nap && (mood === 'happy' || mood === 'angry')));
  let hidden = $derived(
    notchHidden({ hideWhenIdle: $settings.hideWhenIdle, open, mode, toast: !!toast, ocr: !!$ocr, mascotReacting: $mascotReacting, voice: talking }),
  );
  let shape = $derived(open ? OPEN : talking ? VOICE : toast ? TOAST : SHAPES[mode]);
  let page = $derived(allPages[Math.min(pageIndex, allPages.length - 1)]);
  let card = $derived(notchCard({ update: !!$update, news: $showNews, typing: $typing, pageId: page?.id ?? '' }));

  let hovered = false;
  let dragging = $state(false);

  // Un resultado de OCR abre el notch con su tarjeta; al cerrarse el notch, la tarjeta se va.
  $effect(() => {
    if ($ocr) {
      clearTimeout(timer);
      open = true;
    }
  });
  $effect(() => {
    if (!open) dismissOcr();
  });
  // Atajo del chat o botones del OCR: abrir en la página del chat.
  $effect(() => {
    if (!$chatRequest) return;
    untrack(() => {
      clearTimeout(timer);
      open = true;
      const i = allPages.findIndex((x) => x.id === 'chat');
      if (i >= 0) pageIndex = i;
    });
  });

  // Arrastrar archivos encima del notch lo abre en la Estantería; soltarlos los guarda.
  onMount(() => {
    // Destino nativo de Rust (notch/droptarget.rs): WebView2 no acepta archivos en esta ventana.
    const uns = [
      listen('nala://drop-enter', () => {
        dragging = true;
        clearTimeout(timer);
        open = true;
        const i = allPages.findIndex((x) => x.id === 'shelf');
        if (i >= 0) pageIndex = i;
      }),
      listen<string[]>('nala://drop', (e) => {
        dragging = false;
        dropPaths(e.payload);
        petEvent('drop');
      }),
      listen<{ error?: unknown; done?: boolean }>('nala://ai', (e) => {
        if (e.payload.error) petEvent('error');
        else if (e.payload.done) petEvent('reply');
      }),
      listen('nala://drop-leave', () => {
        dragging = false;
      }),
    ];
    return () => {
      uns.forEach((u) => u.then((f) => f()));
    };
  });

  // Al terminar de escribir con el ratón fuera, el notch se cierra como de costumbre.
  $effect(() => {
    if (!$typing && !dragging && !$ocr && open && !hovered && $settings.openOn === 'hover') {
      clearTimeout(timer);
      // Se vuelve a comprobar al vencer: entretanto pudo empezar a escribir (atajo del chat).
      timer = setTimeout(() => {
        if (!get(typing) && !dragging && !get(ocr) && !hovered) open = false;
      }, CLOSE_DELAY_MS);
    }
  });
  // Empezar a escribir cancela cualquier cierre pendiente.
  $effect(() => {
    if ($typing) clearTimeout(timer);
  });

  function handle(ev: OpenEvent): void {
    if (ev === 'enter') hovered = true;
    if (ev === 'leave') hovered = false;
    // Mientras se escribe, el notch no se cierra.
    if ($typing && ev !== 'enter') return;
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

<div class="stage" class:floating={$settings.attach === 'floating'} class:gap={$settings.attach === 'floating' && $settings.hideWhenIdle}>
  {#if hidden}
    <!-- Franja invisible en el borde de arriba: despliega el notch oculto. -->
    <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
    <div
      class="wake"
      use:hitArea
      style:width="{shape.w * scale}px"
      onmouseenter={() => handle('enter')}
      onmouseleave={() => handle('leave')}
      onclick={() => handle('click')}
      oncontextmenu={openSettings}
    ></div>
  {/if}
  <Pill
    {hidden}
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
      <div class="content" class:blur={$settings.motionBlur} style:--dur="{durationMs}ms" style:font-size="{scale}em" class:bare={page?.id === 'music' && card === null && !$ocr && !shouldShowStartupCard($settings)} style:--accent={PAGE_ACCENT[page?.id ?? ''] ?? '#ffffff'} onwheel={onWheel}>
        {#if talking}<VoicePill view={$voice} strip />{:else if toast}<ToastPill {toast} strip />{/if}
        {#if $ocr}
          <OcrCard />
        {:else if shouldShowStartupCard($settings)}
          <StartupCard />
        {:else if card === 'update'}
          <UpdateCard />
        {:else if card === 'news'}
          <NewsCard />
        {:else}
          {#if page}<span class="page-title">{page.title}</span><page.component />{/if}
        {/if}
        {#if allPages.length > 1 && !$ocr}
          <button class="arrow l" aria-label="Página anterior" disabled={pageIndex === 0} onclick={(e) => { e.stopPropagation(); go(-1); }}>‹</button>
          <button class="arrow r" aria-label="Página siguiente" disabled={pageIndex >= allPages.length - 1} onclick={(e) => { e.stopPropagation(); go(1); }}>›</button>
        {/if}
        {#if allPages.length > 1 || $settings.pageIcons}
          <!-- Puntos de página; al pasar el ratón, una píldora con el icono de cada página y Ajustes. -->
          <!-- svelte-ignore a11y_no_static_element_interactions -->
          <div class="pagebar" class:icons={$settings.pageIcons && barHover} onmouseenter={() => (barHover = true)} onmouseleave={() => (barHover = false)}>
            {#if $settings.pageIcons && barHover}
              {#each allPages as p, i (p.id)}
                <button
                  class="pg"
                  class:active={i === pageIndex}
                  style:--c={PAGE_ACCENT[p.id] ?? '#fff'}
                  aria-label={p.title}
                  title={p.title}
                  onclick={(e) => { e.stopPropagation(); pageIndex = i; }}
                ><Glyph name={PAGE_META[p.id]?.glyph ?? 'grid'} size={15} /></button>
              {/each}
              <span class="sep"></span>
              <button class="pg" aria-label="Ajustes" title="Ajustes" onclick={(e) => { e.stopPropagation(); openSettings(e); }}><Glyph name="gear" size={15} /></button>
            {:else}
              {#each allPages as p, i (p.id)}
                <button class="dot" class:active={i === pageIndex} aria-label={p.title} onclick={(e) => { e.stopPropagation(); pageIndex = i; }}></button>
              {/each}
            {/if}
          </div>
        {/if}
      </div>
    {:else}
      <div class="compact" style:font-size="{12 * scale}px">
        {#if talking}
          {#if nap}<NotchPet kind={$settings.mascot.kind} state={nap} height={20 * scale} {mood} />{/if}
          <VoicePill view={$voice} />
        {:else if toast}
          <ToastPill {toast} />
        {:else if mode === 'lyric'}
          <LyricPill />
        {:else}
          {#if mode === 'music' && $media}
            {#if $media.art}<img class="mini-art" src={$media.art} alt="" style:width="{20 * scale}px" style:height="{20 * scale}px" />{/if}
            <span class="eq" class:paused={!$media.playing}><i></i><i></i><i></i></span>
          {/if}
          {#if nap}<NotchPet kind={$settings.mascot.kind} state={nap} height={20 * scale} {mood} />{/if}
          {#if $settings.showClock}<span>{formatTime($now)}</span>{/if}
          {#if $ring && mode !== 'minimal'}
            <StatusRing value={$ring.value} charging={$ring.charging} fixed={$ring.color} size={14 * scale} />
          {/if}
        {/if}
      </div>
    {/if}
  </Pill>
  {@render below?.()}
</div>

<style>
  .stage { position: relative; display: flex; flex-direction: column; align-items: center; width: 100vw; }
  .wake { position: absolute; top: 0; left: 50%; transform: translateX(-50%); height: 6px; z-index: 3; }
  /* Flotante con el notch oculto: la ventana toca el borde y el hueco de 8 px lo pone el CSS. */
  .stage.gap { padding-top: 8px; }
  .stage.gap .wake { height: 14px; }
  .stage.floating :global(.pill) { border-radius: 999px !important; }
  .compact {
    height: 100%; display: flex; align-items: center; justify-content: center; gap: 8px;
    font-weight: 600; font-variant-numeric: tabular-nums; opacity: 0.92;
  }
  .mini-art { border-radius: 5px; object-fit: cover; }
  .eq { display: inline-flex; align-items: flex-end; gap: 2px; height: 12px; }
  .eq i { width: 3px; background: #9ef0b0; border-radius: 1px; animation: eq 0.9s ease-in-out infinite; }
  .eq i:nth-child(2) { animation-delay: -0.3s; }
  .eq i:nth-child(3) { animation-delay: -0.6s; }
  .eq.paused i { animation: none; height: 3px; opacity: 0.5; }
  @keyframes eq { 0%, 100% { height: 3px; } 50% { height: 12px; } }
  .content { position: relative; height: 100%; padding: 30px 40px 14px; box-sizing: border-box; animation: appear var(--dur) cubic-bezier(0.2, 0.8, 0.2, 1) both; transform-origin: top center; }
  .content.blur { animation-name: appear-blur; }
  .content.bare { padding: 16px 44px 30px; }
  .content.bare .page-title { display: none; }
  .pagebar {
    position: absolute; bottom: 4px; left: 50%; transform: translateX(-50%); display: flex; align-items: center; gap: 5px;
    padding: 6px 12px; border-radius: 999px; transition: background 0.18s ease;
  }
  .pagebar.icons { gap: 2px; padding: 3px 6px; background: #1c1c1f; box-shadow: inset 0 0 0 0.5px rgba(255,255,255,0.08); }
  .dot { width: 5px; height: 5px; padding: 0; border: 0; border-radius: 3px; background: rgba(255,255,255,0.3); cursor: pointer; transition: width 0.2s ease; }
  .dot.active { background: #fff; width: 14px; }
  .pg { width: 26px; height: 22px; padding: 0; border: 0; border-radius: 7px; background: none; color: #9a9aa1; cursor: pointer; display: grid; place-items: center; }
  .pg:hover { color: #fff; background: rgba(255,255,255,0.08); }
  .pg.active { color: var(--c); }
  .sep { width: 1px; height: 14px; background: rgba(255,255,255,0.15); margin: 0 3px; }
  .page-title { position: absolute; top: 9px; left: 40px; font-size: 13px; font-weight: 700; color: var(--accent); letter-spacing: 0.01em; }
  .arrow { position: absolute; top: 50%; transform: translateY(-50%); width: 22px; height: 40px; padding: 0; border: 0; border-radius: 8px; background: none; color: rgba(255,255,255,0.35); font-size: 20px; line-height: 1; cursor: pointer; z-index: 2; display: flex; align-items: center; justify-content: center; transition: color 0.15s ease; }
  .arrow:hover:not(:disabled) { color: #fff; }
  .arrow:disabled { opacity: 0.25; cursor: default; }
  .arrow.l { left: 10px; }
  .arrow.r { right: 10px; }
  @keyframes appear { from { opacity: 0; transform: scale(0.96) translateY(-6px); filter: blur(4px); } 60% { filter: blur(0); } to { opacity: 1; transform: none; filter: none; } }
  @keyframes appear-blur { from { opacity: 0; transform: scale(0.94); filter: blur(8px); } to { opacity: 1; transform: none; filter: blur(0); } }
</style>

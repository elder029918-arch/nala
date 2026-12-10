<script lang="ts">
  import { media, mediaControl, type MediaAction } from '../../lib/media';
  import { lyricLines, playhead, currentLine } from '../../lib/lyrics';
  import { settings } from '../../lib/settings';
  import { now, formatTime } from '../../lib/clock';
  import { ring } from '../../notch/ringStore';
  import StatusRing from '../../notch/StatusRing.svelte';
  import Glyph from '../../lib/Glyph.svelte';
  import { t } from '../../lib/i18n/es';

  const dayFmt = new Intl.DateTimeFormat('es', { weekday: 'short', day: 'numeric', month: 'short' });

  function fmt(ms: number): string {
    const s = Math.max(0, Math.floor(ms / 1000));
    return `${String(Math.floor(s / 60)).padStart(2, '0')}:${String(s % 60).padStart(2, '0')}`;
  }
  function act(e: MouseEvent, a: MediaAction): void {
    e.stopPropagation();
    if ($media) mediaControl(a);
  }

  let showLyrics = $state(true);
  let line = $derived($currentLine >= 0 ? $lyricLines[$currentLine]?.text : '');
  let total = $derived($media?.durationMs ?? 0);
  let pos = $derived(total > 0 ? Math.min($playhead, total) : 0);
  let lyricsOn = $derived($settings.music.lyrics && showLyrics && !!$media);
</script>

<section class="music" class:idle={!$media}>
  <div class="top">
    <div class="art">
      {#if $media?.art}<img src={$media.art} alt="" />{:else}<span class="noart"><Glyph name="note" size={26} stroke={1.8} /></span>{/if}
    </div>
    <div class="info">
      <div class="when">
        {#if $ring}<StatusRing value={$ring.value} charging={$ring.charging} fixed={$ring.color} size={13} />{/if}
        <span class="day">{dayFmt.format($now)}</span>
        <b>{formatTime($now)}</b>
      </div>
      <div class="title" title={$media?.title ?? ''}>{$media?.title || t('musicNothing')}</div>
      {#if lyricsOn && line}
        <div class="sub lyric">{line}</div>
      {:else if $media?.artist}
        <div class="sub">{$media.artist}</div>
      {/if}
    </div>
  </div>

  <div class="progress">
    <span>{fmt(pos)}</span>
    <div class="bar"><div class="fill" style:width="{total > 0 ? (pos / total) * 100 : 0}%"></div></div>
    <span>-{fmt(total - pos)}</span>
  </div>

  <div class="controls">
    <button
      class="side"
      class:on={lyricsOn}
      aria-label="Letra"
      disabled={!$settings.music.lyrics || !$media}
      onclick={(e) => { e.stopPropagation(); showLyrics = !showLyrics; }}
    ><Glyph name="quote" size={16} /></button>
    <div class="transport">
      <button aria-label={t('musicPrevious')} disabled={!$media} onclick={(e) => act(e, 'previous')}>
        <svg viewBox="0 0 24 24" width="20" height="20" fill="currentColor"><path d="M11 6v12L3 12zM21 6v12l-8-6z" /></svg>
      </button>
      <button class="main" aria-label={t('musicPlayPause')} disabled={!$media} onclick={(e) => act(e, 'playPause')}>
        {#if $media?.playing}
          <svg viewBox="0 0 24 24" width="22" height="22" fill="currentColor"><path d="M7 5h3.5v14H7zM13.5 5H17v14h-3.5z" /></svg>
        {:else}
          <svg viewBox="0 0 24 24" width="22" height="22" fill="currentColor"><path d="M7 4.5v15L19.5 12z" /></svg>
        {/if}
      </button>
      <button aria-label={t('musicNext')} disabled={!$media} onclick={(e) => act(e, 'next')}>
        <svg viewBox="0 0 24 24" width="20" height="20" fill="currentColor"><path d="M13 6v12l8-6zM3 6v12l8-6z" /></svg>
      </button>
    </div>
    <span class="side"></span>
  </div>
</section>

<style>
  .music { display: flex; flex-direction: column; justify-content: center; gap: 8px; height: 100%; }
  .top { display: flex; gap: 12px; align-items: center; min-width: 0; }
  .art {
    width: 64px; height: 64px; flex-shrink: 0; border-radius: 14px; overflow: hidden;
    background: #1d1d20; box-shadow: 0 4px 14px rgba(0, 0, 0, 0.45), inset 0 0 0 0.5px rgba(255, 255, 255, 0.08);
  }
  .art img { width: 100%; height: 100%; object-fit: cover; }
  .noart { display: grid; place-items: center; height: 100%; color: #8a8a90; }
  .info { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 3px; }
  .when { display: flex; align-items: center; gap: 6px; font-size: 11.5px; color: #a6a6ad; font-variant-numeric: tabular-nums; }
  .when b { color: #fff; font-weight: 700; }
  .title { font-weight: 700; font-size: 15px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; letter-spacing: -0.01em; }
  .sub { font-size: 12px; color: #a6a6ad; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .sub.lyric { color: var(--accent, #fff); font-weight: 600; }
  .progress { display: flex; align-items: center; gap: 10px; font-size: 10.5px; color: #8a8a90; font-variant-numeric: tabular-nums; }
  .progress span { width: 38px; }
  .progress span:last-child { text-align: right; }
  .bar { flex: 1; height: 4px; border-radius: 2px; background: rgba(255, 255, 255, 0.14); overflow: hidden; }
  .fill { height: 100%; background: rgba(255, 255, 255, 0.9); border-radius: 2px; transition: width 0.25s linear; }
  .controls { display: flex; align-items: center; justify-content: space-between; }
  .transport { display: flex; align-items: center; gap: 18px; }
  button { background: none; border: 0; padding: 4px; color: #fff; cursor: pointer; display: grid; place-items: center; border-radius: 8px; opacity: 0.9; }
  button:hover:not(:disabled) { opacity: 1; background: rgba(255, 255, 255, 0.08); }
  button:disabled { opacity: 0.35; cursor: default; }
  .side { width: 28px; height: 26px; color: #a6a6ad; }
  .side.on { color: var(--accent, #fff); }
  @media (prefers-reduced-motion: reduce) { .fill { transition: none; } }
</style>

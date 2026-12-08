<script lang="ts">
  import { media, mediaControl } from '../../lib/media';
  import { lyricLines, playhead, currentLine } from '../../lib/lyrics';
  import { settings } from '../../lib/settings';
  import { t } from '../../lib/i18n/es';

  function fmt(ms: number): string {
    const s = Math.floor(ms / 1000);
    return `${Math.floor(s / 60)}:${String(s % 60).padStart(2, '0')}`;
  }
  let line = $derived($currentLine >= 0 ? $lyricLines[$currentLine]?.text : '');
  let next = $derived($lyricLines[$currentLine + 1]?.text ?? '');
</script>

{#if $media}
  <section class="music">
    <div class="art">
      {#if $media.art}<img src={$media.art} alt="" />{:else}<div class="noart">🎵</div>{/if}
    </div>
    <div class="info">
      <div class="title" title={$media.title}>{$media.title}</div>
      <div class="artist">{$media.artist}</div>
      {#if $media.durationMs > 0}
        <div class="bar"><div class="fill" style:width="{($playhead / $media.durationMs) * 100}%"></div></div>
        <div class="times"><span>{fmt($playhead)}</span><span>{fmt($media.durationMs)}</span></div>
      {/if}
      <div class="controls">
        <button aria-label={t('musicPrevious')} onclick={(e) => { e.stopPropagation(); mediaControl('previous'); }}>⏮</button>
        <button class="main" aria-label={t('musicPlayPause')} onclick={(e) => { e.stopPropagation(); mediaControl('playPause'); }}>{$media.playing ? '⏸' : '▶'}</button>
        <button aria-label={t('musicNext')} onclick={(e) => { e.stopPropagation(); mediaControl('next'); }}>⏭</button>
      </div>
    </div>
    {#if $settings.music.lyrics}
      <div class="lyrics">
        {#if $lyricLines.length}
          <div class="now">{line || '♪'}</div>
          <div class="next">{next}</div>
        {:else}
          <div class="none">{t('musicNoLyrics')}</div>
        {/if}
      </div>
    {/if}
  </section>
{:else}
  <section class="empty">{t('musicNothing')}</section>
{/if}

<style>
  .music { display: flex; gap: 14px; height: 100%; align-items: center; padding-bottom: 10px; box-sizing: border-box; }
  .art { width: 96px; height: 96px; flex-shrink: 0; border-radius: 12px; overflow: hidden; background: rgba(255,255,255,0.08); }
  .art img { width: 100%; height: 100%; object-fit: cover; }
  .noart { display: grid; place-items: center; height: 100%; font-size: 32px; }
  .info { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 3px; }
  .title { font-weight: 600; font-size: 15px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .artist { font-size: 12px; opacity: 0.7; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .bar { height: 4px; border-radius: 2px; background: rgba(255,255,255,0.18); margin-top: 6px; overflow: hidden; }
  .fill { height: 100%; background: #fff; transition: width 0.25s linear; }
  .times { display: flex; justify-content: space-between; font-size: 10px; opacity: 0.6; font-variant-numeric: tabular-nums; }
  .controls { display: flex; gap: 14px; justify-content: center; margin-top: 2px; }
  .controls button { background: none; border: 0; color: #fff; font-size: 16px; cursor: pointer; opacity: 0.85; padding: 2px 6px; }
  .controls button:hover { opacity: 1; }
  .controls .main { font-size: 20px; }
  .lyrics { width: 170px; flex-shrink: 0; display: flex; flex-direction: column; gap: 6px; text-align: center; }
  .now { font-size: 14px; font-weight: 600; }
  .next { font-size: 12px; opacity: 0.5; }
  .none { font-size: 12px; opacity: 0.5; }
  .empty { display: grid; place-items: center; height: 100%; opacity: 0.6; font-size: 14px; }
</style>

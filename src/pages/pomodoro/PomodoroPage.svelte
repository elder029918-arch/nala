<script lang="ts">
  import { pomo } from '../../features/pomodoro/store';
  import { start, pause, resume, stop, leftMs, focusToday } from '../../features/pomodoro/model';
  import { settings } from '../../lib/settings';
  import { now } from '../../lib/clock';
  import { t } from '../../lib/i18n/es';

  const LABEL = { idle: 'pomoReady', focus: 'pomoFocus', short: 'pomoShort', long: 'pomoLong' } as const;

  function mmss(ms: number): string {
    const s = Math.ceil(ms / 1000);
    return `${String(Math.floor(s / 60)).padStart(2, '0')}:${String(s % 60).padStart(2, '0')}`;
  }
  function hm(ms: number): string {
    const m = Math.floor(ms / 60_000);
    return m >= 60 ? `${Math.floor(m / 60)} h ${m % 60} min` : `${m} min`;
  }
  const act = (fn: () => void) => (e: MouseEvent) => {
    e.stopPropagation();
    fn();
  };

  let cfg = $derived($settings.pomodoro);
  let left = $derived($pomo.phase === 'idle' ? cfg.focusMin * 60_000 : leftMs($pomo, $now.getTime()));
  let paused = $derived($pomo.pausedLeftMs !== null);
</script>

<section class="pomo" class:break={$pomo.phase === 'short' || $pomo.phase === 'long'}>
  <div class="phase">{t(LABEL[$pomo.phase])}</div>
  <div class="time">{mmss(left)}</div>
  <div class="dots">
    {#each Array(cfg.sessionsPerRound) as _, i}
      <span class:done={i < $pomo.session - 1 || ($pomo.phase !== 'focus' && $pomo.phase !== 'idle' && i < $pomo.session)}></span>
    {/each}
  </div>
  <div class="buttons">
    {#if $pomo.phase === 'idle'}
      <button class="main" onclick={act(() => pomo.set(start($pomo, cfg, Date.now())))}>{t('pomoStart')}</button>
    {:else}
      {#if paused}
        <button class="main" onclick={act(() => pomo.set(resume($pomo, Date.now())))}>{t('pomoResume')}</button>
      {:else}
        <button class="main" onclick={act(() => pomo.set(pause($pomo, Date.now())))}>{t('pomoPause')}</button>
      {/if}
      <button onclick={act(() => pomo.set(stop($pomo)))}>{t('pomoStop')}</button>
    {/if}
  </div>
  <div class="today">{t('pomoToday', { time: hm(focusToday($pomo, $now.getTime())) })}</div>
</section>

<style>
  .pomo { display: flex; flex-direction: column; align-items: center; justify-content: center; height: 100%; gap: 4px; padding-bottom: 8px; box-sizing: border-box; }
  .phase { font-size: 12px; text-transform: uppercase; letter-spacing: 1px; opacity: 0.7; }
  .time { font-size: 42px; font-weight: 700; font-variant-numeric: tabular-nums; line-height: 1; }
  .break .time { color: #9ef0b0; }
  .dots { display: flex; gap: 6px; margin: 4px 0; }
  .dots span { width: 8px; height: 8px; border-radius: 50%; background: rgba(255,255,255,0.2); }
  .dots span.done { background: var(--accent); }
  .buttons { display: flex; gap: 8px; }
  button { background: rgba(255,255,255,0.12); color: #fff; border: 0; border-radius: 14px; padding: 5px 14px; font: inherit; font-size: 12px; cursor: pointer; }
  button.main { background: #fff; color: #111; font-weight: 600; }
  .today { font-size: 11px; opacity: 0.6; margin-top: 2px; }
</style>

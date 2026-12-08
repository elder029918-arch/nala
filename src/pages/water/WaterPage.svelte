<script lang="ts">
  import { water } from '../../features/water/store';
  import { drink, refill, snooze, today, last7, bestDay, nextReminder } from '../../features/water/model';
  import { settings } from '../../lib/settings';
  import { now } from '../../lib/clock';
  import { t } from '../../lib/i18n/es';

  const liters = (ml: number) => (ml / 1000).toLocaleString('es', { maximumFractionDigits: 1 });
  const weekday = (day: string) => new Date(`${day}T12:00`).toLocaleDateString('es', { weekday: 'narrow' });
  const act = (fn: () => void) => (e: MouseEvent) => {
    e.stopPropagation();
    fn();
  };

  let cfg = $derived($settings.water);
  let ms = $derived($now.getTime());
  let drunk = $derived(today($water, ms));
  let pct = $derived(Math.min(1, drunk / cfg.goalMl));
  let week = $derived(last7($water, ms));
  let best = $derived(bestDay($water, ms));
  let next = $derived(nextReminder($water, cfg, ms));
  let max = $derived(Math.max(cfg.goalMl, ...week.map((d) => d.ml)));
</script>

<section class="water">
  <div class="glass"><div class="fill" style:height="{pct * 100}%"></div><span>{Math.round(pct * 100)} %</span></div>
  <div class="main">
    <div class="amount">{liters(drunk)} / {liters(cfg.goalMl)} L</div>
    {#if next}<div class="next">{t('waterNext', { time: new Date(next).toLocaleTimeString('es', { hour: '2-digit', minute: '2-digit', hour12: false }) })}</div>{/if}
    <div class="buttons">
      <button class="primary" onclick={act(() => water.update((s) => drink(s, cfg.bottleMl / 2, Date.now())))}>{t('waterDrank')}</button>
      <button onclick={act(() => water.update((s) => refill(s, cfg.bottleMl, Date.now())))}>{t('waterRefilled')}</button>
      <button onclick={act(() => water.update((s) => snooze(s, Date.now())))}>{t('waterSnooze')}</button>
    </div>
  </div>
  <div class="week">
    <div class="bars">
      {#each week as d (d.day)}
        <div class="bar" title="{d.day}: {liters(d.ml)} L">
          <div class="b" class:goal={d.ml >= cfg.goalMl} style:height="{(d.ml / max) * 100}%"></div>
          <small>{weekday(d.day)}</small>
        </div>
      {/each}
    </div>
    {#if best}<div class="best">{t('waterBest', { day: new Date(`${best.day}T12:00`).toLocaleDateString('es', { weekday: 'long' }), liters: liters(best.ml) })}</div>{/if}
  </div>
</section>

<style>
  .water { display: flex; align-items: center; gap: 16px; height: 100%; padding-bottom: 10px; box-sizing: border-box; }
  .glass { position: relative; width: 52px; height: 92px; border: 2px solid rgba(255,255,255,0.5); border-top: 0; border-radius: 0 0 12px 12px; overflow: hidden; display: grid; place-items: center; }
  .fill { position: absolute; bottom: 0; left: 0; right: 0; background: linear-gradient(var(--accent), var(--accent)); transition: height 0.4s ease; }
  .glass span { position: relative; font-size: 12px; font-weight: 600; }
  .main { flex: 1; display: flex; flex-direction: column; gap: 6px; }
  .amount { font-size: 30px; font-weight: 700; }
  .next { font-size: 11px; opacity: 0.6; }
  .buttons { display: flex; gap: 6px; }
  button { background: rgba(255,255,255,0.12); color: #fff; border: 0; border-radius: 12px; padding: 5px 10px; font: inherit; font-size: 12px; cursor: pointer; }
  button.primary { background: var(--accent); }
  .week { width: 150px; display: flex; flex-direction: column; gap: 4px; }
  .bars { display: flex; align-items: flex-end; gap: 5px; height: 70px; }
  .bar { flex: 1; height: 100%; display: flex; flex-direction: column; justify-content: flex-end; align-items: center; gap: 2px; }
  .b { width: 100%; min-height: 2px; background: color-mix(in srgb, var(--accent) 60%, transparent); border-radius: 3px; }
  .b.goal { background: var(--accent); }
  small { font-size: 9px; opacity: 0.6; }
  .best { font-size: 10px; opacity: 0.6; }
</style>

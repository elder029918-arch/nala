<script lang="ts">
  import { settings } from '../../lib/settings';
  import { now } from '../../lib/clock';
  import { prayerTimes, nextPrayer, formatInTz, PRAYER_LABELS, PRAYER_METHODS } from '../../features/prayer/times';
  import NoLocation from '../weather/NoLocation.svelte';

  const ROWS = ['fajr', 'sunrise', 'dhuhr', 'asr', 'maghrib', 'isha'] as const;

  let loc = $derived($settings.location);
  let cfg = $derived($settings.prayer);
  // Se recalcula cada minuto (no cada segundo).
  let minute = $derived(Math.floor($now.getTime() / 60_000));
  let times = $derived(loc ? prayerTimes(new Date(minute * 60_000), loc.lat, loc.lon, loc.timezone, cfg.method, cfg.asr) : null);
  let next = $derived(loc ? nextPrayer(minute * 60_000, loc.lat, loc.lon, loc.timezone, cfg.method, cfg.asr) : null);
  let left = $derived(next ? Math.max(0, Math.ceil((next.at - minute * 60_000) / 60_000)) : 0);
  const leftText = (m: number) => (m >= 60 ? `${Math.floor(m / 60)} h ${m % 60} min` : `${m} min`);
</script>

{#if !loc}
  <NoLocation />
{:else if times && next}
  <section class="prayer">
    <div class="next">
      <small>Próxima</small>
      <div class="name">{PRAYER_LABELS[next.name]}</div>
      <div class="at">{formatInTz(next.at, loc.timezone)} · en {leftText(left)}</div>
      <small class="method">{PRAYER_METHODS.find((m) => m.id === cfg.method)?.label} · {loc.name}</small>
    </div>
    <div class="list">
      {#each ROWS as r (r)}
        <div class="row" class:active={r === next.name} class:dim={r === 'sunrise'}>
          <span>{PRAYER_LABELS[r]}</span><span>{formatInTz(times[r], loc.timezone)}</span>
        </div>
      {/each}
    </div>
  </section>
{/if}

<style>
  .prayer { display: flex; align-items: center; gap: 18px; height: 100%; padding-bottom: 10px; box-sizing: border-box; }
  .next { flex: 1; display: flex; flex-direction: column; gap: 2px; }
  .name { font-size: 28px; font-weight: 700; }
  .at { font-size: 13px; opacity: 0.85; }
  small { font-size: 10px; opacity: 0.6; }
  .list { display: grid; grid-template-columns: repeat(2, auto); gap: 2px 16px; font-size: 12px; }
  .row { display: flex; justify-content: space-between; gap: 10px; padding: 2px 6px; border-radius: 6px; }
  .row.active { background: color-mix(in srgb, var(--accent) 25%, transparent); font-weight: 600; }
  .row.dim { opacity: 0.55; }
</style>

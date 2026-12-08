<script lang="ts">
  import { settings } from '../../lib/settings';
  import { now } from '../../lib/clock';
  import { weather, agoText } from '../../features/weather/store';
  import { weatherInfo } from '../../features/weather/codes';
  import NoLocation from './NoLocation.svelte';

  const deg = (n: number) => `${Math.round(n)}°`;
  const weekday = (d: string) => new Date(`${d}T12:00`).toLocaleDateString('es', { weekday: 'short' });

  let loc = $derived($settings.location);
  let f = $derived($weather.forecast);
  let info = $derived(f ? weatherInfo(f.current.code, f.current.isDay) : null);
</script>

{#if !loc}
  <NoLocation />
{:else if f && info}
  <section class="weather">
    <div class="now">
      <div class="icon">{info.icon}</div>
      <div>
        <div class="temp">{deg(f.current.temp)}</div>
        <div class="text">{info.text}</div>
      </div>
    </div>
    <div class="meta">
      <div class="place">{loc.name}</div>
      <div>Sensación {deg(f.current.feels)} · Viento {Math.round(f.current.wind)} km/h</div>
      {#if $weather.error}<div class="warn">{$weather.error} · {agoText(f.fetchedAt, $now.getTime())}</div>{/if}
    </div>
    <div class="days">
      {#each f.daily.slice(1, 4) as d (d.date)}
        <div class="day">
          <small>{weekday(d.date)}</small>
          <span>{weatherInfo(d.code, true).icon}</span>
          <small>{deg(d.max)} / {deg(d.min)}</small>
        </div>
      {/each}
    </div>
  </section>
{:else}
  <div class="msg">{$weather.error ?? 'Cargando el clima…'}</div>
{/if}

<style>
  .weather { display: flex; align-items: center; gap: 16px; height: 100%; padding-bottom: 10px; box-sizing: border-box; }
  .now { display: flex; align-items: center; gap: 8px; }
  .icon { font-size: 40px; }
  .temp { font-size: 30px; font-weight: 600; line-height: 1; }
  .text { font-size: 12px; opacity: 0.75; }
  .meta { flex: 1; display: flex; flex-direction: column; gap: 3px; font-size: 11px; opacity: 0.8; }
  .place { font-size: 14px; font-weight: 600; opacity: 1; }
  .warn { color: #ffcc66; }
  .days { display: flex; gap: 10px; }
  .day { display: flex; flex-direction: column; align-items: center; gap: 2px; font-size: 18px; }
  small { font-size: 10px; opacity: 0.7; }
  .msg { display: grid; place-items: center; height: 100%; font-size: 13px; opacity: 0.8; }
</style>

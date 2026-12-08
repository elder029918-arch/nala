<script lang="ts">
  import { settings, type WidgetKind } from '../../lib/settings';
  import { now } from '../../lib/clock';
  import { power } from '../../lib/power';
  import { water } from '../../features/water/store';
  import { today as waterToday } from '../../features/water/model';
  import { todos } from '../../features/todo/store';
  import { doneToday, todayList } from '../../features/todo/model';
  import { pomo } from '../../features/pomodoro/store';
  import { focusToday } from '../../features/pomodoro/model';
  import { calendar } from '../../features/calendar/store';
  import { weekSummary } from '../../features/widgets/week';
  import { nextPrayer, formatInTz, PRAYER_LABELS } from '../../features/prayer/times';
  import { moonPhase } from '../../features/widgets/moon';
  import { nextTarget, countdownText } from '../../features/widgets/countdown';
  import { skyPhase, SKY_GRADIENT } from '../../features/widgets/sky';
  import { weather, localToMs } from '../../features/weather/store';
  import { weatherInfo } from '../../features/weather/codes';

  let { kind }: { kind: WidgetKind } = $props();

  const pcTz = Intl.DateTimeFormat().resolvedOptions().timeZone;
  const city = (tz: string) => tz.split('/').pop()?.replace(/_/g, ' ') ?? tz;
  const hm = (ms: number) => `${Math.floor(ms / 3_600_000)} h ${Math.round((ms % 3_600_000) / 60_000)} min`;

  let ms = $derived($now.getTime());
  let s = $derived($settings);
  let tz = $derived(s.location?.timezone ?? pcTz);
  let f = $derived($weather.forecast);
  let sky = $derived.by(() => {
    const d = f?.daily[0];
    const rise = d ? localToMs(d.sunrise, f!.timezone || tz) : null;
    const set = d ? localToMs(d.sunset, f!.timezone || tz) : null;
    if (rise !== null && set !== null) return skyPhase(ms, rise, set);
    const h = new Date(ms).getHours();
    return h >= 7 && h < 19 ? 'day' : 'night';
  });
</script>

<div class="w" style:background={kind === 'sky' ? SKY_GRADIENT[sky] : undefined}>
  {#if kind === 'battery'}
    <small>Batería</small>
    <b>{$power.percent ?? '–'} %</b>
    <small>{$power.ac ? 'Cargando' : $power.hasBattery ? 'Con batería' : 'Sin batería'}</small>
  {:else if kind === 'water'}
    <small>Agua de hoy</small>
    <b>{(waterToday($water, ms) / 1000).toLocaleString('es', { maximumFractionDigits: 1 })} L</b>
    <small>de {(s.water.goalMl / 1000).toLocaleString('es', { maximumFractionDigits: 1 })} L</small>
  {:else if kind === 'tasks'}
    <small>Tareas de hoy</small>
    <b>{doneToday($todos, ms)} hechas</b>
    <small>{todayList($todos, ms).filter((x) => !x.done).length} pendientes</small>
  {:else if kind === 'week'}
    {@const w = weekSummary($calendar.events, $todos, ms, s.calendar.weekStart)}
    <small>Esta semana</small>
    <b>{w.eventsLeft} eventos</b>
    <small>{w.tasksDone} tareas hechas</small>
  {:else if kind === 'prayer'}
    <small>Próxima oración</small>
    {#if s.location}
      {@const n = nextPrayer(ms, s.location.lat, s.location.lon, s.location.timezone, s.prayer.method, s.prayer.asr)}
      <b>{PRAYER_LABELS[n.name]}</b>
      <small>{formatInTz(n.at, s.location.timezone)}</small>
    {:else}
      <small>Elige tu ciudad en Ajustes</small>
    {/if}
  {:else if kind === 'focus'}
    <small>Foco de hoy</small>
    <b>{hm(focusToday($pomo, ms))}</b>
  {:else if kind === 'clocks'}
    {#each s.widgets.clocks as c, i (i)}
      <div class="clock"><small>{city(c)}</small><b>{formatInTz(ms, c)}</b></div>
    {/each}
  {:else if kind === 'moon'}
    {@const m = moonPhase(ms)}
    <span class="big">{m.icon}</span>
    <small>{m.name}</small>
  {:else if kind === 'countdown'}
    {@const c = nextTarget(ms, s.widgets.countdown, tz)}
    <small>{c.label}</small>
    <b>{countdownText(c.days)}</b>
  {:else if kind === 'sky'}
    <small>{new Date(ms).toLocaleDateString('es', { weekday: 'long', day: 'numeric', month: 'long' })}</small>
    {#if f}
      {@const info = weatherInfo(f.current.code, f.current.isDay)}
      <b>{info.icon} {Math.round(f.current.temp)}°</b>
    {:else}
      <b>{new Date(ms).toLocaleTimeString('es', { hour: '2-digit', minute: '2-digit', hour12: false })}</b>
    {/if}
  {/if}
</div>

<style>
  .w { flex: 1; display: flex; flex-direction: column; justify-content: center; align-items: center; gap: 2px; padding: 8px; border-radius: 14px; background: rgba(255,255,255,0.08); min-width: 0; text-align: center; }
  b { font-size: 20px; font-weight: 600; }
  small { font-size: 10px; opacity: 0.7; }
  .big { font-size: 32px; }
  .clock { display: flex; gap: 8px; align-items: baseline; }
  .clock b { font-size: 16px; }
</style>

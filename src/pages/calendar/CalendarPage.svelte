<script lang="ts">
  import { calendar } from '../../features/calendar/store';
  import { monthGrid, weekDays, eventsOn } from '../../features/calendar/model';
  import { settings } from '../../lib/settings';
  import { now } from '../../lib/clock';
  import { t } from '../../lib/i18n/es';

  let view = $state<'month' | 'week'>('month');
  let selected = $state(new Date());
  let shown = $state(new Date());

  const same = (a: Date, b: Date) => a.toDateString() === b.toDateString();
  const hhmm = (ms: number) => new Date(ms).toLocaleTimeString('es', { hour: '2-digit', minute: '2-digit', hour12: false });
  const stop = (fn: () => void) => (e: MouseEvent) => {
    e.stopPropagation();
    fn();
  };
  function move(dir: number): void {
    shown = view === 'month'
      ? new Date(shown.getFullYear(), shown.getMonth() + dir, 1)
      : new Date(shown.getFullYear(), shown.getMonth(), shown.getDate() + 7 * dir);
  }

  let ws = $derived($settings.calendar.weekStart);
  let rows = $derived(view === 'month' ? monthGrid(shown.getFullYear(), shown.getMonth(), ws) : [weekDays(shown, ws)]);
  let heads = $derived(rows[0].map((d) => d.toLocaleDateString('es', { weekday: 'narrow' })));
  let dayEvents = $derived(eventsOn($calendar.events, selected));
  let title = $derived(shown.toLocaleDateString('es', { month: 'long', year: 'numeric' }));
</script>

<section class="cal">
  {#if !$settings.calendar.icalUrl}
    <div class="empty">{t('calNoUrl')}</div>
  {:else}
    <div class="grid">
      <div class="bar">
        <button onclick={stop(() => move(-1))} aria-label={t('calPrev')}>‹</button>
        <span class="title">{title}</span>
        <button onclick={stop(() => move(1))} aria-label={t('calNext')}>›</button>
        <button class="toggle" onclick={stop(() => (view = view === 'month' ? 'week' : 'month'))}>{view === 'month' ? t('calWeek') : t('calMonth')}</button>
      </div>
      <div class="days" class:week={view === 'week'}>
        {#each heads as h}<span class="head">{h}</span>{/each}
        {#each rows.flat() as d (d.getTime())}
          <button
            class="day"
            class:out={view === 'month' && d.getMonth() !== shown.getMonth()}
            class:today={same(d, $now)}
            class:sel={same(d, selected)}
            onclick={stop(() => (selected = d))}
          >
            {d.getDate()}
            {#if eventsOn($calendar.events, d).length}<i></i>{/if}
          </button>
        {/each}
      </div>
    </div>
    <div class="list">
      <div class="when">{selected.toLocaleDateString('es', { weekday: 'long', day: 'numeric', month: 'long' })}</div>
      {#each dayEvents as e (e.uid + e.start)}
        <div class="ev"><span class="t">{e.allDay ? t('calAllDay') : hhmm(e.start)}</span> {e.title}</div>
      {:else}
        <div class="none">{t('calNoEvents')}</div>
      {/each}
      {#if $calendar.error}<div class="err">{$calendar.error}</div>{/if}
    </div>
  {/if}
</section>

<style>
  .cal { display: flex; gap: 14px; height: 100%; padding-bottom: 12px; box-sizing: border-box; font-size: 11px; }
  .empty { margin: auto; opacity: 0.6; font-size: 13px; text-align: center; }
  .grid { width: 230px; display: flex; flex-direction: column; gap: 3px; }
  .bar { display: flex; align-items: center; gap: 4px; }
  .title { flex: 1; text-transform: capitalize; font-weight: 600; }
  button { background: none; border: 0; color: #fff; font: inherit; cursor: pointer; padding: 0 4px; }
  .toggle { background: rgba(255,255,255,0.12); border-radius: 8px; padding: 1px 8px; }
  .days { display: grid; grid-template-columns: repeat(7, 1fr); gap: 1px; }
  .head { text-align: center; opacity: 0.5; font-size: 9px; text-transform: uppercase; }
  .day { position: relative; height: 17px; border-radius: 5px; font-variant-numeric: tabular-nums; font-size: 10px; }
  .days.week .day { height: 40px; }
  .day.out { opacity: 0.3; }
  .day.today { background: rgba(255,255,255,0.15); font-weight: 700; }
  .day.sel { outline: 1px solid var(--accent); }
  .day i { position: absolute; bottom: 1px; left: 50%; width: 3px; height: 3px; margin-left: -1.5px; border-radius: 50%; background: var(--accent); }
  .list { flex: 1; overflow-y: auto; display: flex; flex-direction: column; gap: 4px; }
  .when { font-weight: 600; text-transform: capitalize; }
  .ev { background: rgba(255,255,255,0.07); border-radius: 6px; padding: 3px 6px; }
  .t { opacity: 0.6; font-variant-numeric: tabular-nums; }
  .none { opacity: 0.5; }
  .err { color: #ffb4a8; font-size: 10px; }
</style>

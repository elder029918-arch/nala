<script lang="ts">
  import { settings } from '../../lib/settings';
  import { now } from '../../lib/clock';
  import { notifs, notifyStatus, clearNotifs, openNotif, STATUS_TEXT } from '../../features/notify/store';
  import { notifLine } from '../../features/notify/model';
  import { weekStats } from '../../features/today/summary';
  import { todos } from '../../features/todo/store';
  import { calendar } from '../../features/calendar/store';
  import { water } from '../../features/water/store';
  import { pomo } from '../../features/pomodoro/store';

  const time = (ms: number) => new Date(ms).toLocaleTimeString('es', { hour: '2-digit', minute: '2-digit', hour12: false });
  const hm = (ms: number) => `${Math.floor(ms / 3_600_000)} h ${Math.round((ms % 3_600_000) / 60_000)} min`;
  const stop = (fn: () => void) => (e: MouseEvent) => { e.stopPropagation(); fn(); };

  // El resumen se recalcula una vez por minuto.
  let minute = $derived(Math.floor($now.getTime() / 60_000));
  let week = $derived(weekStats({ todos: $todos, events: $calendar.events, water: $water, pomo: $pomo, now: minute * 60_000, weekStart: $settings.calendar.weekStart }));
  let recent = $derived($notifs.slice(0, 5));
</script>

<section class="today">
  <div class="notifs">
    <div class="head">
      <strong>Notificaciones</strong>
      {#if recent.length}<button onclick={stop(clearNotifs)}>Limpiar</button>{/if}
    </div>
    {#if !$settings.notifications.enabled}
      <small>Desactivadas en Ajustes → Notificaciones</small>
    {:else if $notifyStatus !== 'ok'}
      <small>{STATUS_TEXT[$notifyStatus]}</small>
    {:else if !recent.length}
      <small>Nada nuevo</small>
    {:else}
      {#each recent as n (n.id)}
        {@const l = notifLine(n, $settings.notifications.preview)}
        <button class="row" onclick={stop(() => openNotif(n))}>
          <span class="who">{l.who}</span>
          {#if l.text}<span class="text">{l.text}</span>{/if}
          <span class="at">{time(n.at)}</span>
        </button>
      {/each}
    {/if}
  </div>
  <div class="week">
    <strong>Esta semana</strong>
    <span>✅ {week.tasksDone} tareas hechas</span>
    <span>📅 {week.eventsLeft} eventos por delante</span>
    <span>💧 {(week.waterAvgMl / 1000).toLocaleString('es', { maximumFractionDigits: 1 })} L al día</span>
    <span>⏱️ {hm(week.focusMs)} de foco</span>
  </div>
</section>

<style>
  .today { display: flex; gap: 16px; height: 100%; padding-bottom: 10px; box-sizing: border-box; }
  .notifs { flex: 1; display: flex; flex-direction: column; gap: 3px; min-width: 0; }
  .head { display: flex; justify-content: space-between; align-items: center; }
  strong { font-size: 13px; }
  small { font-size: 11px; opacity: 0.7; }
  button { background: rgba(255,255,255,0.12); color: #fff; border: 0; border-radius: 10px; padding: 3px 9px; font: inherit; font-size: 11px; cursor: pointer; }
  .row { display: flex; gap: 6px; align-items: baseline; background: transparent; padding: 1px 4px; text-align: left; min-width: 0; }
  .row:hover { background: rgba(255,255,255,0.08); }
  .who { font-weight: 600; white-space: nowrap; max-width: 120px; overflow: hidden; text-overflow: ellipsis; }
  .text { flex: 1; opacity: 0.75; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; min-width: 0; }
  .at { opacity: 0.5; font-size: 10px; margin-left: auto; }
  .week { width: 190px; display: flex; flex-direction: column; gap: 3px; font-size: 12px; }
</style>

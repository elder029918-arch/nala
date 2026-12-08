<script lang="ts">
  import { todos } from '../../features/todo/store';
  import { add, edit, toggle, remove, todayList, doneToday } from '../../features/todo/model';
  import { typingField } from '../../notch/typing';
  import { now } from '../../lib/clock';
  import { t } from '../../lib/i18n/es';
  import { calendar } from '../../features/calendar/store';
  import { eventsOn } from '../../features/calendar/model';

  let text = $state('');
  let startTime = $state('');
  let endTime = $state('');
  let editing = $state<string | null>(null);
  let editText = $state('');

  /** "HH:MM" de hoy → ms (o null). */
  function todayAt(hhmm: string): number | null {
    if (!hhmm) return null;
    const [h, m] = hhmm.split(':').map(Number);
    const d = new Date();
    d.setHours(h, m, 0, 0);
    return d.getTime();
  }
  const hhmm = (ms: number) => new Date(ms).toLocaleTimeString('es', { hour: '2-digit', minute: '2-digit', hour12: false });

  function submit(e: Event): void {
    e.preventDefault();
    todos.update((l) => add(l, text, todayAt(startTime), todayAt(endTime)));
    text = startTime = endTime = '';
  }
  function saveEdit(id: string): void {
    todos.update((l) => edit(l, id, { text: editText }));
    editing = null;
  }
  const stop = (e: Event) => e.stopPropagation();

  let list = $derived(todayList($todos, $now.getTime()));
  let todayEvents = $derived(eventsOn($calendar.events, $now));
</script>

<section class="todo">
  <form onsubmit={submit}>
    <input class="new" use:typingField bind:value={text} placeholder={t('todoPlaceholder')} maxlength="120" />
    <input type="time" use:typingField bind:value={startTime} title={t('todoStart')} />
    <input type="time" use:typingField bind:value={endTime} title={t('todoEnd')} />
  </form>
  <ul>
    {#each list as item (item.id)}
      <li class:done={item.done}>
        <input type="checkbox" checked={item.done} onclick={stop} onchange={() => todos.update((l) => toggle(l, item.id, Date.now()))} />
        {#if editing === item.id}
          <!-- svelte-ignore a11y_autofocus -->
          <input class="edit" use:typingField bind:value={editText} autofocus onkeydown={(e) => e.key === 'Enter' && saveEdit(item.id)} onblur={() => saveEdit(item.id)} />
        {:else}
          <span class="text" role="button" tabindex="-1" ondblclick={() => { editing = item.id; editText = item.text; }}>{item.text}</span>
        {/if}
        {#if item.start}<span class="time">{hhmm(item.start)}{item.end ? `–${hhmm(item.end)}` : ''}</span>{/if}
        <button aria-label={t('todoDelete')} onclick={(e) => { stop(e); todos.update((l) => remove(l, item.id)); }}>✕</button>
      </li>
    {:else}
      <li class="empty">{t('todoEmpty')}</li>
    {/each}
  </ul>
  {#if todayEvents.length}
    <div class="events">
      <span class="label">{t('calToday')}</span>
      {#each todayEvents as e (e.uid + e.start)}
        <span class="ev">{e.allDay ? '' : hhmm(e.start) + ' '}{e.title}</span>
      {/each}
    </div>
  {/if}
  <div class="count">{t('todoDoneToday', { n: String(doneToday($todos, $now.getTime())) })}</div>
</section>

<style>
  .todo { display: flex; flex-direction: column; height: 100%; gap: 6px; padding-bottom: 12px; box-sizing: border-box; font-size: 12px; }
  form { display: flex; gap: 6px; }
  input { background: rgba(255,255,255,0.1); border: 0; border-radius: 8px; color: #fff; padding: 5px 8px; font: inherit; }
  input.new { flex: 1; }
  input[type='time'] { width: 78px; color-scheme: dark; }
  ul { list-style: none; margin: 0; padding: 0; overflow-y: auto; flex: 1; display: flex; flex-direction: column; gap: 2px; }
  li { display: flex; align-items: center; gap: 8px; padding: 3px 4px; border-radius: 6px; }
  li:hover { background: rgba(255,255,255,0.06); }
  li.done .text { text-decoration: line-through; opacity: 0.5; }
  li input[type='checkbox'] { accent-color: #9ef0b0; margin: 0; }
  .text { flex: 1; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .edit { flex: 1; padding: 2px 6px; }
  .time { opacity: 0.6; font-variant-numeric: tabular-nums; }
  li button { background: none; border: 0; color: #fff; opacity: 0; cursor: pointer; font-size: 11px; }
  li:hover button { opacity: 0.6; }
  .empty { opacity: 0.5; justify-content: center; }
  .events { display: flex; gap: 6px; align-items: center; overflow: hidden; white-space: nowrap; font-size: 11px; }
  .events .label { opacity: 0.6; }
  .events .ev { background: rgba(158,197,255,0.15); border-radius: 6px; padding: 1px 6px; }
  .count { font-size: 11px; opacity: 0.6; text-align: right; }
</style>

<script lang="ts">
  import { onMount } from 'svelte';
  import { listen } from '@tauri-apps/api/event';
  import General from './sections/General.svelte';
  import NotchSection from './sections/NotchSection.svelte';
  import MascotSection from './sections/MascotSection.svelte';
  import PagesSection from './sections/PagesSection.svelte';
  import MusicSection from './sections/MusicSection.svelte';
  import HudSection from './sections/HudSection.svelte';
  import PomodoroSection from './sections/PomodoroSection.svelte';
  import TodoSection from './sections/TodoSection.svelte';
  import WaterSection from './sections/WaterSection.svelte';
  import CalendarSection from './sections/CalendarSection.svelte';
  import ShelfSection from './sections/ShelfSection.svelte';
  import AiSection from './sections/AiSection.svelte';
  import VoiceSection from './sections/VoiceSection.svelte';
  import RemoteSection from './sections/RemoteSection.svelte';
  import WeatherSection from './sections/WeatherSection.svelte';
  import PrayerSection from './sections/PrayerSection.svelte';
  import WidgetsSection from './sections/WidgetsSection.svelte';
  import AboutSection from './sections/AboutSection.svelte';
  import NotifySection from './sections/NotifySection.svelte';
  import { form, loadForm } from './controls.svelte';

  import { filterSections, rowLabels } from './search';
  import { PAGE_ACCENT } from '../pages/meta';

  // Código de cada sección, solo para sacar las etiquetas de sus filas (palabras del buscador).
  const sources = import.meta.glob('./sections/*.svelte', { query: '?raw', import: 'default', eager: true }) as Record<string, string>;
  const kw = (file: string) => rowLabels(sources[`./sections/${file}.svelte`] ?? '');

  const sections = [
    { id: 'general', label: 'General', icon: '⚙️', color: '#636366', component: General, keywords: kw('General') },
    { id: 'notch', label: 'Pantalla', icon: '🖥️', color: '#0a84ff', component: NotchSection, keywords: ['notch', ...kw('NotchSection')] },
    { id: 'pages', label: 'Páginas', icon: '📑', color: '#5e5ce6', component: PagesSection, keywords: kw('PagesSection') },
    { id: 'music', label: 'Música y letras', icon: '🎵', color: PAGE_ACCENT.music, component: MusicSection, keywords: kw('MusicSection') },
    { id: 'pomodoro', label: 'Pomodoro', icon: '⏱️', color: PAGE_ACCENT.pomodoro, component: PomodoroSection, keywords: kw('PomodoroSection') },
    { id: 'todo', label: 'Tareas', icon: '✅', color: PAGE_ACCENT.todo, component: TodoSection, keywords: kw('TodoSection') },
    { id: 'water', label: 'Agua', icon: '💧', color: PAGE_ACCENT.water, component: WaterSection, keywords: kw('WaterSection') },
    { id: 'calendar', label: 'Calendario', icon: '📅', color: PAGE_ACCENT.calendar, component: CalendarSection, keywords: kw('CalendarSection') },
    { id: 'weather', label: 'Clima', icon: '🌤️', color: PAGE_ACCENT.weather, component: WeatherSection, keywords: kw('WeatherSection') },
    { id: 'prayer', label: 'Oración', icon: '🕌', color: PAGE_ACCENT.prayer, component: PrayerSection, keywords: kw('PrayerSection') },
    { id: 'widgets', label: 'Widgets', icon: '🧩', color: PAGE_ACCENT.widgets, component: WidgetsSection, keywords: kw('WidgetsSection') },
    { id: 'shelf', label: 'Estantería y OCR', icon: '🗂️', color: PAGE_ACCENT.shelf, component: ShelfSection, keywords: kw('ShelfSection') },
    { id: 'ai', label: 'Pregúntale a Nala', icon: '💬', color: PAGE_ACCENT.chat, component: AiSection, keywords: ['groq', ...kw('AiSection')] },
    { id: 'voice', label: 'Voz', icon: '🎙️', color: '#bf5af2', component: VoiceSection, keywords: ['micrófono', 'oye nala', 'hablar', ...kw('VoiceSection')] },
    { id: 'remote', label: 'Móvil', icon: '📱', color: '#30d158', component: RemoteSection, keywords: ['celular', 'teléfono', 'qr', 'control remoto', ...kw('RemoteSection')] },
    { id: 'hud', label: 'HUD y avisos', icon: '🔊', color: '#ff9f0a', component: HudSection, keywords: kw('HudSection') },
    { id: 'notify', label: 'Notificaciones', icon: '🔔', color: '#ff453a', component: NotifySection, keywords: kw('NotifySection') },
    { id: 'mascot', label: 'Mascota', icon: '⭐', color: '#ffd60a', component: MascotSection, keywords: kw('MascotSection') },
    { id: 'about', label: 'Acerca de', icon: 'ℹ️', color: '#8e8e93', component: AboutSection, keywords: ['versión', 'actualizaciones', ...kw('AboutSection')] },
  ];
  let query = $state('');
  let shown = $derived(filterSections(sections, query));
  let main = $derived(shown.filter((s) => s.id !== 'about'));
  let about = $derived(shown.find((s) => s.id === 'about'));
  let currentLabel = $derived(sections.find((s) => s.id === active)!.label);
  const fromHash = () => location.hash.slice(1);
  let active = $state(sections.some((s) => s.id === fromHash()) ? fromHash() : 'general');
  let Current = $derived(sections.find((s) => s.id === active)!.component);
  let ready = $state(false);

  onMount(async () => {
    listen<string>('nala://settings-section', (e) => {
      if (sections.some((s) => s.id === e.payload)) active = e.payload;
    });
    await loadForm().catch(() => {});
    ready = true;
  });
</script>

<div class="layout">
  <nav>
    <div class="brand">Nala</div>
    <input class="search" type="search" placeholder="🔍 Buscar ajuste" bind:value={query} />
    {#snippet item(s: (typeof sections)[number])}
      <button class:active={active === s.id} onclick={() => (active = s.id)}>
        <span class="sq" style:background={s.color}>{s.icon}</span>{s.label}
      </button>
    {/snippet}
    {#each main as s (s.id)}{@render item(s)}{/each}
    {#if about}<hr />{@render item(about)}{/if}
    {#if !shown.length}<p class="none">Sin resultados</p>{/if}
  </nav>
  <main>
    <h1>{currentLabel}</h1>
    {#if ready}<Current />{/if}
    {#if form.error}<p class="error">No se pudo guardar: {form.error}</p>{/if}
  </main>
</div>

<style>
  :global(html), :global(body) { margin: 0; height: 100%; background: #0b0b0d; color: #eee; font-family: 'Segoe UI Variable', 'Segoe UI', sans-serif; }
  /* Cada sección trae su propio h2; el título grande ya lo pone la ventana. */
  main > :global(h2:first-of-type) { display: none; }
  :global(h2), :global(h3) { margin: 18px 2px 8px; font-size: 11px; font-weight: 600; text-transform: uppercase; letter-spacing: 0.05em; opacity: 0.5; }
  :global(input[type='text']), :global(input[type='number']), :global(input[type='search']), :global(select) {
    background: #1c1c1f; color: #fff; border: 1px solid #2c2c30; border-radius: 8px; padding: 6px 10px; font: inherit;
  }
  :global(input[type='number']) { width: 64px; }
  :global(button) { font: inherit; }
  /* Solo botones sin estilo propio (Svelte pone una clase a los que lo tienen). */
  :global(main button:not([class])) { background: #1c1c1f; color: #fff; border: 1px solid #2c2c30; border-radius: 999px; padding: 6px 14px; cursor: pointer; }
  :global(main button:not([class]):hover:not(:disabled)) { background: #2c2c30; }
  /* Interruptor tipo píldora (todas las casillas de Ajustes). */
  :global(input[type='checkbox']) {
    appearance: none; position: relative; width: 34px; height: 20px; margin: 0; border-radius: 10px;
    background: #3a3a3d; cursor: pointer; transition: background 0.2s ease; flex-shrink: 0;
  }
  :global(input[type='checkbox'])::after {
    content: ''; position: absolute; top: 2px; left: 2px; width: 16px; height: 16px; border-radius: 50%;
    background: #fff; transition: transform 0.2s ease; box-shadow: 0 1px 3px rgba(0, 0, 0, 0.4);
  }
  :global(input[type='checkbox']:checked) { background: #30d158; }
  :global(input[type='checkbox']:checked)::after { transform: translateX(14px); }
  :global(input[type='checkbox']:focus-visible) { outline: 2px solid #0a84ff; outline-offset: 2px; }
  /* Filas seguidas = una tarjeta. */
  main :global(.row) { background: #161618; padding: 11px 14px; border-bottom: 1px solid #222; }
  main :global(:not(.row) + .row), main :global(.row:first-child) { border-radius: 12px 12px 0 0; }
  main :global(.row:not(:has(+ .row))) { border-radius: 0 0 12px 12px; border-bottom: 0; margin-bottom: 6px; }
  main :global(:not(.row) + .row:not(:has(+ .row))) { border-radius: 12px; }
  .layout { display: flex; height: 100vh; }
  nav { width: 210px; background: #000; padding: 18px 10px; display: flex; flex-direction: column; gap: 2px; overflow-y: auto; box-sizing: border-box; }
  .brand { font-weight: 700; font-size: 18px; margin: 0 8px 12px; }
  .search { margin: 0 2px 10px; padding: 7px 10px; }
  nav button { display: flex; align-items: center; gap: 10px; text-align: left; background: none; border: 0; color: #ccc; padding: 6px 8px; border-radius: 9px; cursor: pointer; }
  nav button.active, nav button:hover { background: #1c1c1f; color: #fff; }
  .sq { width: 24px; height: 24px; border-radius: 7px; display: flex; align-items: center; justify-content: center; font-size: 13px; flex-shrink: 0; }
  hr { border: 0; border-top: 1px solid #222; margin: 8px 6px; width: calc(100% - 12px); }
  .none { font-size: 12px; opacity: 0.5; margin: 6px 10px; }
  main { flex: 1; padding: 22px 28px; overflow-y: auto; }
  h1 { margin: 0 0 6px; font-size: 22px; font-weight: 700; }
  .error { color: #ff453a; }
</style>

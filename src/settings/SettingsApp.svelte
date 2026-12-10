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
  import { invoke } from '@tauri-apps/api/core';
  import nalaIcon from './nala-icon.png';
  import Glyph from '../lib/Glyph.svelte';

  import { filterSections, rowLabels } from './search';
  import { PAGE_ACCENT } from '../pages/meta';

  // Código de cada sección, solo para sacar las etiquetas de sus filas (palabras del buscador).
  const sources = import.meta.glob('./sections/*.svelte', { query: '?raw', import: 'default', eager: true }) as Record<string, string>;
  const kw = (file: string) => rowLabels(sources[`./sections/${file}.svelte`] ?? '');

  const sections = [
    { id: 'general', label: 'General', icon: 'gear', color: '#636366', component: General, keywords: kw('General') },
    { id: 'notch', label: 'Pantalla', icon: 'monitor', color: '#0a84ff', component: NotchSection, keywords: ['notch', ...kw('NotchSection')] },
    { id: 'pages', label: 'Páginas', icon: 'pages', color: '#5e5ce6', component: PagesSection, keywords: kw('PagesSection') },
    { id: 'music', label: 'Música y letras', icon: 'note', color: PAGE_ACCENT.music, component: MusicSection, keywords: kw('MusicSection') },
    { id: 'pomodoro', label: 'Pomodoro', icon: 'timer', color: PAGE_ACCENT.pomodoro, component: PomodoroSection, keywords: kw('PomodoroSection') },
    { id: 'todo', label: 'Tareas', icon: 'check', color: PAGE_ACCENT.todo, component: TodoSection, keywords: kw('TodoSection') },
    { id: 'water', label: 'Agua', icon: 'drop', color: PAGE_ACCENT.water, component: WaterSection, keywords: kw('WaterSection') },
    { id: 'calendar', label: 'Calendario', icon: 'calendar', color: PAGE_ACCENT.calendar, component: CalendarSection, keywords: kw('CalendarSection') },
    { id: 'weather', label: 'Clima', icon: 'cloud', color: PAGE_ACCENT.weather, component: WeatherSection, keywords: kw('WeatherSection') },
    { id: 'prayer', label: 'Oración', icon: 'moon', color: PAGE_ACCENT.prayer, component: PrayerSection, keywords: kw('PrayerSection') },
    { id: 'widgets', label: 'Widgets', icon: 'grid', color: PAGE_ACCENT.widgets, component: WidgetsSection, keywords: kw('WidgetsSection') },
    { id: 'shelf', label: 'Estantería y OCR', icon: 'tray', color: PAGE_ACCENT.shelf, component: ShelfSection, keywords: kw('ShelfSection') },
    { id: 'ai', label: 'Pregúntale a Nala', icon: 'chat', color: PAGE_ACCENT.chat, component: AiSection, keywords: ['groq', ...kw('AiSection')] },
    { id: 'voice', label: 'Voz', icon: 'mic', color: '#bf5af2', component: VoiceSection, keywords: ['micrófono', 'oye nala', 'hablar', 'entrenar', 'acento', 'costeño', 'mis palabras', ...kw('VoiceSection')] },
    { id: 'remote', label: 'Móvil', icon: 'phone', color: '#30d158', component: RemoteSection, keywords: ['celular', 'teléfono', 'qr', 'control remoto', ...kw('RemoteSection')] },
    { id: 'hud', label: 'HUD y avisos', icon: 'speaker', color: '#ff9f0a', component: HudSection, keywords: kw('HudSection') },
    { id: 'notify', label: 'Notificaciones', icon: 'bell', color: '#ff453a', component: NotifySection, keywords: kw('NotifySection') },
    { id: 'mascot', label: 'Mascota', icon: 'paw', color: '#e3a33b', component: MascotSection, keywords: kw('MascotSection') },
    { id: 'about', label: 'Acerca de', icon: 'info', color: '#8e8e93', component: AboutSection, keywords: ['versión', 'actualizaciones', ...kw('AboutSection')] },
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
  let version = $state('');

  onMount(async () => {
    listen<string>('nala://settings-section', (e) => {
      if (sections.some((s) => s.id === e.payload)) active = e.payload;
    });
    invoke<{ current: string }>('updates_status').then((st) => (version = st.current)).catch(() => {});
    await loadForm().catch(() => {});
    ready = true;
  });
</script>

<div class="layout">
  <nav>
    <button class="brand" onclick={() => (active = 'about')}>
      <img src={nalaIcon} alt="" />
      <span><b>Nala</b><small>{version ? `Versión ${version}` : 'Tu cachorrita del notch'}</small></span>
    </button>
    <input class="search" type="search" placeholder="🔍 Buscar ajuste" bind:value={query} />
    {#snippet item(s: (typeof sections)[number])}
      <button class:active={active === s.id} onclick={() => (active = s.id)}>
        <span class="sq" style:background={s.color}><Glyph name={s.icon} size={15} stroke={2.2} /></span>{s.label}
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
  /* Estilo tipo macOS: grises cálidos, barra lateral en panel y tarjetas agrupadas. */
  :global(html), :global(body) {
    margin: 0; height: 100%; background: #1e1f23; color: #ececf1;
    font-family: 'Segoe UI Variable Text', 'Segoe UI', -apple-system, sans-serif; font-size: 14px;
  }
  /* Cada sección trae su propio h2; el título grande ya lo pone la ventana. */
  main > :global(h2:first-of-type) { display: none; }
  /* Títulos de grupo: en minúscula, discretos, encima de cada tarjeta. */
  :global(h2), :global(h3) { margin: 22px 4px 8px; font-size: 13px; font-weight: 600; color: #9b9ca6; letter-spacing: 0; text-transform: none; opacity: 1; }
  :global(input[type='text']), :global(input[type='number']), :global(input[type='search']), :global(input[type='url']), :global(input[type='password']), :global(select), :global(textarea) {
    background: #34353b; color: #fff; border: 1px solid #44454c; border-radius: 8px; padding: 6px 10px; font: inherit; outline: none;
  }
  :global(input:focus-visible), :global(select:focus-visible), :global(textarea:focus-visible) { border-color: #0a84ff; box-shadow: 0 0 0 3px rgba(10, 132, 255, 0.3); }
  :global(input[type='number']) { width: 64px; }
  :global(button) { font: inherit; }
  /* Solo botones sin estilo propio (Svelte pone una clase a los que lo tienen). */
  :global(main button:not([class])) { background: #3a3b42; color: #fff; border: 0; border-radius: 8px; padding: 6px 14px; cursor: pointer; box-shadow: inset 0 0.5px 0 rgba(255, 255, 255, 0.12); }
  :global(main button:not([class]):hover:not(:disabled)) { background: #46474f; }
  :global(input[type='range']) { accent-color: #0a84ff; }
  /* Interruptor estilo macOS (todas las casillas de Ajustes). */
  :global(input[type='checkbox']) {
    appearance: none; position: relative; width: 44px; height: 26px; margin: 0; border-radius: 13px;
    background: #4a4b52; cursor: pointer; transition: background 0.2s ease; flex-shrink: 0;
  }
  :global(input[type='checkbox'])::after {
    content: ''; position: absolute; top: 2px; left: 2px; width: 22px; height: 22px; border-radius: 50%;
    background: #fff; transition: transform 0.22s cubic-bezier(0.3, 1.3, 0.5, 1); box-shadow: 0 2px 4px rgba(0, 0, 0, 0.35);
  }
  :global(input[type='checkbox']:checked) { background: #34c759; }
  :global(input[type='checkbox']:checked)::after { transform: translateX(18px); }
  :global(input[type='checkbox']:focus-visible) { outline: 2px solid #0a84ff; outline-offset: 2px; }
  /* Filas seguidas = una tarjeta, con separadores finos que no llegan al borde izquierdo. */
  main :global(.row) { position: relative; background: #2a2b30; padding: 12px 16px; border-bottom: 0; }
  main :global(.row:has(+ .row))::after { content: ''; position: absolute; left: 16px; right: 0; bottom: 0; height: 1px; background: #3a3b41; }
  main :global(:not(.row) + .row), main :global(.row:first-child) { border-radius: 12px 12px 0 0; }
  main :global(.row:not(:has(+ .row))) { border-radius: 0 0 12px 12px; margin-bottom: 6px; }
  main :global(:not(.row) + .row:not(:has(+ .row))) { border-radius: 12px; }
  .layout { display: flex; height: 100vh; padding: 10px; box-sizing: border-box; gap: 10px; }
  nav {
    width: 220px; background: #26272c; border-radius: 14px; padding: 12px 8px; display: flex; flex-direction: column; gap: 1px;
    overflow-y: auto; box-sizing: border-box; box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.05); scrollbar-width: thin; scrollbar-color: #44454c transparent;
  }
  .brand {
    display: flex !important; align-items: center; gap: 10px; margin: 0 0 10px; padding: 10px !important;
    background: #31323a !important; border-radius: 12px !important; color: #fff !important;
  }
  .brand img { width: 38px; height: 38px; border-radius: 9px; }
  .brand span { display: flex; flex-direction: column; line-height: 1.25; }
  .brand b { font-size: 15px; }
  .brand small { font-size: 12px; color: #c9a86a; }
  .search { margin: 0 2px 10px; padding: 7px 10px; }
  nav button { display: flex; align-items: center; gap: 10px; text-align: left; background: none; border: 0; color: #d6d6dc; padding: 6px 8px; border-radius: 8px; cursor: pointer; font-size: 14px; }
  nav button:hover { background: #303138; }
  nav button.active { background: #3a3b44; color: #fff; }
  .sq { width: 26px; height: 26px; border-radius: 7px; display: flex; align-items: center; justify-content: center; color: #fff; flex-shrink: 0; box-shadow: inset 0 0.5px 0 rgba(255, 255, 255, 0.25); }
  hr { border: 0; border-top: 1px solid #36373d; margin: 8px 6px; width: calc(100% - 12px); }
  .none { font-size: 12px; opacity: 0.5; margin: 6px 10px; }
  main { flex: 1; padding: 14px 22px 22px; overflow-y: auto; }
  main > :global(*) { max-width: 640px; }
  h1 { margin: 0 0 4px; font-size: 24px; font-weight: 700; letter-spacing: -0.01em; }
  .error { color: #ff453a; }
</style>

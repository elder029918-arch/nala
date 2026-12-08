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
  import WeatherSection from './sections/WeatherSection.svelte';
  import PrayerSection from './sections/PrayerSection.svelte';
  import WidgetsSection from './sections/WidgetsSection.svelte';
  import AboutSection from './sections/AboutSection.svelte';
  import NotifySection from './sections/NotifySection.svelte';
  import { form, loadForm } from './controls.svelte';

  const sections = [
    { id: 'general', label: 'General', component: General },
    { id: 'notch', label: 'Notch', component: NotchSection },
    { id: 'pages', label: 'Páginas', component: PagesSection },
    { id: 'music', label: 'Música y letras', component: MusicSection },
    { id: 'pomodoro', label: 'Pomodoro', component: PomodoroSection },
    { id: 'todo', label: 'Tareas', component: TodoSection },
    { id: 'water', label: 'Agua', component: WaterSection },
    { id: 'calendar', label: 'Calendario', component: CalendarSection },
    { id: 'weather', label: 'Clima', component: WeatherSection },
    { id: 'prayer', label: 'Oración', component: PrayerSection },
    { id: 'widgets', label: 'Widgets', component: WidgetsSection },
    { id: 'shelf', label: 'Estantería y OCR', component: ShelfSection },
    { id: 'ai', label: 'Pregúntale a Nala', component: AiSection },
    { id: 'hud', label: 'HUD y avisos', component: HudSection },
    { id: 'notify', label: 'Notificaciones', component: NotifySection },
    { id: 'mascot', label: 'Mascota', component: MascotSection },
    { id: 'about', label: 'Acerca de', component: AboutSection },
  ];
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
    {#each sections as s (s.id)}
      <button class:active={active === s.id} onclick={() => (active = s.id)}>{s.label}</button>
    {/each}
  </nav>
  <main>
    {#if ready}<Current />{/if}
    {#if form.error}<p class="error">No se pudo guardar: {form.error}</p>{/if}
  </main>
</div>

<style>
  :global(html), :global(body) { margin: 0; height: 100%; background: #15151f; color: #eee; font-family: 'Segoe UI Variable', 'Segoe UI', sans-serif; }
  :global(h2) { margin: 0 0 8px; font-size: 20px; }
  :global(input[type='text']), :global(input[type='number']), :global(select) {
    background: #23233a; color: #fff; border: 1px solid #34345a; border-radius: 8px; padding: 6px 10px; font: inherit;
  }
  :global(input[type='number']) { width: 64px; }
  :global(input[type='checkbox']) { width: 18px; height: 18px; accent-color: #9ec5ff; }
  .layout { display: flex; height: 100vh; }
  nav { width: 170px; background: #101018; padding: 20px 12px; display: flex; flex-direction: column; gap: 4px; }
  .brand { font-weight: 700; font-size: 18px; margin: 0 8px 16px; }
  nav button { text-align: left; background: none; border: 0; color: #ccc; padding: 9px 12px; border-radius: 8px; font: inherit; cursor: pointer; }
  nav button.active, nav button:hover { background: #23233a; color: #fff; }
  main { flex: 1; padding: 24px 28px; overflow-y: auto; }
  .error { color: #ff8a7a; }
</style>

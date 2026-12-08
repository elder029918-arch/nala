<script lang="ts">
  import { onMount } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import Row from '../Row.svelte';
  import { form, save } from '../controls.svelte';

  interface MonitorInfo { id: string; rect: { x: number; y: number; w: number; h: number }; scale: number; primary: boolean }
  let monitors = $state<MonitorInfo[]>([]);

  onMount(async () => {
    monitors = await invoke<MonitorInfo[]>('list_monitors_cmd').catch(() => []);
  });

  // Esquema de pantallas escalado a 260 px de ancho.
  let box = $derived.by(() => {
    if (!monitors.length) return null;
    const x1 = Math.min(...monitors.map((m) => m.rect.x));
    const y1 = Math.min(...monitors.map((m) => m.rect.y));
    const x2 = Math.max(...monitors.map((m) => m.rect.x + m.rect.w));
    const y2 = Math.max(...monitors.map((m) => m.rect.y + m.rect.h));
    const k = 260 / (x2 - x1);
    return { x1, y1, k, h: (y2 - y1) * k };
  });

  function current(m: MonitorInfo): boolean {
    return form.s.monitorId ? form.s.monitorId === m.id : m.primary;
  }

  function pick(m: MonitorInfo): void {
    form.s.monitorId = m.id;
    save();
  }
</script>

<h2>Notch</h2>
<Row label="Tamaño">
  <select bind:value={form.s.notchSize} onchange={save}>
    <option value="small">Pequeño</option>
    <option value="medium">Mediano</option>
    <option value="large">Grande</option>
    <option value="extraLarge">Extra grande</option>
  </select>
</Row>
<Row label="Notch mínimo" hint="Una píldora más pequeña cuando no suena nada">
  <input type="checkbox" bind:checked={form.s.minimalNotch} onchange={save} />
</Row>
<Row label="Posición">
  <select bind:value={form.s.attach} onchange={save}>
    <option value="joined">Pegado al borde superior</option>
    <option value="floating">Flotando justo debajo</option>
  </select>
</Row>
<Row label="Pantalla del notch" hint={monitors.length > 1 ? 'Haz clic en una pantalla para mover el notch' : 'Conecta otra pantalla para elegir dónde aparece'}>
  {#if box}
    <div class="screens" style:height="{box.h}px">
      {#each monitors as m (m.id)}
        <button
          class="screen" class:active={current(m)}
          style:left="{(m.rect.x - box.x1) * box.k}px" style:top="{(m.rect.y - box.y1) * box.k}px"
          style:width="{m.rect.w * box.k - 4}px" style:height="{m.rect.h * box.k - 4}px"
          onclick={() => pick(m)} title={m.id}
        >{m.primary ? 'Principal' : ''}</button>
      {/each}
    </div>
  {/if}
</Row>
<Row label="Ocultar en pantalla completa" hint="Juegos, vídeos y presentaciones">
  <input type="checkbox" bind:checked={form.s.hideInFullscreen} onchange={save} />
</Row>
<Row label="Ocultar el notch cuando no lo uso" hint="Se despliega al pasar el ratón por el borde de arriba; la música, la mascota y los avisos se siguen viendo">
  <input type="checkbox" bind:checked={form.s.hideWhenIdle} onchange={save} />
</Row>
<Row label="Abrir el notch">
  <select bind:value={form.s.openOn} onchange={save}>
    <option value="hover">Al pasar el ratón</option>
    <option value="click">Con un clic</option>
  </select>
</Row>
<Row label="Velocidad de animación" hint="{form.s.animationSpeed.toFixed(1)}×">
  <input type="range" min="0.5" max="2" step="0.1" bind:value={form.s.animationSpeed} onchange={save} />
</Row>
<Row label="Desenfoque de movimiento" hint="El contenido se enfoca al abrir">
  <input type="checkbox" bind:checked={form.s.motionBlur} onchange={save} />
</Row>
<Row label="Fondo de vidrio" hint="Translúcido si Windows lo permite; apagado, negro puro">
  <input type="checkbox" bind:checked={form.s.glass} onchange={save} />
</Row>
{#if form.s.glass}
  <Row label="Tinte del vidrio">
    <input type="color" bind:value={form.s.glassTint} onchange={save} />
  </Row>
{/if}
<Row label="Anillo junto al reloj">
  <select bind:value={form.s.ring} onchange={save}>
    <option value="battery">Batería</option>
    <option value="water">Agua de hoy</option>
    <option value="tasks">Tareas de hoy</option>
    <option value="none">Ninguno</option>
  </select>
</Row>

<style>
  .screens { position: relative; width: 260px; }
  .screen {
    position: absolute; border: 2px solid rgba(255,255,255,0.25); border-radius: 6px;
    background: rgba(255,255,255,0.06); color: #fff; font-size: 11px; cursor: pointer;
  }
  .screen.active { border-color: #9ec5ff; background: rgba(158,197,255,0.18); }
</style>

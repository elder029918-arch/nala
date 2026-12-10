<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import Row from '../Row.svelte';
  import { form, save } from '../controls.svelte';

  let info = $state<{ url: string; qrSvg: string; remoteIp: string | null } | null>(null);
  let error = $state('');

  async function refresh() {
    if (!form.s.remote.enabled) {
      info = null;
      error = '';
      return;
    }
    try {
      info = await invoke<{ url: string; qrSvg: string; remoteIp: string | null }>('remote_info');
      error = '';
    } catch (e) {
      info = null;
      error = String(e);
    }
  }
  $effect(() => {
    void form.s.remote.enabled;
    refresh();
  });

  async function toggle() {
    await save();
    refresh();
  }
  async function newToken() {
    try {
      info = await invoke<{ url: string; qrSvg: string; remoteIp: string | null }>('remote_new_token');
      error = '';
    } catch (e) {
      error = String(e);
    }
  }
</script>

<h2>Móvil</h2>
<Row label="Permitir el control desde el móvil" hint="Música, volumen, abrir apps y hablarle a Nala desde el navegador del móvil">
  <input type="checkbox" bind:checked={form.s.remote.enabled} onchange={toggle} />
</Row>
{#if form.s.remote.enabled}
  <Row label="Mouse y teclado" hint="El móvil mueve el puntero, hace clic y escribe en el PC. Quien tenga el enlace controla el equipo">
    <input type="checkbox" bind:checked={form.s.remote.input} onchange={save} />
  </Row>
  <Row label="Ver la pantalla" hint="El móvil ve en vivo lo que hay en la pantalla principal (sin sonido). Mientras alguien la mira, Nala te avisa en el PC">
    <input type="checkbox" bind:checked={form.s.remote.screen} onchange={save} />
  </Row>
  {#if info}
    <div class="qr">
      <!-- SVG generado en Rust a partir de la dirección local; no viene de fuera. -->
      <div class="code">{@html info.qrSvg}</div>
      <div class="how">
        <p>Escanéalo con la cámara del móvil o con la app de Nala para Android (en la misma Wi-Fi).</p>
        <p class="url">{info.url.replace(/&(fp|alt)=[^&]+/g, '')}</p>
        <button onclick={newToken}>Generar enlace nuevo</button>
        <p class="small">El enlace nuevo deja sin acceso a los móviles que usaban el anterior.</p>
      </div>
    </div>
    <div class="away" class:ready={!!info.remoteIp}>
      <b>Fuera de casa</b>
      {#if info.remoteIp}
        <p>Listo: Tailscale está conectado en este PC ({info.remoteIp}). Con Tailscale abierto en el móvil, la app de Android llega a Nala desde cualquier red. Si emparejaste antes de instalarlo, escanea este código otra vez.</p>
      {:else}
        <p>Para usar el móvil fuera de tu Wi-Fi, instala <b>Tailscale</b> (tailscale.com/download) en este PC y en el móvil, entra con la misma cuenta en los dos y vuelve a abrir esta página. Es una red privada y cifrada entre tus dispositivos: no hace falta abrir puertos del router.</p>
      {/if}
    </div>
  {:else if error}
    <p class="err">{error}</p>
  {/if}
  <p class="note">En casa funciona en tu red local (o en la zona Wi-Fi del móvil, sin necesidad de datos); fuera de casa, con Tailscale. La primera vez Windows te pedirá permiso en el cortafuegos: permite las <b>redes privadas</b>.</p>
  <p class="note">La conexión va cifrada con un certificado propio de este PC, así que el móvil avisará de que «no es privada» la primera vez: toca <b>Configuración avanzada → Acceder</b>. Hace falta para usar el micrófono del móvil.</p>
{/if}

<style>
  .away { background: #2a2b30; border-radius: 12px; padding: 12px 14px; margin: 0 0 12px; font-size: 13px; }
  .away p { margin: 4px 0 0; opacity: 0.8; }
  .away.ready b { color: #34c759; }
  .qr { display: flex; gap: 18px; align-items: center; margin: 8px 0 12px; }
  .code { background: #fff; border-radius: 14px; padding: 8px; line-height: 0; flex-shrink: 0; }
  .code :global(svg) { width: 170px; height: 170px; }
  .how p { margin: 0 0 8px; font-size: 13px; }
  .url { font-family: ui-monospace, Consolas, monospace; font-size: 11px !important; opacity: 0.6; word-break: break-all; }
  .small { font-size: 11px !important; opacity: 0.55; margin-top: 8px !important; }
  .err { color: #ff8a7a; font-size: 13px; }
  .note { font-size: 12px; opacity: 0.7; margin-top: 12px; line-height: 1.5; }
</style>

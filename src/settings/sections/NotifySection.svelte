<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { onMount } from 'svelte';
  import Row from '../Row.svelte';
  import { form, save } from '../controls.svelte';
  import { STATUS_TEXT, type NotifyStatus } from '../../features/notify/store';

  let status = $state<NotifyStatus>('noIdentity');
  const refresh = async () => (status = await invoke<NotifyStatus>('notify_status').catch(() => 'unsupported' as const));
  onMount(refresh);

  async function ask() {
    await invoke('notify_request').catch(() => {});
    setTimeout(refresh, 1500);
  }
</script>

<h2>Notificaciones</h2>
<Row label="Estado" hint={STATUS_TEXT[status]}>
  {#if status === 'pending' || status === 'denied'}
    <button onclick={ask}>Pedir permiso</button>
  {:else}
    <button onclick={refresh}>Comprobar de nuevo</button>
  {/if}
</Row>
<Row label="Mostrar notificaciones" hint="Píldora en el notch y lista en la página Hoy">
  <input type="checkbox" bind:checked={form.s.notifications.enabled} onchange={save} />
</Row>
<Row label="Mostrar vista previa del mensaje" hint="Apagado: solo quién la envió (privacidad)">
  <input type="checkbox" bind:checked={form.s.notifications.preview} onchange={save} />
</Row>
<p class="note">Las notificaciones solo viven en memoria: no se guardan en disco ni salen del PC.</p>

<style>
  .note { font-size: 12px; opacity: 0.7; }
</style>

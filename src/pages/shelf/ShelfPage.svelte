<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { shelf, pathInfo } from '../../features/shelf/store';
  import { removeItem, type ShelfItem } from '../../features/shelf/model';
  import { clips, copyClip, clearClips } from '../../features/clipboard/store';
  import { settings } from '../../lib/settings';
  import { t } from '../../lib/i18n/es';

  let tab = $state<'files' | 'clips'>('files');
  let missing = $state<Set<string>>(new Set());
  let flash = $state<string | null>(null);

  // Comprueba qué archivos siguen existiendo cada vez que cambia la lista o se abre la página.
  $effect(() => {
    const paths = $shelf.map((i) => i.path);
    pathInfo(paths).then((info) => {
      missing = new Set(paths.filter((_, i) => !info[i]?.exists));
    });
  });

  const stop = (e: Event) => e.stopPropagation();
  const showFlash = (key: string) => {
    flash = key;
    setTimeout(() => flash === key && (flash = null), 1200);
  };

  function icon(item: ShelfItem): string {
    if (item.isDir) return '📁';
    const ext = item.name.split('.').pop()?.toLowerCase() ?? '';
    if (['png', 'jpg', 'jpeg', 'gif', 'webp', 'bmp', 'svg', 'heic'].includes(ext)) return '🖼️';
    if (['mp3', 'wav', 'flac', 'm4a', 'ogg'].includes(ext)) return '🎵';
    if (['mp4', 'mkv', 'mov', 'avi', 'webm'].includes(ext)) return '🎬';
    if (['zip', 'rar', '7z', 'tar', 'gz'].includes(ext)) return '🗜️';
    if (ext === 'pdf') return '📕';
    return '📄';
  }

  // Arrastrar fuera: tras moverse 6 px con el botón pulsado, Windows toma el control del arrastre.
  let downAt: { x: number; y: number; path: string } | null = null;
  function down(e: PointerEvent, item: ShelfItem) {
    if (e.button !== 0 || missing.has(item.path)) return;
    downAt = { x: e.clientX, y: e.clientY, path: item.path };
  }
  function move(e: PointerEvent) {
    if (!downAt || Math.hypot(e.clientX - downAt.x, e.clientY - downAt.y) < 6) return;
    const path = downAt.path;
    downAt = null;
    invoke('shelf_drag_out', { path }).catch(() => {});
  }

  function open(e: MouseEvent, item: ShelfItem) {
    stop(e);
    if (!missing.has(item.path)) invoke('shelf_open', { path: item.path }).catch(() => {});
  }
  function copy(e: MouseEvent, item: ShelfItem) {
    stop(e);
    invoke<boolean>('shelf_copy', { paths: [item.path] }).then((ok) => ok && showFlash(item.path)).catch(() => {});
  }
  function remove(e: MouseEvent, item: ShelfItem) {
    stop(e);
    shelf.update((l) => removeItem(l, item.path));
  }
  function copyText(e: MouseEvent, text: string, key: string) {
    stop(e);
    copyClip(text).then(() => showFlash(key));
  }
  const time = (ms: number) => new Date(ms).toLocaleTimeString('es', { hour: '2-digit', minute: '2-digit', hour12: false });
</script>

<svelte:window onpointerup={() => (downAt = null)} onpointermove={move} />

<section class="shelf">
  <div class="tabs">
    <button class:on={tab === 'files'} onclick={(e) => { stop(e); tab = 'files'; }}>{t('shelfFiles')}</button>
    <button class:on={tab === 'clips'} onclick={(e) => { stop(e); tab = 'clips'; }}>{t('shelfClipboard')}</button>
  </div>

  {#if tab === 'files'}
    {#if $shelf.length === 0}
      <p class="empty">{t('shelfEmpty')}</p>
    {:else}
      <ul class="files">
        {#each $shelf as item (item.path)}
          <li class:missing={missing.has(item.path)} title={missing.has(item.path) ? t('shelfMissing') : item.path}>
            <button class="file" onpointerdown={(e) => down(e, item)} onclick={(e) => open(e, item)}>
              <span class="ico">{icon(item)}</span>
              <span class="name">{item.name}</span>
            </button>
            <div class="acts">
              {#if flash === item.path}<span class="ok">{t('shelfCopied')}</span>{/if}
              {#if !missing.has(item.path)}<button aria-label={t('shelfCopy')} title={t('shelfCopy')} onclick={(e) => copy(e, item)}>⧉</button>{/if}
              <button aria-label={t('shelfRemove')} title={t('shelfRemove')} onclick={(e) => remove(e, item)}>✕</button>
            </div>
          </li>
        {/each}
      </ul>
    {/if}
  {:else if !$settings.clipboard.enabled}
    <p class="empty">{t('clipOff')}</p>
  {:else if $clips.length === 0}
    <p class="empty">{t('clipEmpty')}</p>
  {:else}
    <ul class="clips">
      {#each $clips as c, i (c.at + ':' + i)}
        <li>
          <button class="clip" onclick={(e) => copyText(e, c.text, 'c' + c.at)} title={c.text.slice(0, 400)}>
            <span class="txt">{c.text.replace(/\s+/g, ' ').slice(0, 140)}</span>
            <span class="time">{flash === 'c' + c.at ? t('shelfCopied') : time(c.at)}</span>
          </button>
        </li>
      {/each}
    </ul>
    <button class="clear" onclick={(e) => { stop(e); clearClips(); }}>{t('clipClear')}</button>
  {/if}
</section>

<style>
  .shelf { display: flex; flex-direction: column; height: 100%; gap: 6px; font-size: 12px; }
  .tabs { display: flex; gap: 4px; }
  .tabs button { background: none; border: 0; color: inherit; opacity: 0.55; padding: 2px 8px; border-radius: 8px; font: inherit; cursor: pointer; }
  .tabs button.on { opacity: 1; background: rgba(255, 255, 255, 0.12); }
  .empty { opacity: 0.6; text-align: center; margin: auto; }
  ul { list-style: none; margin: 0; padding: 0; overflow-y: auto; flex: 1; }
  .files { display: grid; grid-template-columns: repeat(auto-fill, minmax(150px, 1fr)); gap: 4px; align-content: start; }
  .files li { display: flex; align-items: center; border-radius: 8px; background: rgba(255, 255, 255, 0.06); }
  .files li.missing { opacity: 0.4; }
  .file { flex: 1; min-width: 0; display: flex; align-items: center; gap: 6px; background: none; border: 0; color: inherit; font: inherit; padding: 5px 6px; cursor: pointer; text-align: left; }
  .name { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .acts { display: flex; align-items: center; gap: 2px; padding-right: 4px; }
  .acts button { background: none; border: 0; color: inherit; opacity: 0.6; cursor: pointer; font-size: 11px; padding: 2px 3px; }
  .acts button:hover { opacity: 1; }
  .ok { font-size: 10px; color: #9ef0b0; }
  .clips li + li { margin-top: 2px; }
  .clip { width: 100%; display: flex; gap: 8px; justify-content: space-between; background: rgba(255, 255, 255, 0.05); border: 0; border-radius: 6px; color: inherit; font: inherit; padding: 4px 8px; cursor: pointer; text-align: left; }
  .clip:hover { background: rgba(255, 255, 255, 0.12); }
  .txt { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .time { opacity: 0.5; flex-shrink: 0; }
  .clear { align-self: flex-end; background: none; border: 0; color: inherit; opacity: 0.55; font: inherit; font-size: 11px; cursor: pointer; }
</style>

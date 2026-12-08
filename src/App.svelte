<script lang="ts">
  import { t } from './lib/i18n/es';
</script>

<main class="notch-root">{t('appName')}</main>

<style>
  :global(html), :global(body) {
    margin: 0;
    background: transparent;
    overflow: hidden;
    font-family: 'Segoe UI Variable', 'Segoe UI', sans-serif;
    user-select: none;
  }
  .notch-root { color: white; }
</style>

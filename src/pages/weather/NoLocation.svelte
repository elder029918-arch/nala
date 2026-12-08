<script lang="ts">
  import { openSettingsAt } from '../../features/weather/store';
</script>

<div class="none">
  <span>Elige tu ciudad en Ajustes → Clima</span>
  <button onclick={(e) => { e.stopPropagation(); openSettingsAt('weather'); }}>Elegir ciudad</button>
</div>

<style>
  .none { display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 8px; height: 100%; font-size: 13px; opacity: 0.85; }
  button { background: rgba(255,255,255,0.14); color: #fff; border: 0; border-radius: 12px; padding: 5px 12px; font: inherit; font-size: 12px; cursor: pointer; }
</style>

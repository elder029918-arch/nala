<script lang="ts">
  import { now, formatTime, formatDate } from '../../lib/clock';
  import { settings } from '../../lib/settings';
  import { power } from '../../lib/power';
  import StatusRing from '../../notch/StatusRing.svelte';
</script>

<section class="home">
  <div class="time">{formatTime($now)}</div>
  <div class="date">{formatDate($now)}</div>
  {#if $settings.ring === 'battery' && $power.hasBattery}
    <div class="battery">
      <StatusRing value={$power.percent} charging={$power.ac === true} size={22} />
      <span>{$power.percent ?? '–'} %</span>
    </div>
  {/if}
</section>

<style>
  .home { display: flex; flex-direction: column; align-items: center; justify-content: center; height: 100%; gap: 4px; }
  .time { font-size: 44px; font-weight: 600; letter-spacing: -1px; line-height: 1; }
  .date { font-size: 14px; opacity: 0.75; }
  .battery { display: flex; align-items: center; gap: 6px; font-size: 13px; opacity: 0.85; margin-top: 6px; }
</style>

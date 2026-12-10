<script lang="ts">
  // Perrito robot acostado dentro del notch: encendido (ojos de luz, antena que parpadea,
  // cola que se mueve) o en reposo (visor apagado y luz lenta).
  import type { NotchPup } from './notchPup';
  let { state, height = 20 }: { state: NotchPup; height?: number } = $props();
</script>

<svg class="nap {state}" viewBox="0 0 48 24" height={height} width={height * 2} aria-label={state === 'asleep' ? 'El perrito robot está en reposo' : 'El perrito robot está encendido'}>
  <g class="tail">
    <path d="M42.6 16.6 L46.4 11.6" stroke="#8C98A6" stroke-width="1.4" stroke-linecap="round" />
    <circle cx="46.6" cy="11.2" r="1.3" fill="#5ED0E0" />
  </g>
  <g class="breath">
    <rect x="18" y="12" width="26" height="10.4" rx="5.2" fill="#B9C3CE" />
    <path d="M24 12.4 v9.6 M37 12.4 v9.6" stroke="#97A3B0" stroke-width="0.7" />
    <rect x="27.5" y="15" width="6" height="3.4" rx="1.2" fill="#2B3440" />
    <circle class="core" cx="30.5" cy="16.7" r="0.9" fill="#5ED0E0" />
    <rect x="34" y="20.2" width="7" height="2.4" rx="1.2" fill="#8C98A6" />
    <g class="head">
      <path d="M8.6 9.6 L9.6 3.2 L14 6.6z M25.4 9.6 L24.4 3.2 L20 6.6z" fill="#8C98A6" />
      <line x1="17" y1="5" x2="17" y2="1.6" stroke="#8C98A6" stroke-width="0.9" />
      <circle class="light" cx="17" cy="1.3" r="1.1" fill={state === 'asleep' ? '#F2A33A' : '#5ED0E0'} />
      <rect x="8" y="5" width="18" height="14.6" rx="5.6" fill="#D6DEE6" />
      <rect x="10" y="8.4" width="14" height="6.4" rx="3.2" fill="#1B2430" />
      <rect x="14.6" y="16.2" width="4.8" height="2.4" rx="1.2" fill="#9AA6B3" />
      {#if state === 'asleep'}
        <path d="M12.4 11.8 h3 M18.6 11.8 h3" stroke="#3E5C66" stroke-width="0.9" stroke-linecap="round" />
      {:else}
        <g class="eyes">
          <rect x="12" y="10" width="3.4" height="3.2" rx="1.2" fill="#5ED0E0" />
          <rect x="18.6" y="10" width="3.4" height="3.2" rx="1.2" fill="#5ED0E0" />
          <rect x="12.6" y="10.5" width="1" height="1" rx="0.4" fill="#E8FDFF" />
          <rect x="19.2" y="10.5" width="1" height="1" rx="0.4" fill="#E8FDFF" />
        </g>
      {/if}
    </g>
    <!-- patas delanteras -->
    <rect x="9" y="20" width="7" height="3.2" rx="1.6" fill="#9AA6B3" />
    <rect x="18" y="20" width="7" height="3.2" rx="1.6" fill="#9AA6B3" />
  </g>
  {#if state === 'asleep'}
    <g class="zzz" fill="#fff">
      <text x="27" y="7" font-size="5" font-weight="700">z</text>
      <text x="31" y="4.5" font-size="3.6" font-weight="700">z</text>
    </g>
  {/if}
</svg>

<style>
  .nap { display: block; overflow: visible; flex-shrink: 0; }
  .eyes { transform-origin: 17px 11.6px; animation: blink 4.8s infinite; }
  .awake .light { animation: pulse 1.6s ease-in-out infinite; }
  .asleep .light { animation: pulse 4s ease-in-out infinite; }
  .awake .core { animation: pulse 2.2s ease-in-out infinite; }
  .asleep .core { opacity: 0.3; }
  .awake .tail { transform-origin: 42.6px 16.6px; animation: wag 1.2s ease-in-out infinite; }
  .asleep .breath { transform-origin: 30px 24px; animation: breathe 4s ease-in-out infinite; }
  .zzz text { animation: float 3s ease-in-out infinite; opacity: 0; }
  .zzz text:nth-child(2) { animation-delay: 1.2s; }
  @keyframes blink { 0%, 93%, 100% { transform: scaleY(1); } 96% { transform: scaleY(0.15); } }
  @keyframes pulse { 0%, 100% { opacity: 1; } 50% { opacity: 0.35; } }
  @keyframes wag { 0%, 100% { transform: rotate(0deg); } 50% { transform: rotate(-18deg); } }
  @keyframes breathe { 0%, 100% { transform: scaleY(1); } 50% { transform: scaleY(1.03); } }
  @keyframes float { 0% { transform: translateY(2px); opacity: 0; } 40% { opacity: 0.9; } 100% { transform: translateY(-3px); opacity: 0; } }
  @media (prefers-reduced-motion: reduce) { .eyes, .tail, .breath, .light, .core, .zzz text { animation: none !important; } .zzz text { opacity: 0.8; } }
</style>

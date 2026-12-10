<script lang="ts">
  // Perrito robot acostado dentro del notch: encendido (ojos de luz, antena que parpadea,
  // cola que se mueve) o en reposo (visor apagado y luz lenta).
  import type { NotchPup } from './notchPup';
  import type { PetMood } from './petMood';
  let { state, height = 20, mood = 'idle' }: { state: NotchPup; height?: number; mood?: PetMood } = $props();
  // Si está hablando, bailando, enojado o feliz, está encendido.
  let st = $derived<NotchPup>(mood !== 'idle' ? 'awake' : state);
  let eye = $derived(mood === 'angry' ? '#FF5A4E' : '#5ED0E0');
</script>

<svg class="nap {st} {mood}" viewBox="0 0 48 24" height={height} width={height * 2} aria-label={st === 'asleep' ? 'El perrito robot está en reposo' : 'El perrito robot está encendido'}>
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
      <circle class="light" cx="17" cy="1.3" r="1.1" fill={st === 'asleep' ? '#F2A33A' : eye} />
      <rect x="8" y="5" width="18" height="14.6" rx="5.6" fill="#D6DEE6" />
      <rect x="10" y="8.4" width="14" height="6.4" rx="3.2" fill="#1B2430" />
      <rect class="grille" x="14.6" y="16.2" width="4.8" height="2.4" rx="1.2" fill={mood === 'talk' ? '#5ED0E0' : mood === 'happy' ? '#7BE38A' : '#9AA6B3'} />
      {#if st === 'asleep'}
        <path d="M12.4 11.8 h3 M18.6 11.8 h3" stroke="#3E5C66" stroke-width="0.9" stroke-linecap="round" />
      {:else if mood === 'happy'}
        <path d="M12 12.8 l1.7 -2 l1.7 2 M18.6 12.8 l1.7 -2 l1.7 2" stroke="#5ED0E0" stroke-width="1.1" fill="none" stroke-linecap="round" stroke-linejoin="round" />
      {:else}
        <g class="eyes">
          <rect x="12" y="10" width="3.4" height="3.2" rx="1.2" fill={eye} />
          <rect x="18.6" y="10" width="3.4" height="3.2" rx="1.2" fill={eye} />
          <rect x="12.6" y="10.5" width="1" height="1" rx="0.4" fill="#E8FDFF" />
          <rect x="19.2" y="10.5" width="1" height="1" rx="0.4" fill="#E8FDFF" />
        </g>
        {#if mood === 'angry'}
          <path d="M11.4 9.4 L15.4 10.4 M22.6 9.4 L18.6 10.4" stroke="#FF5A4E" stroke-width="0.9" stroke-linecap="round" />
        {/if}
      {/if}
    </g>
    <!-- patas delanteras -->
    <rect x="9" y="20" width="7" height="3.2" rx="1.6" fill="#9AA6B3" />
    <rect x="18" y="20" width="7" height="3.2" rx="1.6" fill="#9AA6B3" />
  </g>
  {#if st === 'asleep'}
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
  .talk .grille { animation: pulse 0.3s ease-in-out infinite; }
  .happy .tail, .dance .tail { animation-duration: 0.45s !important; }
  @media (prefers-reduced-motion: reduce) { .eyes, .tail, .breath, .light, .core, .grille, .zzz text { animation: none !important; } .zzz text { opacity: 0.8; } }
</style>

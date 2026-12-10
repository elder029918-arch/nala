<script lang="ts">
  // La cachorrita acostada dentro del notch: despierta (parpadea, mueve la cola) o dormida.
  import type { NotchPup } from './notchPup';
  import type { PetMood } from './petMood';
  let { state, height = 20, mood = 'idle' }: { state: NotchPup; height?: number; mood?: PetMood } = $props();
  // Si está hablando, bailando, enojada o feliz, está despierta.
  let st = $derived<NotchPup>(mood !== 'idle' ? 'awake' : state);
</script>

<svg class="nap {st} {mood}" viewBox="0 0 48 24" height={height} width={height * 2} aria-label={st === 'asleep' ? 'Nala está dormida' : 'Nala está descansando'}>
  <path class="tail" d="M42 17 q6 -1 5 -8 q-2 4 -6 5z" fill="#D9933E" />
  <g class="breath">
    <ellipse cx="31" cy="17.5" rx="14" ry="6" fill="#E8A94F" />
    <ellipse cx="37" cy="21.5" rx="4" ry="1.8" fill="#F7DCA8" />
    <g class="head">
      <ellipse cx="9.5" cy="14" rx="3.2" ry="6.2" fill="#C27A2C" transform="rotate(16 9.5 14)" />
      <ellipse cx="24.5" cy="14" rx="3.2" ry="6.2" fill="#C27A2C" transform="rotate(-16 24.5 14)" />
      <circle cx="17" cy="12.5" r="8.6" fill="#E8A94F" />
      <path d="M13 5.4 q4 -2.4 8 0 q-4 2 -8 0z" fill="#F2C278" />
      <ellipse cx="17" cy="16.3" rx="5" ry="3.4" fill="#F7DCA8" />
      <ellipse cx="17" cy="14.6" rx="1.7" ry="1.25" fill="#2A1A10" />
      {#if st === 'asleep'}
        <path d="M11.8 11.6 q1.7 1.5 3.4 0 M18.8 11.6 q1.7 1.5 3.4 0" stroke="#2A1A10" stroke-width="1" fill="none" stroke-linecap="round" />
      {:else if mood === 'happy'}
        <path d="M11.9 12.0 q1.6 -2.2 3.2 0 M18.9 12.0 q1.6 -2.2 3.2 0" stroke="#2A1A10" stroke-width="1.1" fill="none" stroke-linecap="round" />
      {:else}
        <g class="eyes">
          <circle cx="13.5" cy="11.4" r="1.55" fill="#2A1A10" />
          <circle cx="20.5" cy="11.4" r="1.55" fill="#2A1A10" />
          <circle cx="14.1" cy="10.8" r="0.5" fill="#fff" />
          <circle cx="21.1" cy="10.8" r="0.5" fill="#fff" />
        </g>
        {#if mood === 'angry'}
          <path d="M11.5 8.2 L15.1 9.6 M22.5 8.2 L18.9 9.6" stroke="#2A1A10" stroke-width="1.1" stroke-linecap="round" />
        {/if}
      {/if}
      {#if mood === 'talk'}<ellipse class="mouth" cx="17" cy="17.9" rx="1.3" ry="1" fill="#5A1F22" />{/if}
      {#if mood === 'happy'}<path d="M15.4 17.5 q1.6 1.8 3.2 0" stroke="#2A1A10" stroke-width="0.8" fill="#5A1F22" stroke-linecap="round" />{/if}
    </g>
    <!-- la cabeza descansa sobre las patas -->
    <ellipse cx="12.5" cy="21.6" rx="3.4" ry="1.9" fill="#F7DCA8" />
    <ellipse cx="21.5" cy="21.6" rx="3.4" ry="1.9" fill="#F7DCA8" />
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
  .eyes { transform-origin: 17px 11.4px; animation: blink 4.5s infinite; }
  .awake .tail { transform-origin: 42px 17px; animation: wag 1.6s ease-in-out infinite; }
  .asleep .breath { transform-origin: 30px 24px; animation: breathe 3.6s ease-in-out infinite; }
  .zzz text { animation: float 3s ease-in-out infinite; opacity: 0; }
  .zzz text:nth-child(2) { animation-delay: 1.2s; }
  @keyframes blink { 0%, 93%, 100% { transform: scaleY(1); } 96% { transform: scaleY(0.1); } }
  @keyframes wag { 0%, 100% { transform: rotate(0deg); } 50% { transform: rotate(-14deg); } }
  @keyframes breathe { 0%, 100% { transform: scaleY(1); } 50% { transform: scaleY(1.05); } }
  @keyframes float { 0% { transform: translateY(2px); opacity: 0; } 40% { opacity: 0.9; } 100% { transform: translateY(-3px); opacity: 0; } }
  .talk .mouth { transform-box: fill-box; transform-origin: center; animation: talk 0.26s ease-in-out infinite alternate; }
  @keyframes talk { from { transform: scaleY(0.25); } to { transform: scaleY(1); } }
  .happy .tail, .dance .tail { animation-duration: 0.45s !important; }
  @media (prefers-reduced-motion: reduce) { .eyes, .tail, .breath, .zzz text, .mouth { animation: none !important; } .zzz text { opacity: 0.8; } }
</style>

<script lang="ts">
  // Lorito verde en su rama dentro del notch: despierto (parpadea, mueve la cabeza) o dormido.
  import type { NotchPup } from './notchPup';
  import type { PetMood } from './petMood';
  let { state, height = 20, mood = 'idle' }: { state: NotchPup; height?: number; mood?: PetMood } = $props();
  // Si está hablando, bailando, enojada o feliz, está despierta.
  let st = $derived<NotchPup>(mood !== 'idle' ? 'awake' : state);
</script>

<svg class="nap {st} {mood}" viewBox="0 0 48 24" height={height} width={height * 2} aria-label={st === 'asleep' ? 'El lorito está dormido' : 'El lorito está despierto'}>
  <!-- rama -->
  <path d="M6 20.6 q18 -1.6 36 0.4" stroke="#8B5A2B" stroke-width="2.2" fill="none" stroke-linecap="round" />
  <path d="M35 20.4 q3 -2.4 5.4 -2.2" stroke="#8B5A2B" stroke-width="1.2" fill="none" stroke-linecap="round" />
  <ellipse cx="41" cy="17.8" rx="1.8" ry="1" fill="#5FA845" transform="rotate(-20 41 17.8)" />
  <g class="breath">
    <!-- cola larga por detrás de la rama -->
    <path d="M22.4 18 L20.6 24 L23.2 23.4 L25.4 24 L25.6 18z" fill="#2F7FD0" />
    <ellipse cx="24" cy="13.6" rx="5.6" ry="7.4" fill="#3FB34F" />
    <ellipse cx="24" cy="15.4" rx="3.4" ry="4.8" fill="#9BD65A" />
    <path class="wing" d="M18.6 10.6 q-1.8 5 0.8 9.4 q2.6 -3.6 1.4 -9z" fill="#2E8E3E" />
    <path d="M29.4 10.6 q1.8 5 -0.8 9.4 q-2.6 -3.6 -1.4 -9z" fill="#2E8E3E" />
    <path d="M21.6 20.2 v1.4 M23 20.4 v1.3 M25 20.4 v1.3 M26.4 20.2 v1.4" stroke="#E9963A" stroke-width="0.9" stroke-linecap="round" />
    <g class="head">
      <circle cx="24" cy="6.6" r="5" fill="#3FB34F" />
      <path d="M20.6 3.4 q3.4 -2.4 6.8 0 q-3.4 1.2 -6.8 0z" fill="#E5483C" />
      <ellipse cx="24" cy="8" rx="3.8" ry="2.8" fill="#F2D24A" />
      <path d="M22.6 7.6 q1.4 -0.6 2.8 0 q0 2.6 -1.4 3.2 q-1.4 -0.6 -1.4 -3.2z" fill="#F08A2E" />
      <path d="M23.2 9.4 q0.8 0.6 1.6 0" stroke="#B85A16" stroke-width="0.4" fill="none" />
      {#if st === 'asleep'}
        <path d="M20.6 6 q1.2 1 2.4 0 M25 6 q1.2 1 2.4 0" stroke="#1B2A14" stroke-width="0.9" fill="none" stroke-linecap="round" />
      {:else if mood === 'happy'}
        <path d="M20.2 6.5 q1.6 -2.2 3.2 0 M24.6 6.5 q1.6 -2.2 3.2 0" stroke="#1B2A14" stroke-width="1.1" fill="none" stroke-linecap="round" />
      {:else}
        <g class="eyes">
          <circle cx="21.8" cy="5.9" r="1.35" fill="#fff" />
          <circle cx="26.2" cy="5.9" r="1.35" fill="#fff" />
          <circle cx="22" cy="6" r="0.75" fill="#1B2A14" />
          <circle cx="26" cy="6" r="0.75" fill="#1B2A14" />
        </g>
        {#if mood === 'angry'}
          <path d="M19.8 2.7 L23.4 4.1 M28.2 2.7 L24.6 4.1" stroke="#1B2A14" stroke-width="1.1" stroke-linecap="round" />
        {/if}
      {/if}
      {#if mood === 'talk'}<ellipse class="mouth" cx="24" cy="11.2" rx="1.3" ry="1" fill="#5A1F22" />{/if}
      {#if mood === 'happy'}<path d="M22.4 10.8 q1.6 1.8 3.2 0" stroke="#1B2A14" stroke-width="0.8" fill="#5A1F22" stroke-linecap="round" />{/if}
    </g>
  </g>
  {#if st === 'asleep'}
    <g class="zzz" fill="#fff">
      <text x="30" y="6" font-size="5" font-weight="700">z</text>
      <text x="34" y="3.5" font-size="3.6" font-weight="700">z</text>
    </g>
  {/if}
</svg>

<style>
  .nap { display: block; overflow: visible; flex-shrink: 0; }
  .eyes { transform-origin: 24px 6px; animation: blink 4s infinite; }
  .awake .head { transform-origin: 24px 11px; animation: tilt 3.2s ease-in-out infinite; }
  .asleep .head { transform: rotate(14deg); transform-origin: 24px 11px; }
  .asleep .breath { transform-origin: 24px 21px; animation: breathe 3.4s ease-in-out infinite; }
  .zzz text { animation: float 3s ease-in-out infinite; opacity: 0; }
  .zzz text:nth-child(2) { animation-delay: 1.2s; }
  @keyframes blink { 0%, 92%, 100% { transform: scaleY(1); } 96% { transform: scaleY(0.1); } }
  @keyframes tilt { 0%, 40%, 100% { transform: rotate(0deg); } 55%, 70% { transform: rotate(-12deg); } }
  @keyframes breathe { 0%, 100% { transform: scale(1); } 50% { transform: scale(1.04); } }
  @keyframes float { 0% { transform: translateY(2px); opacity: 0; } 40% { opacity: 0.9; } 100% { transform: translateY(-3px); opacity: 0; } }
  .talk .mouth { transform-box: fill-box; transform-origin: center; animation: talk 0.26s ease-in-out infinite alternate; }
  @keyframes talk { from { transform: scaleY(0.25); } to { transform: scaleY(1); } }
  @media (prefers-reduced-motion: reduce) { .eyes, .head, .breath, .zzz text, .mouth { animation: none !important; } .zzz text { opacity: 0.8; } }
</style>

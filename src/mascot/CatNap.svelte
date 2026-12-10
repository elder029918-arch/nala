<script lang="ts">
  // Gato gris acostado dentro del notch: despierto (parpadea, mueve la cola) o dormido.
  import type { NotchPup } from './notchPup';
  import type { PetMood } from './petMood';
  let { state, height = 20, mood = 'idle' }: { state: NotchPup; height?: number; mood?: PetMood } = $props();
  // Si está hablando, bailando, enojada o feliz, está despierta.
  let st = $derived<NotchPup>(mood !== 'idle' ? 'awake' : state);
</script>

<svg class="nap {st} {mood}" viewBox="0 0 48 24" height={height} width={height * 2} aria-label={st === 'asleep' ? 'El gato está dormido' : 'El gato está descansando'}>
  <path class="tail" d="M42.5 19 q5 0 4.6 -6 q-0.3 -3.4 -2.6 -4.2 q1.4 2.6 0.6 5 q-0.8 2.6 -3.6 3.2z" fill="#7C7986" />
  <g class="breath">
    <ellipse cx="31" cy="17.6" rx="13.5" ry="5.8" fill="#9A97A3" />
    <path d="M27 12.4 q1 2.4 0 5 M32 12 q1 2.6 0 5.4 M37 12.6 q0.9 2.2 0 4.8" stroke="#77737F" stroke-width="1.2" fill="none" stroke-linecap="round" />
    <ellipse cx="36" cy="21.6" rx="4.4" ry="1.7" fill="#E9E6EE" />
    <g class="head">
      <path d="M10.2 10 L10.8 2.6 L16 7.2z" fill="#9A97A3" />
      <path d="M23.8 10 L23.2 2.6 L18 7.2z" fill="#9A97A3" />
      <path d="M11.4 8.4 L11.7 4.6 L14.4 7z M22.6 8.4 L22.3 4.6 L19.6 7z" fill="#F2B8C6" />
      <ellipse cx="17" cy="13.4" rx="8" ry="7.2" fill="#9A97A3" />
      <path d="M14 7.2 l0.6 2.4 M17 6.6 v2.6 M20 7.2 l-0.6 2.4" stroke="#77737F" stroke-width="1" stroke-linecap="round" />
      <ellipse cx="17" cy="16.6" rx="4.4" ry="2.9" fill="#E9E6EE" />
      <path d="M16 15.2 h2 l-1 1.1z" fill="#E58FA4" />
      <path d="M17 16.3 q-0.9 1.1 -1.9 0.5 M17 16.3 q0.9 1.1 1.9 0.5" stroke="#5A5663" stroke-width="0.6" fill="none" stroke-linecap="round" />
      <path d="M12.6 16 h-4 M12.6 17.3 l-3.8 1 M21.4 16 h4 M21.4 17.3 l3.8 1" stroke="#F4F2F7" stroke-width="0.45" stroke-linecap="round" />
      {#if st === 'asleep'}
        <path d="M12 12.4 q1.6 1.4 3.2 0 M18.8 12.4 q1.6 1.4 3.2 0" stroke="#2A2630" stroke-width="1" fill="none" stroke-linecap="round" />
      {:else if mood === 'happy'}
        <path d="M12.0 12.8 q1.6 -2.2 3.2 0 M18.8 12.8 q1.6 -2.2 3.2 0" stroke="#2A2630" stroke-width="1.1" fill="none" stroke-linecap="round" />
      {:else}
        <g class="eyes">
          <ellipse cx="13.6" cy="12.2" rx="1.5" ry="1.8" fill="#A6D96A" />
          <ellipse cx="20.4" cy="12.2" rx="1.5" ry="1.8" fill="#A6D96A" />
          <ellipse cx="13.6" cy="12.2" rx="0.5" ry="1.5" fill="#1E1A22" />
          <ellipse cx="20.4" cy="12.2" rx="0.5" ry="1.5" fill="#1E1A22" />
        </g>
        {#if mood === 'angry'}
          <path d="M11.6 9.0 L15.2 10.4 M22.4 9.0 L18.8 10.4" stroke="#2A2630" stroke-width="1.1" stroke-linecap="round" />
        {/if}
      {/if}
      {#if mood === 'talk'}<ellipse class="mouth" cx="17" cy="17.8" rx="1.3" ry="1" fill="#5A1F22" />{/if}
      {#if mood === 'happy'}<path d="M15.4 17.4 q1.6 1.8 3.2 0" stroke="#2A2630" stroke-width="0.8" fill="#5A1F22" stroke-linecap="round" />{/if}
    </g>
    <!-- patas delanteras -->
    <ellipse cx="12.5" cy="21.7" rx="3.2" ry="1.8" fill="#E9E6EE" />
    <ellipse cx="21.5" cy="21.7" rx="3.2" ry="1.8" fill="#E9E6EE" />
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
  .eyes { transform-origin: 17px 12.2px; animation: blink 5s infinite; }
  .awake .tail { transform-origin: 42.5px 19px; animation: swish 2.4s ease-in-out infinite; }
  .asleep .breath { transform-origin: 30px 24px; animation: breathe 3.8s ease-in-out infinite; }
  .zzz text { animation: float 3s ease-in-out infinite; opacity: 0; }
  .zzz text:nth-child(2) { animation-delay: 1.2s; }
  @keyframes blink { 0%, 94%, 100% { transform: scaleY(1); } 97% { transform: scaleY(0.1); } }
  @keyframes swish { 0%, 100% { transform: rotate(0deg); } 50% { transform: rotate(-10deg); } }
  @keyframes breathe { 0%, 100% { transform: scaleY(1); } 50% { transform: scaleY(1.05); } }
  @keyframes float { 0% { transform: translateY(2px); opacity: 0; } 40% { opacity: 0.9; } 100% { transform: translateY(-3px); opacity: 0; } }
  .talk .mouth { transform-box: fill-box; transform-origin: center; animation: talk 0.26s ease-in-out infinite alternate; }
  @keyframes talk { from { transform: scaleY(0.25); } to { transform: scaleY(1); } }
  .happy .tail, .dance .tail { animation-duration: 0.45s !important; }
  @media (prefers-reduced-motion: reduce) { .eyes, .tail, .breath, .zzz text, .mouth { animation: none !important; } .zzz text { opacity: 0.8; } }
</style>

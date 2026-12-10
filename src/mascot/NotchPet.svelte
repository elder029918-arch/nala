<script lang="ts">
  // La mascota elegida en Ajustes → Mascota, dentro del notch. El ánimo (hablar, bailar,
  // enojarse, alegrarse) cambia su cara, mueve el cuerpo y añade notas, chispas o enojo.
  import type { NotchPup } from './notchPup';
  import type { PetMood } from './petMood';
  import { petKind } from './pets';
  import PupNap from './PupNap.svelte';
  import CatNap from './CatNap.svelte';
  import ParrotNap from './ParrotNap.svelte';
  import RobotNap from './RobotNap.svelte';

  let {
    kind,
    state,
    height = 20,
    mood = 'idle',
  }: { kind: string | undefined; state: NotchPup; height?: number; mood?: PetMood } = $props();
  let k = $derived(petKind(kind));
</script>

<span class="pet {mood}" style:height="{height}px" style:width="{height * 2}px">
  <span class="body">
    {#if k === 'cat'}<CatNap {state} {height} {mood} />
    {:else if k === 'parrot'}<ParrotNap {state} {height} {mood} />
    {:else if k === 'robot'}<RobotNap {state} {height} {mood} />
    {:else}<PupNap {state} {height} {mood} />{/if}
  </span>
  {#if mood !== 'idle'}
    <svg class="fx" viewBox="0 0 48 24" aria-hidden="true">
      {#if mood === 'dance'}
        <g fill="#9EF0B0" font-weight="700">
          <text class="n1" x="36" y="9" font-size="7">♪</text>
          <text class="n2" x="42" y="6" font-size="6">♫</text>
          <text class="n3" x="1" y="8" font-size="6">♪</text>
        </g>
      {:else if mood === 'happy'}
        <g fill="#FFD84D">
          <path class="s1" d="M4 2 l0.9 2.1 l2.1 0.9 l-2.1 0.9 l-0.9 2.1 l-0.9 -2.1 l-2.1 -0.9 l2.1 -0.9z" />
          <path class="s2" d="M42 3 l0.7 1.6 l1.6 0.7 l-1.6 0.7 l-0.7 1.6 l-0.7 -1.6 l-1.6 -0.7 l1.6 -0.7z" />
        </g>
        <path class="s3" d="M37 9.5 q-1.6 -1.8 -3.1 -0.4 q-1.2 1.3 0.4 2.9 l2.7 2.4 l2.7 -2.4 q1.6 -1.6 0.4 -2.9 q-1.5 -1.4 -3.1 0.4z" fill="#FF7A9A" />
      {:else if mood === 'angry'}
        <g class="mark" stroke="#FF4B3E" stroke-width="1.3" fill="none" stroke-linecap="round">
          <path d="M2.4 2.6 q1.6 1 1.4 2.6 M6.6 2.6 q-1.6 1 -1.4 2.6 M2.4 8.4 q1.6 -1 1.4 -2.6 M6.6 8.4 q-1.6 -1 -1.4 -2.6" />
        </g>
        <g class="puff" fill="#C9CDD6">
          <circle cx="41" cy="6" r="1.6" /><circle cx="44" cy="4" r="1.2" /><circle cx="46.2" cy="2.4" r="0.8" />
        </g>
      {:else if mood === 'talk'}
        <g class="waves" stroke="#fff" stroke-width="0.9" fill="none" stroke-linecap="round">
          <path class="w1" d="M5 13 q-1.6 2 0 4" />
          <path class="w2" d="M3 11.6 q-2.6 3.4 0 6.8" />
        </g>
      {/if}
    </svg>
  {/if}
</span>

<style>
  .pet { position: relative; display: inline-block; flex-shrink: 0; }
  .body { display: block; transform-origin: 50% 100%; }
  .fx { position: absolute; inset: 0; width: 100%; height: 100%; overflow: visible; pointer-events: none; }

  .dance .body { animation: dance 0.6s ease-in-out infinite; }
  .happy .body { animation: hop 0.5s ease-out infinite; }
  .angry .body { animation: shake 0.16s linear infinite; }
  .talk .body { animation: nod 0.5s ease-in-out infinite; }
  @keyframes dance { 0%, 100% { transform: rotate(-6deg) translateY(0); } 50% { transform: rotate(6deg) translateY(-8%); } }
  @keyframes hop { 0%, 100% { transform: translateY(0); } 40% { transform: translateY(-12%); } }
  @keyframes shake { 0%, 100% { transform: translateX(0); } 25% { transform: translateX(-3%); } 75% { transform: translateX(3%); } }
  @keyframes nod { 0%, 100% { transform: rotate(0deg); } 50% { transform: rotate(-3deg); } }

  .fx text, .fx path, .fx g { transform-box: fill-box; transform-origin: center; }
  .n1, .n2, .n3 { animation: note 1.4s ease-in-out infinite; }
  .n2 { animation-delay: 0.45s; }
  .n3 { animation-delay: 0.9s; }
  @keyframes note { 0% { transform: translateY(3px); opacity: 0; } 30% { opacity: 1; } 100% { transform: translateY(-4px); opacity: 0; } }
  .s1, .s2 { animation: twinkle 0.9s ease-in-out infinite; }
  .s2 { animation-delay: 0.45s; }
  .s3 { animation: rise 1.3s ease-out infinite; }
  @keyframes twinkle { 0%, 100% { transform: scale(0.4); opacity: 0.3; } 50% { transform: scale(1.1); opacity: 1; } }
  @keyframes rise { 0% { transform: translateY(2px) scale(0.6); opacity: 0; } 30% { opacity: 1; } 100% { transform: translateY(-5px) scale(1); opacity: 0; } }
  .mark { animation: throb 0.5s ease-in-out infinite; }
  .puff { animation: puff 1s ease-out infinite; }
  @keyframes throb { 0%, 100% { transform: scale(0.85); } 50% { transform: scale(1.15); } }
  @keyframes puff { 0% { transform: translate(0, 2px); opacity: 0; } 30% { opacity: 0.9; } 100% { transform: translate(2px, -3px); opacity: 0; } }
  .w1, .w2 { animation: wave 0.7s ease-in-out infinite; }
  .w2 { animation-delay: 0.2s; }
  @keyframes wave { 0%, 100% { opacity: 0.2; } 50% { opacity: 1; } }

  @media (prefers-reduced-motion: reduce) {
    .body, .fx * { animation: none !important; }
  }
</style>

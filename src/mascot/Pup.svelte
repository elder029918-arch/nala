<script lang="ts">
  // El perrito golden de Nala: solo dibujo. La pose la decide la máquina de estados (machine.ts).
  import type { Mood } from './machine';

  let { pose, mood = 'ok', size = 76 }: { pose: string; mood?: Mood; size?: number } = $props();
  let st = $derived({ mood });

  const HAPPY = ['greet', 'wave', 'charge', 'full', 'success', 'catch', 'pet', 'dance', 'scratch'];
  const PANT = ['greet', 'wave', 'full', 'success', 'pet', 'dance'];
  let eyes = $derived(
    pose === 'sleep' || pose === 'yawn' ? 'closed'
    : HAPPY.includes(pose) ? 'happy'
    : pose === 'discharge' || pose === 'listening' ? 'wide'
    : pose === 'fail' ? 'sad'
    : 'open',
  );
  let mouth = $derived(
    pose === 'yawn' ? 'yawn'
    : pose === 'discharge' ? 'o'
    : pose === 'fail' ? 'frown'
    : PANT.includes(pose) ? 'pant'
    : 'smile',
  );
  let paw = $derived(pose === 'greet' || pose === 'wave' ? 'wave' : pose === 'scratch' ? 'scratch' : null);
</script>

<svg class="pup pose-{pose}" viewBox="0 0 80 80" width={size} height={size} aria-label="Nala">
  <g class="whole">
    <!-- cola -->
    <path class="tail" d="M56 63 q15 -3 13 -21 q-3 9 -13 15z" fill="#D9933E" />
    <!-- cuerpo -->
    <ellipse cx="40" cy="63" rx="18" ry="14" fill="#E8A94F" />
    <ellipse cx="40" cy="67" rx="9" ry="8" fill="#F7DCA8" />
    <rect x="29.5" y="66" width="7" height="12" rx="3.5" fill="#E8A94F" />
    <rect x="43.5" y="66" width="7" height="12" rx="3.5" fill="#E8A94F" />
    <ellipse cx="33" cy="77" rx="4.5" ry="2.5" fill="#F7DCA8" />
    <ellipse cx="47" cy="77" rx="4.5" ry="2.5" fill="#F7DCA8" />
    <!-- cabeza -->
    <g class="head">
      <g class="earL"><ellipse cx="21" cy="34" rx="8" ry="15" fill="#C27A2C" transform="rotate(14 21 34)" /></g>
      <g class="earR"><ellipse cx="59" cy="34" rx="8" ry="15" fill="#C27A2C" transform="rotate(-14 59 34)" /></g>
      <circle cx="40" cy="33" r="21" fill="#E8A94F" />
      <path d="M30 14 q10 -6 20 0 q-10 5 -20 0z" fill="#F2C278" />
      <ellipse cx="40" cy="43" rx="12" ry="9" fill="#F7DCA8" />
      <ellipse cx="26" cy="40" rx="3.5" ry="2" fill="#F28B9B" opacity="0.5" />
      <ellipse cx="54" cy="40" rx="3.5" ry="2" fill="#F28B9B" opacity="0.5" />
      <!-- ojos -->
      <g class="eyes">
        {#if eyes === 'closed'}
          <path d="M28.5 31 q3.5 3 7 0 M44.5 31 q3.5 3 7 0" stroke="#2A1A10" stroke-width="2" fill="none" stroke-linecap="round" />
        {:else if eyes === 'happy'}
          <path d="M28.5 32 q3.5 -5 7 0 M44.5 32 q3.5 -5 7 0" stroke="#2A1A10" stroke-width="2.2" fill="none" stroke-linecap="round" />
        {:else}
          <g class="blink">
            <circle cx="32" cy="31" r={eyes === 'wide' ? 4.2 : 3.4} fill="#2A1A10" />
            <circle cx="48" cy="31" r={eyes === 'wide' ? 4.2 : 3.4} fill="#2A1A10" />
            <circle cx="33.3" cy="29.7" r="1.2" fill="#fff" />
            <circle cx="49.3" cy="29.7" r="1.2" fill="#fff" />
          </g>
          {#if eyes === 'sad'}
            <path d="M27 25.5 l7 2.5 M53 25.5 l-7 2.5" stroke="#8A5520" stroke-width="1.6" stroke-linecap="round" />
          {/if}
          {#if st.mood !== 'ok'}
            <!-- párpados cansados -->
            <rect x="27" y="25" width="10" height="5" rx="2" fill="#E8A94F" />
            <rect x="43" y="25" width="10" height="5" rx="2" fill="#E8A94F" />
          {/if}
        {/if}
      </g>
      <!-- nariz y boca -->
      <ellipse class="nose" cx="40" cy="39" rx="4" ry="3" fill="#2A1A10" />
      {#if mouth === 'yawn'}
        <ellipse cx="40" cy="46.5" rx="4" ry="4.5" fill="#7A2E3A" />
        <ellipse cx="40" cy="49" rx="2.6" ry="1.8" fill="#F28B9B" />
      {:else if mouth === 'o'}
        <ellipse cx="40" cy="46" rx="2.4" ry="2.8" fill="#7A2E3A" />
      {:else if mouth === 'frown'}
        <path d="M40 42 v2.5 M36 47.5 q4 -3 8 0" stroke="#2A1A10" stroke-width="1.4" fill="none" stroke-linecap="round" />
      {:else}
        <path d="M40 42 v3 M35 45 q5 4 10 0" stroke="#2A1A10" stroke-width="1.4" fill="none" stroke-linecap="round" />
        {#if mouth === 'pant'}
          <path class="tongue" d="M37.5 46 q2.5 6 5 0z" fill="#F28B9B" />
        {/if}
      {/if}
      {#if pose === 'catch'}
        <!-- el archivo que atrapó -->
        <g class="caught">
          <rect x="34" y="44" width="12" height="9" rx="1.5" fill="#fff" stroke="#9AA4B2" stroke-width="0.8" />
          <path d="M36.5 47 h7 M36.5 49.5 h5" stroke="#9AA4B2" stroke-width="0.8" />
        </g>
      {/if}
      {#if pose === 'sniff'}
        <path class="sniff" d="M30 37 q-3 1 -5 0 M30 40 q-3 1 -5 0" stroke="#fff" stroke-width="1" fill="none" stroke-linecap="round" opacity="0.8" />
      {/if}
    </g>
    <!-- collar -->
    <path d="M30 55 q10 5 20 0" stroke="#D2463F" stroke-width="3" fill="none" stroke-linecap="round" />
    <circle class="tag" cx="40" cy="58.5" r="2.2" fill="#FFD84A" stroke="#D9A400" stroke-width="0.5" />
    <!-- pata que saluda o rasca -->
    {#if paw}
      <g class="paw paw-{paw}"><ellipse cx="62" cy="50" rx="4.4" ry="5.4" fill="#E8A94F" stroke="#B9732A" stroke-width="0.9" /><ellipse cx="62" cy="53" rx="3" ry="1.8" fill="#F7DCA8" /></g>
    {/if}
  </g>
  {#if pose === 'charge'}
    <path class="pulse" d="M8 24 3 34h5l-2 8 8-11H9z" fill="#FFD84A" stroke="#E0A800" stroke-width="0.8" />
  {/if}
  {#if st.mood === 'alert'}
    <path d="M63 20 q3 5 0 7 q-3 -2 0 -7z" fill="#7CC8FF" />
  {/if}
  {#if pose === 'success' || pose === 'full'}
    <g class="sparkles" fill="#FFE27A">
      <path d="M10 18 l1.2 3 3 1.2 -3 1.2 -1.2 3 -1.2 -3 -3 -1.2 3 -1.2z" />
      <path d="M70 12 l1 2.4 2.4 1 -2.4 1 -1 2.4 -1 -2.4 -2.4 -1 2.4 -1z" />
    </g>
  {/if}
  {#if pose === 'pet'}
    <g class="hearts" fill="#FF6B8B">
      <path d="M12 22 c-3 -4 -8 0 -4 4 l4 4 4 -4 c4 -4 -1 -8 -4 -4z" />
      <path d="M68 16 c-2 -3 -6 0 -3 3 l3 3 3 -3 c3 -3 -1 -6 -3 -3z" />
    </g>
  {/if}
  {#if pose === 'thinking'}
    <text class="mark" x="64" y="18" font-size="14" font-weight="800" fill="#fff">?</text>
  {/if}
  {#if pose === 'listening'}
    <g class="waves" stroke="#fff" stroke-width="1.4" fill="none" stroke-linecap="round">
      <path d="M8 28 q-3 5 0 10" /><path d="M4 25 q-4 8 0 16" />
      <path d="M72 28 q3 5 0 10" /><path d="M76 25 q4 8 0 16" />
    </g>
  {/if}
  {#if pose === 'dance'}
    <g class="notes" fill="#fff">
      <text x="6" y="22" font-size="11">♪</text>
      <text x="66" y="16" font-size="11">♫</text>
    </g>
  {/if}
  {#if pose === 'chat'}
    <g class="dots" fill="#fff"><circle cx="64" cy="16" r="1.8" /><circle cx="69" cy="16" r="1.8" /><circle cx="74" cy="16" r="1.8" /></g>
  {/if}
</svg>
<style>
  /* piezas */
  .pup * { transform-box: view-box; }
  .whole { transform-origin: 40px 78px; }
  .head { transform-origin: 40px 50px; transition: transform calc(0.3s / var(--speed)); }
  .earL { transform-origin: 24px 22px; transition: transform calc(0.25s / var(--speed)); }
  .earR { transform-origin: 56px 22px; transition: transform calc(0.25s / var(--speed)); }
  .tail { transform-origin: 57px 61px; animation: wag calc(0.7s / var(--speed)) ease-in-out infinite alternate; }
  .blink { transform-origin: 40px 31px; animation: blink calc(4.2s / var(--speed)) infinite; }
  .tongue { animation: pant calc(0.35s / var(--speed)) ease-in-out infinite alternate; }
  .paw { transform-origin: 58px 60px; }
  .paw-wave { animation: wave calc(0.4s / var(--speed)) ease-in-out infinite alternate; }
  .paw-scratch { animation: scratch calc(0.18s / var(--speed)) ease-in-out infinite alternate; }

  /* poses */
  .pose-greet .tail, .pose-success .tail, .pose-catch .tail, .pose-pet .tail, .pose-chat .tail, .pose-full .tail {
    animation-duration: calc(0.22s / var(--speed));
  }
  .pose-success .whole, .pose-catch .whole { animation: hop calc(0.45s / var(--speed)) ease-in-out 3; }
  .pose-charge .whole { animation: hop calc(0.5s / var(--speed)) ease-in-out 4; }
  .pose-listening .earL { transform: rotate(16deg) translateY(-4px); }
  .pose-listening .earR { transform: rotate(-16deg) translateY(-4px); }
  .pose-listening .head { transform: rotate(-9deg); }
  .pose-thinking .head { animation: tilt calc(1.6s / var(--speed)) ease-in-out infinite; }
  .pose-fail .earL, .pose-discharge .earL { transform: rotate(-14deg) translateY(3px); }
  .pose-fail .earR, .pose-discharge .earR { transform: rotate(14deg) translateY(3px); }
  .pose-fail .head { transform: translateY(2px); }
  .pose-fail .tail, .pose-sleep .tail { animation: none; transform: rotate(35deg); }
  .pose-pet .head { transform: rotate(8deg); }
  .pose-dance .head { animation: bob calc(0.5s / var(--speed)) ease-in-out infinite; }
  .pose-dance .whole { animation: sway calc(1s / var(--speed)) ease-in-out infinite; }
  .pose-yawn .head { transform: rotate(-4deg) translateY(-1px); }
  .pose-scratch .head { transform: rotate(10deg); }
  .pose-sniff .head { transform: translateY(3px) rotate(-5deg); }
  .pose-sniff .nose { transform-origin: 40px 39px; animation: twitch calc(0.25s / var(--speed)) ease-in-out infinite alternate; }
  .pose-sleep .head { transform: translateY(4px) rotate(6deg); }
  .pose-peek .eyes { animation: look calc(6s / var(--speed)) ease-in-out infinite; }
  .pose-chat .head { animation: nod calc(0.8s / var(--speed)) ease-in-out 2; }

  /* extras */
  .pulse { animation: pulse calc(0.6s / var(--speed)) ease-in-out infinite; }
  .sparkles path, .notes text { animation: twinkle calc(0.9s / var(--speed)) ease-in-out infinite alternate; }
  .sparkles path:nth-child(2), .notes text:nth-child(2) { animation-delay: 0.3s; }
  .hearts path { animation: rise calc(1.4s / var(--speed)) ease-out infinite; }
  .hearts path:nth-child(2) { animation-delay: 0.5s; }
  .mark { animation: twinkle calc(0.8s / var(--speed)) ease-in-out infinite alternate; }
  .waves path { animation: pulse calc(0.8s / var(--speed)) ease-in-out infinite; }
  .waves path:nth-child(even) { animation-delay: 0.25s; }
  .dots circle { animation: dot calc(0.9s / var(--speed)) ease-in-out infinite; }
  .dots circle:nth-child(2) { animation-delay: 0.15s; }
  .dots circle:nth-child(3) { animation-delay: 0.3s; }
  .sniff { animation: pulse calc(0.5s / var(--speed)) ease-in-out infinite; }
  .caught { animation: pop calc(0.3s / var(--speed)) cubic-bezier(0.3, 1.6, 0.5, 1) both; }


  .sparkles path, .notes text, .mark, .caught { transform-box: fill-box; transform-origin: center; }

  @keyframes wag { from { transform: rotate(-18deg); } to { transform: rotate(18deg); } }
  @keyframes blink { 0%, 92%, 100% { transform: scaleY(1); } 95% { transform: scaleY(0.1); } }
  @keyframes pant { from { transform: translateY(0); } to { transform: translateY(1.4px); } }
  @keyframes wave { from { transform: rotate(-30deg) translateY(-6px); } to { transform: rotate(10deg) translateY(-6px); } }
  @keyframes scratch { from { transform: translate(-4px, -14px) rotate(-25deg); } to { transform: translate(-2px, -17px) rotate(-8deg); } }
  @keyframes hop { 0%, 100% { transform: translateY(0); } 50% { transform: translateY(-6px); } }
  @keyframes tilt { 0%, 100% { transform: rotate(-12deg); } 50% { transform: rotate(12deg); } }
  @keyframes bob { 0%, 100% { transform: translateY(0) rotate(-5deg); } 50% { transform: translateY(2px) rotate(5deg); } }
  @keyframes sway { 0%, 100% { transform: rotate(-3deg); } 50% { transform: rotate(3deg); } }
  @keyframes nod { 0%, 100% { transform: rotate(0); } 50% { transform: rotate(-6deg); } }
  @keyframes twitch { from { transform: scale(1); } to { transform: scale(1.15, 0.9); } }
  @keyframes look { 0%, 30%, 100% { transform: translateX(0); } 40%, 55% { transform: translateX(-2.5px); } 65%, 80% { transform: translateX(2.5px); } }
  @keyframes pulse { 0%, 100% { opacity: 1; } 50% { opacity: 0.35; } }
  @keyframes twinkle { from { opacity: 0.3; transform: scale(0.85); } to { opacity: 1; transform: scale(1.1); } }
  @keyframes rise { 0% { transform: translateY(4px); opacity: 0; } 30% { opacity: 1; } 100% { transform: translateY(-10px); opacity: 0; } }
  @keyframes dot { 0%, 100% { transform: translateY(0); opacity: 0.5; } 50% { transform: translateY(-2px); opacity: 1; } }
  @keyframes float { 0% { transform: translateY(0); opacity: 0; } 50% { opacity: 1; } 100% { transform: translateY(-8px); opacity: 0; } }
  @keyframes pop { from { transform: scale(0.6); opacity: 0; } to { transform: scale(1); opacity: 1; } }
</style>

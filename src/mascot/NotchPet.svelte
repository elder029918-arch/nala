<script lang="ts">
  // La mascota elegida en Ajustes → Mascota, acostada dentro del notch.
  import type { NotchPup } from './notchPup';
  import { petKind } from './pets';
  import PupNap from './PupNap.svelte';
  import CatNap from './CatNap.svelte';
  import ParrotNap from './ParrotNap.svelte';
  import RobotNap from './RobotNap.svelte';

  let { kind, state, height = 20 }: { kind: string | undefined; state: NotchPup; height?: number } = $props();
  let k = $derived(petKind(kind));
</script>

{#if k === 'cat'}<CatNap {state} {height} />
{:else if k === 'parrot'}<ParrotNap {state} {height} />
{:else if k === 'robot'}<RobotNap {state} {height} />
{:else}<PupNap {state} {height} />{/if}

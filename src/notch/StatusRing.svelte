<script lang="ts">
  // Anillo de estado junto al reloj. `value` de 0 a 100, o null para vacío.
  let { value = null, charging = false, size = 18, fixed = null }: { value?: number | null; charging?: boolean; size?: number; fixed?: string | null } = $props();
  const r = 7;
  const c = 2 * Math.PI * r;
  let dash = $derived(value == null ? 0 : (Math.max(0, Math.min(100, value)) / 100) * c);
  let color = $derived(fixed ? fixed : charging ? '#7CE38B' : value != null && value < 20 ? '#FF8A7A' : '#FFFFFF');
</script>

<svg width={size} height={size} viewBox="0 0 18 18" aria-hidden="true">
  <circle cx="9" cy="9" r={r} fill="none" stroke="rgba(255,255,255,0.18)" stroke-width="2.2" />
  {#if value != null}
    <circle cx="9" cy="9" r={r} fill="none" stroke={color} stroke-width="2.2" stroke-linecap="round"
      stroke-dasharray={`${dash} ${c}`} transform="rotate(-90 9 9)" />
  {/if}
</svg>

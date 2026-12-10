<script lang="ts">
  import Row from '../Row.svelte';
  import { form, save } from '../controls.svelte';
  import { PETS, petKind, type PetKind } from '../../mascot/pets';
  import NotchPet from '../../mascot/NotchPet.svelte';
  import type { PetMood } from '../../mascot/petMood';

  const MOODS: { mood: PetMood; label: string }[] = [
    { mood: 'talk', label: 'Hablar' },
    { mood: 'dance', label: 'Bailar' },
    { mood: 'happy', label: 'Feliz' },
    { mood: 'angry', label: 'Enojado' },
  ];
  let trying = $state<PetMood>('idle');
  let tryTimer: ReturnType<typeof setTimeout> | undefined;
  function tryMood(m: PetMood) {
    trying = m;
    clearTimeout(tryTimer);
    tryTimer = setTimeout(() => (trying = 'idle'), 3000);
  }

  let chosen = $derived(petKind(form.s.mascot.kind));

  function pick(kind: PetKind) {
    form.s.mascot.kind = kind;
    save();
  }
</script>

<h2>Mascota</h2>
<Row label="Mascota activada" hint="Vive dentro del notch cerrado, junto a la hora">
  <input type="checkbox" bind:checked={form.s.mascot.enabled} onchange={save} />
</Row>
<fieldset disabled={!form.s.mascot.enabled}>
  <div class="pets" role="radiogroup" aria-label="Elige tu mascota">
    {#each PETS as pet (pet.kind)}
      <button
        type="button"
        role="radio"
        aria-checked={chosen === pet.kind}
        class:sel={chosen === pet.kind}
        onclick={() => pick(pet.kind)}
      >
        <span class="stage"><NotchPet kind={pet.kind} state="awake" height={30} mood={chosen === pet.kind ? trying : 'idle'} /></span>
        <span class="name">{pet.label}</span>
      </button>
    {/each}
  </div>
  <div class="try">
    <span>Probar:</span>
    {#each MOODS as m (m.mood)}
      <button type="button" class:on={trying === m.mood} onclick={() => tryMood(m.mood)}>{m.label}</button>
    {/each}
  </div>
  <p class="how">Habla mientras le hablas a Nala, baila con la música, se alegra cuando algo sale bien y se enoja si algo falla.</p>
  <Row label="Dentro del notch" hint="Acostada con los ojos abiertos mientras usas el PC; se duerme cuando dejas el teclado y el mouse">
    <input type="checkbox" bind:checked={form.s.mascot.inNotch} onchange={save} />
  </Row>
</fieldset>

<style>
  fieldset { border: 0; margin: 0; padding: 0; }
  fieldset:disabled { opacity: 0.45; }
  .pets { display: grid; grid-template-columns: repeat(4, 1fr); gap: 10px; margin: 6px 0 14px; }
  .pets button {
    display: flex; flex-direction: column; align-items: center; gap: 8px;
    padding: 14px 6px 10px; border-radius: 12px; cursor: pointer;
    background: rgba(255, 255, 255, 0.04); border: 1.5px solid rgba(255, 255, 255, 0.08); color: inherit;
  }
  .pets button:hover { background: rgba(255, 255, 255, 0.07); }
  .pets button.sel { border-color: var(--accent, #0a84ff); background: rgba(10, 132, 255, 0.12); }
  .pets button:focus-visible { outline: 2px solid var(--accent, #0a84ff); outline-offset: 2px; }
  .stage { display: grid; place-items: center; height: 36px; width: 72px; background: #000; border-radius: 18px; }
  .name { font-size: 12.5px; }
  .try { display: flex; align-items: center; gap: 8px; margin: 0 0 6px; font-size: 13px; }
  .try span { opacity: 0.7; }
  .try button {
    padding: 5px 12px; border-radius: 999px; cursor: pointer; font: inherit; color: inherit;
    background: rgba(255, 255, 255, 0.06); border: 1px solid rgba(255, 255, 255, 0.1);
  }
  .try button.on { border-color: var(--accent, #0a84ff); }
  .how { margin: 0 0 14px; font-size: 12px; opacity: 0.6; }
</style>

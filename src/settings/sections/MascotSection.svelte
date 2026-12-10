<script lang="ts">
  import Row from '../Row.svelte';
  import { form, save } from '../controls.svelte';
  import { PETS, petKind, type PetKind } from '../../mascot/pets';
  import NotchPet from '../../mascot/NotchPet.svelte';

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
        <span class="stage"><NotchPet kind={pet.kind} state="awake" height={30} /></span>
        <span class="name">{pet.label}</span>
      </button>
    {/each}
  </div>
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
</style>

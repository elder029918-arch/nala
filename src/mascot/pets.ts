// Las mascotas que pueden vivir dentro del notch. Pura.
export type PetKind = 'puppy' | 'cat' | 'parrot' | 'robot';

export const PETS: { kind: PetKind; label: string }[] = [
  { kind: 'puppy', label: 'Perrita' },
  { kind: 'cat', label: 'Gato' },
  { kind: 'parrot', label: 'Lorito' },
  { kind: 'robot', label: 'Perrito robot' },
];

export function petKind(raw: string | undefined): PetKind {
  return PETS.find((p) => p.kind === raw)?.kind ?? 'puppy';
}

// La perrita dentro del notch cerrado: acostada con los ojos abiertos mientras usas el PC,
// dormida cuando dejas de mover el teclado y el mouse. Pura.
export type NotchPup = 'awake' | 'asleep';

export function notchPup(o: { enabled: boolean; inNotch: boolean; away: boolean; mode: string }): NotchPup | null {
  if (!o.enabled || !o.inNotch) return null;
  // Con la letra el notch ya está ocupado; con música aparece junto a la canción para bailar.
  if (o.mode !== 'clock' && o.mode !== 'minimal' && o.mode !== 'music') return null;
  return o.away ? 'asleep' : 'awake';
}

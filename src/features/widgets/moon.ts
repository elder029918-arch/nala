// Fase lunar aproximada (mes sinódico medio desde una luna nueva conocida).
const SYNODIC_DAYS = 29.530588853;
const NEW_MOON_REF = Date.UTC(2000, 0, 6, 18, 14);

const PHASES: { name: string; icon: string }[] = [
  { name: 'Luna nueva', icon: '🌑' },
  { name: 'Creciente', icon: '🌒' },
  { name: 'Cuarto creciente', icon: '🌓' },
  { name: 'Gibosa creciente', icon: '🌔' },
  { name: 'Luna llena', icon: '🌕' },
  { name: 'Gibosa menguante', icon: '🌖' },
  { name: 'Cuarto menguante', icon: '🌗' },
  { name: 'Menguante', icon: '🌘' },
];

export function moonPhase(ms: number): { fraction: number; name: string; icon: string } {
  const days = (ms - NEW_MOON_REF) / 86_400_000;
  const fraction = (((days % SYNODIC_DAYS) + SYNODIC_DAYS) % SYNODIC_DAYS) / SYNODIC_DAYS;
  return { fraction, ...PHASES[Math.floor(fraction * 8 + 0.5) % 8] };
}

// Luz del cielo según la hora respecto al amanecer y al atardecer.
export type SkyPhase = 'night' | 'dawn' | 'day' | 'dusk';

const EDGE = 45 * 60_000;

export function skyPhase(nowMs: number, sunrise: number, sunset: number): SkyPhase {
  if (Math.abs(nowMs - sunrise) <= EDGE) return 'dawn';
  if (Math.abs(nowMs - sunset) <= EDGE) return 'dusk';
  if (nowMs > sunrise && nowMs < sunset) return 'day';
  return 'night';
}

export const SKY_GRADIENT: Record<SkyPhase, string> = {
  night: 'linear-gradient(160deg, #0b1330 0%, #1d2a5a 100%)',
  dawn: 'linear-gradient(160deg, #f6a77c 0%, #8b7fc7 100%)',
  day: 'linear-gradient(160deg, #6ec3f4 0%, #3a86d4 100%)',
  dusk: 'linear-gradient(160deg, #f28a5b 0%, #6a4c93 100%)',
};

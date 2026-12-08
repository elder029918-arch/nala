// Curva de muelle para las transiciones del notch (CSS `linear()`): sube rápido, se pasa un poco
// (≈5 %) y se asienta. Muelle subamortiguado normalizado para que termine en t = 1.
const ZETA = 0.7;
const OMEGA = 10;

export function springCurve(steps = 24): string {
  const wd = OMEGA * Math.sqrt(1 - ZETA * ZETA);
  const pts: string[] = [];
  for (let i = 0; i <= steps; i++) {
    const t = i / steps;
    const x = i === steps ? 1 : 1 - Math.exp(-ZETA * OMEGA * t) * (Math.cos(wd * t) + ((ZETA * OMEGA) / wd) * Math.sin(wd * t));
    pts.push(i === 0 ? '0' : i === steps ? '1' : x.toFixed(3));
  }
  return `linear(${pts.join(', ')})`;
}

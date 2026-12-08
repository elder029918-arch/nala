// Cada cuánto se vuelve a pedir el clima: 30 min si fue bien, 5 min tras un error.
export function nextRefreshMs(ok: boolean): number {
  return (ok ? 30 : 5) * 60_000;
}

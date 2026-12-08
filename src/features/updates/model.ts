// Versiones y cuándo mostrar "Novedades".
function parts(v: string): [number, number, number] {
  const m = /^(\d+)\.(\d+)\.(\d+)/.exec(v.trim());
  return m ? [+m[1], +m[2], +m[3]] : [0, 0, 0];
}

export function compareVersions(a: string, b: string): -1 | 0 | 1 {
  const [x, y] = [parts(a), parts(b)];
  for (let i = 0; i < 3; i++) if (x[i] !== y[i]) return x[i] > y[i] ? 1 : -1;
  return 0;
}

/** Solo tras actualizar: nunca en la primera instalación (`lastSeen` vacío) ni al bajar de versión. */
export function shouldShowNews(lastSeen: string, current: string): boolean {
  return lastSeen.trim() !== '' && compareVersions(lastSeen, current) < 0;
}

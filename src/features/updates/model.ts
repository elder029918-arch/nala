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

/** Valor inicial de `lastSeenVersion` (o `null` si ya tiene). Una instalación anterior a 0.7.0 no
 * guardaba el campo: si ya pasó por el arranque, cuenta como 0.6.0 para que vea las Novedades. */
export function initialLastSeen(lastSeen: string, current: string, existingInstall: boolean): string | null {
  if (lastSeen.trim() !== '') return null;
  return existingInstall ? '0.6.0' : current;
}

/** Tarjeta de actualización/novedades: solo en Inicio y sin estar escribiendo (no tapa el chat). */
export function notchCard(o: { update: boolean; news: boolean; typing: boolean; pageId: string }): 'update' | 'news' | null {
  if (o.typing || o.pageId !== 'home') return null;
  return o.update ? 'update' : o.news ? 'news' : null;
}

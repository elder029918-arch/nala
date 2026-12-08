// Buscador de Ajustes: filtra secciones por su nombre o por el texto de sus ajustes.
export type SectionInfo = { id: string; label: string; keywords: string[] };

/** Minúsculas y sin tildes, para comparar como lo escribiría una persona. */
export function normalize(s: string): string {
  return s.normalize('NFD').replace(/[\u0300-\u036f]/g, '').toLowerCase().trim();
}

export function filterSections<T extends SectionInfo>(list: T[], q: string): T[] {
  const n = normalize(q);
  if (!n) return list;
  return list.filter((s) => normalize(s.label).includes(n) || s.keywords.some((k) => normalize(k).includes(n)));
}

/** Etiquetas de las filas (`label="…"`) del código de una sección: son sus palabras clave. */
export function rowLabels(source: string): string[] {
  return [...source.matchAll(/<Row\s+label="([^"]+)"/g)].map((m) => m[1]);
}

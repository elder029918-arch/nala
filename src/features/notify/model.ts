// Notificaciones de Windows en Nala: lista en memoria y texto de la píldora.
export interface Notif {
  id: number;
  app: string;
  aumid: string;
  title: string;
  body: string;
  at: number;
}

export function addNotif(list: Notif[], n: Notif, max = 50): Notif[] {
  return [n, ...list.filter((x) => x.id !== n.id)].slice(0, max);
}

/** Quién y qué. Sin título se muestra la app; sin vista previa no hay texto. */
export function notifLine(n: Notif, preview: boolean): { who: string; text: string } {
  return { who: n.title.trim() || n.app, text: preview ? n.body : '' };
}

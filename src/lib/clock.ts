import { readable } from 'svelte/store';

/** Hora actual, actualizada cada segundo. */
export const now = readable(new Date(), (set) => {
  const id = setInterval(() => set(new Date()), 1000);
  return () => clearInterval(id);
});

const timeFmt = new Intl.DateTimeFormat('es', { hour: '2-digit', minute: '2-digit', hour12: false });
const dateFmt = new Intl.DateTimeFormat('es', { dateStyle: 'full' });

export function formatTime(d: Date): string {
  return timeFmt.format(d);
}

/** Fecha larga en español con la primera letra en mayúscula. */
export function formatDate(d: Date): string {
  const s = dateFmt.format(d);
  return s.charAt(0).toUpperCase() + s.slice(1);
}

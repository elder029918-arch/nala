// Horas de oración calculadas en el PC (algoritmo clásico de ángulos solares, como PrayTimes).
export type PrayerMethod =
  | 'mwl' | 'isna' | 'ummAlQura' | 'egypt' | 'karachi' | 'kemenag' | 'jakim'
  | 'muis' | 'diyanet' | 'uoif' | 'tehran' | 'russia' | 'gulf';
export type AsrSchool = 'shafi' | 'hanafi';
export type PrayerName = 'fajr' | 'dhuhr' | 'asr' | 'maghrib' | 'isha';

interface MethodParams {
  fajr: number;
  /** Ángulo de Isha, o minutos tras Maghrib si `ishaMin`. */
  isha: number;
  ishaMin?: boolean;
  /** Ángulo de Maghrib (si no, al ponerse el sol). */
  maghrib?: number;
}

const METHODS: Record<PrayerMethod, MethodParams & { label: string }> = {
  mwl: { label: 'Liga Musulmana Mundial', fajr: 18, isha: 17 },
  isna: { label: 'ISNA (Norteamérica)', fajr: 15, isha: 15 },
  ummAlQura: { label: 'Umm al-Qura (La Meca)', fajr: 18.5, isha: 90, ishaMin: true },
  egypt: { label: 'Autoridad General de Egipto', fajr: 19.5, isha: 17.5 },
  karachi: { label: 'Universidad de Karachi', fajr: 18, isha: 18 },
  kemenag: { label: 'Kemenag (Indonesia)', fajr: 20, isha: 18 },
  jakim: { label: 'JAKIM (Malasia)', fajr: 20, isha: 18 },
  muis: { label: 'MUIS (Singapur)', fajr: 20, isha: 18 },
  diyanet: { label: 'Diyanet (Turquía)', fajr: 18, isha: 17 },
  uoif: { label: 'UOIF (Francia)', fajr: 12, isha: 12 },
  tehran: { label: 'Instituto de Geofísica de Teherán', fajr: 17.7, isha: 14, maghrib: 4.5 },
  russia: { label: 'Rusia', fajr: 16, isha: 15 },
  gulf: { label: 'Golfo / Dubái', fajr: 18.2, isha: 18.2 },
};

export const PRAYER_METHODS: { id: PrayerMethod; label: string }[] = (Object.keys(METHODS) as PrayerMethod[]).map(
  (id) => ({ id, label: METHODS[id].label }),
);

export const PRAYER_LABELS: Record<PrayerName | 'sunrise', string> = {
  fajr: 'Fajr',
  sunrise: 'Amanecer',
  dhuhr: 'Dhuhr',
  asr: 'Asr',
  maghrib: 'Maghrib',
  isha: 'Isha',
};

export interface PrayerTimes {
  fajr: number;
  sunrise: number;
  dhuhr: number;
  asr: number;
  maghrib: number;
  isha: number;
}

const rad = (d: number) => (d * Math.PI) / 180;
const deg = (r: number) => (r * 180) / Math.PI;
const fix = (a: number, b: number) => ((a % b) + b) % b;

/** Declinación y ecuación del tiempo (h) para un día juliano. */
function sun(jd: number): { decl: number; eqt: number } {
  const D = jd - 2451545.0;
  const g = fix(357.529 + 0.98560028 * D, 360);
  const q = fix(280.459 + 0.98564736 * D, 360);
  const L = fix(q + 1.915 * Math.sin(rad(g)) + 0.02 * Math.sin(rad(2 * g)), 360);
  const e = 23.439 - 0.00000036 * D;
  const RA = fix(deg(Math.atan2(Math.cos(rad(e)) * Math.sin(rad(L)), Math.cos(rad(L)))) / 15, 24);
  return { decl: deg(Math.asin(Math.sin(rad(e)) * Math.sin(rad(L)))), eqt: q / 15 - RA };
}

/** Día civil `YYYY-MM-DD` de un instante en una zona horaria. */
export function ymdInTz(ms: number, tz: string): string {
  return new Intl.DateTimeFormat('en-CA', { timeZone: tz, year: 'numeric', month: '2-digit', day: '2-digit' }).format(ms);
}

/** `HH:mm` (24 h) de un instante en la zona horaria dada. */
export function formatInTz(ms: number, tz: string): string {
  try {
    return new Intl.DateTimeFormat('es-ES', { timeZone: tz, hour: '2-digit', minute: '2-digit', hourCycle: 'h23' }).format(ms);
  } catch {
    return '—'; // zona horaria mal escrita en ajustes
  }
}

/** Horas (ms UTC) del día civil de `date` en `tz`. */
export function prayerTimes(date: Date, lat: number, lon: number, tz: string, method: PrayerMethod, asr: AsrSchool): PrayerTimes {
  const want = ymdInTz(date.getTime(), tz);
  const [y, m, d] = want.split('-').map(Number);
  const base = Date.UTC(y, m - 1, d);
  // Cerca de la línea de cambio de fecha la longitud y la zona horaria pueden caer en días
  // distintos: se corrige el día hasta que el mediodía caiga en la fecha local pedida.
  let t = timesFor(base, lat, lon, method, asr);
  for (const shift of [-86_400_000, 86_400_000]) {
    if (ymdInTz(t.dhuhr, tz) === want) break;
    const alt = timesFor(base + shift, lat, lon, method, asr);
    if (ymdInTz(alt.dhuhr, tz) === want) t = alt;
  }
  return t;
}

function timesFor(base: number, lat: number, lon: number, method: PrayerMethod, asr: AsrSchool): PrayerTimes {
  const jd = base / 86_400_000 + 2440587.5 - lon / (15 * 24);
  const p = METHODS[method];

  const midDay = (t: number) => fix(12 - sun(jd + t).eqt, 24);
  const angleTime = (angle: number, t: number, ccw: boolean) => {
    const { decl } = sun(jd + t);
    const noon = midDay(t);
    const cos = (-Math.sin(rad(angle)) - Math.sin(rad(decl)) * Math.sin(rad(lat))) / (Math.cos(rad(decl)) * Math.cos(rad(lat)));
    const T = deg(Math.acos(cos)) / 15; // NaN si el sol no llega a ese ángulo
    return noon + (ccw ? -T : T);
  };
  const asrTime = (factor: number, t: number) => {
    const { decl } = sun(jd + t);
    const angle = -deg(Math.atan(1 / (factor + Math.tan(rad(Math.abs(lat - decl))))));
    return angleTime(angle, t, false);
  };

  // Horas solares locales (h); luego se pasan a UTC restando lon/15.
  const sunrise = angleTime(0.833, 6 / 24, true);
  const sunset = angleTime(0.833, 18 / 24, false);
  let fajr = angleTime(p.fajr, 5 / 24, true);
  const dhuhr = midDay(12 / 24);
  const asrH = asrTime(asr === 'hanafi' ? 2 : 1, 13 / 24);
  const maghrib = p.maghrib !== undefined ? angleTime(p.maghrib, 18 / 24, false) : sunset;
  let isha = p.ishaMin ? maghrib + p.isha / 60 : angleTime(p.isha, 18 / 24, false);

  // Latitudes altas: solo si el sol no alcanza el ángulo, regla del séptimo de la noche.
  const portion = (24 - (sunset - sunrise)) / 7;
  if (!Number.isFinite(fajr)) fajr = sunrise - portion;
  if (!p.ishaMin && !Number.isFinite(isha)) isha = sunset + portion;

  const toMs = (h: number) => Math.round(base + (h - lon / 15) * 3_600_000);
  return {
    fajr: toMs(fajr),
    sunrise: toMs(sunrise),
    dhuhr: toMs(dhuhr),
    asr: toMs(asrH),
    maghrib: toMs(maghrib),
    isha: toMs(isha),
  };
}

const ORDER: PrayerName[] = ['fajr', 'dhuhr', 'asr', 'maghrib', 'isha'];

/** La próxima oración después de `nowMs` (tras Isha, el Fajr de mañana). */
export function nextPrayer(nowMs: number, lat: number, lon: number, tz: string, method: PrayerMethod, asr: AsrSchool): { name: PrayerName; at: number } {
  // Maghrib/Isha de ayer pueden caer después de medianoche (veranos muy al norte).
  const yesterday = prayerTimes(new Date(nowMs - 86_400_000), lat, lon, tz, method, asr);
  for (const name of ['maghrib', 'isha'] as const) if (yesterday[name] > nowMs) return { name, at: yesterday[name] };
  const today = prayerTimes(new Date(nowMs), lat, lon, tz, method, asr);
  for (const name of ORDER) if (today[name] > nowMs) return { name, at: today[name] };
  const tomorrow = prayerTimes(new Date(nowMs + 86_400_000), lat, lon, tz, method, asr);
  return { name: 'fajr', at: tomorrow.fajr };
}

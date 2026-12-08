import { describe, expect, it } from 'vitest';
import { formatInTz, nextPrayer, prayerTimes, PRAYER_METHODS, ymdInTz } from './times';

const MIN = 60_000;
const minutesOf = (ms: number, tz: string) => {
  const [h, m] = formatInTz(ms, tz).split(':').map(Number);
  return h * 60 + m;
};

describe('horas de oración', () => {
  it('Makkah con Umm al-Qura coincide con el horario publicado', () => {
    const tz = 'Asia/Riyadh';
    const t = prayerTimes(new Date(Date.UTC(2024, 0, 1, 9)), 21.4225, 39.8262, tz, 'ummAlQura', 'shafi');
    expect(Math.abs(minutesOf(t.dhuhr, tz) - (12 * 60 + 24))).toBeLessThanOrEqual(3);
    expect(Math.abs(minutesOf(t.maghrib, tz) - (17 * 60 + 52))).toBeLessThanOrEqual(3);
    expect(t.isha - t.maghrib).toBe(90 * MIN);
  });

  it('Londres: el mediodía cae entre amanecer y atardecer, Hanafi va después y ISNA empieza más tarde', () => {
    const d = new Date(Date.UTC(2024, 2, 20, 12));
    const mwl = prayerTimes(d, 51.5074, -0.1278, 'Europe/London', 'mwl', 'shafi');
    expect(mwl.sunrise).toBeLessThan(mwl.dhuhr);
    expect(mwl.dhuhr).toBeLessThan(mwl.maghrib);
    expect(Math.abs(mwl.dhuhr - (mwl.sunrise + mwl.maghrib) / 2)).toBeLessThanOrEqual(2 * MIN);
    const hanafi = prayerTimes(d, 51.5074, -0.1278, 'Europe/London', 'mwl', 'hanafi');
    expect(hanafi.asr).toBeGreaterThan(mwl.asr);
    const isna = prayerTimes(d, 51.5074, -0.1278, 'Europe/London', 'isna', 'shafi');
    expect(isna.fajr).toBeGreaterThan(mwl.fajr);
  });

  it.each([
    ['Oslo', 59.91, 10.75, 'Europe/Oslo'],
    ['Reikiavik', 64.14, -21.94, 'Atlantic/Reykjavik'],
  ])('%s en junio: horas finitas y en orden', (_n, lat, lon, tz) => {
    const t = prayerTimes(new Date(Date.UTC(2024, 5, 21, 12)), lat, lon, tz, 'mwl', 'shafi');
    const seq = [t.fajr, t.sunrise, t.dhuhr, t.asr, t.maghrib, t.isha];
    for (const v of seq) expect(Number.isFinite(v)).toBe(true);
    for (let i = 1; i < seq.length; i++) expect(seq[i]).toBeGreaterThan(seq[i - 1]);
  });

  it('los 13 métodos dan horas finitas', () => {
    expect(PRAYER_METHODS).toHaveLength(13);
    for (const m of PRAYER_METHODS) {
      const t = prayerTimes(new Date(Date.UTC(2024, 5, 1, 12)), 40.4168, -3.7038, 'Europe/Madrid', m.id, 'shafi');
      for (const v of Object.values(t)) expect(Number.isFinite(v)).toBe(true);
    }
  });

  it('la hora se muestra en la zona de la ciudad, no en la del PC', () => {
    const old = process.env.TZ;
    process.env.TZ = 'America/Los_Angeles';
    try {
      const t = prayerTimes(new Date(Date.UTC(2024, 0, 1, 9)), 21.4225, 39.8262, 'Asia/Riyadh', 'ummAlQura', 'shafi');
      expect(Math.abs(minutesOf(t.dhuhr, 'Asia/Riyadh') - (12 * 60 + 24))).toBeLessThanOrEqual(3);
    } finally {
      process.env.TZ = old;
    }
  });

  it('después de Isha la próxima es el Fajr de mañana', () => {
    const tz = 'Europe/Madrid';
    const today = prayerTimes(new Date(Date.UTC(2024, 5, 1, 12)), 40.4168, -3.7038, tz, 'mwl', 'shafi');
    const n = nextPrayer(today.isha + 5 * MIN, 40.4168, -3.7038, tz, 'mwl', 'shafi');
    expect(n.name).toBe('fajr');
    expect(n.at).toBeGreaterThan(today.isha);
    expect(n.at - today.fajr).toBeGreaterThan(23 * 60 * MIN);
    expect(nextPrayer(today.dhuhr - MIN, 40.4168, -3.7038, tz, 'mwl', 'shafi').name).toBe('dhuhr');
  });
});

it('una zona horaria mal escrita no rompe la hora', () => {
  expect(formatInTz(Date.UTC(2024, 0, 1, 12), 'Madrid')).toBe('—');
});

describe('revisión fase 6', () => {
  it('en latitudes normales en verano no se aplica la regla del séptimo (Madrid, junio)', () => {
    const t = prayerTimes(new Date(Date.UTC(2024, 5, 21, 12)), 40.4168, -3.7038, 'Europe/Madrid', 'mwl', 'shafi');
    expect(t.sunrise - t.fajr).toBeGreaterThan(110 * MIN);
    expect(t.isha - t.maghrib).toBeGreaterThan(105 * MIN);
  });

  it('cerca de la línea de cambio de fecha las horas son del día local pedido (Tonga)', () => {
    const tz = 'Pacific/Tongatapu';
    const now = Date.UTC(2024, 5, 21, 22); // 11:00 del 22-06 en Tonga
    const t = prayerTimes(new Date(now), -21.14, -175.2, tz, 'mwl', 'shafi');
    expect(ymdInTz(t.dhuhr, tz)).toBe('2024-06-22');
    expect(nextPrayer(now, -21.14, -175.2, tz, 'mwl', 'shafi').name).toBe('dhuhr');
  });

  it('justo después de medianoche cuenta el Maghrib/Isha de ayer que aún no llegó (Reikiavik)', () => {
    const n = nextPrayer(Date.UTC(2024, 5, 22, 0, 1), 64.14, -21.94, 'Atlantic/Reykjavik', 'mwl', 'shafi');
    expect(['maghrib', 'isha']).toContain(n.name);
  });
});

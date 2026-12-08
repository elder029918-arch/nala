// Texto e icono del clima por código WMO (los que usa Open-Meteo).
export function weatherInfo(code: number, isDay: boolean): { text: string; icon: string } {
  if (code === 0) return { text: 'Despejado', icon: isDay ? '☀️' : '🌙' };
  if (code === 1) return { text: 'Poco nublado', icon: isDay ? '🌤️' : '🌙' };
  if (code === 2) return { text: 'Parcialmente nublado', icon: '⛅' };
  if (code === 3) return { text: 'Nublado', icon: '☁️' };
  if (code === 45 || code === 48) return { text: 'Niebla', icon: '🌫️' };
  if (code >= 51 && code <= 57) return { text: 'Llovizna', icon: '🌦️' };
  if (code >= 61 && code <= 67) return { text: 'Lluvia', icon: '🌧️' };
  if (code >= 71 && code <= 77) return { text: 'Nieve', icon: '❄️' };
  if (code >= 80 && code <= 82) return { text: 'Chubascos', icon: '🌦️' };
  if (code === 85 || code === 86) return { text: 'Chubascos de nieve', icon: '🌨️' };
  if (code >= 95 && code <= 99) return { text: 'Tormenta', icon: '⛈️' };
  return { text: '—', icon: '🌡️' };
}

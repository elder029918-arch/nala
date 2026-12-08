// Divisas en el chat: "100 usd a mxn =".

export type FxQuery = { amount: number; from: string; to: string };

export function parseFx(input: string): FxQuery | null {
  const m = input.trim().match(/^(\d+(?:[.,]\d+)?)\s*([a-z]{3})\s+(?:a|en|to)\s+([a-z]{3})\s*=?$/i);
  if (!m) return null;
  return { amount: Number(m[1].replace(',', '.')), from: m[2].toUpperCase(), to: m[3].toUpperCase() };
}

export function convert(amount: number, rate: number): number {
  return amount * rate;
}

const money = new Intl.NumberFormat('es-ES', { minimumFractionDigits: 2, maximumFractionDigits: 2 });

export function formatMoney(n: number, code: string): string {
  return `${money.format(n)} ${code}`;
}

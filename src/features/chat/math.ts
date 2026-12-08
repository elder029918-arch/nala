// Matemática rápida sin conexión: "12 × 7 =" → "84". Analizador descendente recursivo (sin eval).

const fmt = new Intl.NumberFormat('es', { maximumFractionDigits: 10, useGrouping: false });

/** Resultado formateado, o null si la entrada no es una expresión que termine en "=". */
export function evalMath(input: string): string | null {
  const m = input.trim().match(/^(.*\S)\s*=$/);
  if (!m) return null;
  const src = m[1].replace(/×/g, '*').replace(/÷/g, '/').replace(/\s+/g, '');
  if (!/^[\d.,+\-*/^%()]+$/.test(src) || !/\d/.test(src)) return null;
  let i = 0;
  const peek = () => src[i];
  const fail = (): never => {
    throw new Error('sintaxis');
  };

  function number(): number {
    const n = src.slice(i).match(/^\d+(?:[.,]\d+)?|^[.,]\d+/);
    if (!n) fail();
    i += n![0].length;
    return Number(n![0].replace(',', '.'));
  }
  function primary(): number {
    if (peek() === '(') {
      i++;
      const v = expr();
      if (peek() !== ')') fail();
      i++;
      return v;
    }
    return number();
  }
  function power(): number {
    const base = primary();
    if (peek() === '^') {
      i++;
      return base ** unary(); // derecha a izquierda: 2^3^2 = 2^9
    }
    return base;
  }
  function unary(): number {
    if (peek() === '-') {
      i++;
      return -unary();
    }
    if (peek() === '+') {
      i++;
      return unary();
    }
    return power();
  }
  function term(): number {
    let v = unary();
    while (peek() === '*' || peek() === '/' || peek() === '%') {
      const op = src[i++];
      const r = unary();
      if ((op === '/' || op === '%') && r === 0) fail();
      v = op === '*' ? v * r : op === '/' ? v / r : v % r;
    }
    return v;
  }
  function expr(): number {
    let v = term();
    while (peek() === '+' || peek() === '-') {
      const op = src[i++];
      const r = term();
      v = op === '+' ? v + r : v - r;
    }
    return v;
  }

  try {
    const v = expr();
    if (i !== src.length || !Number.isFinite(v)) return null;
    const rounded = Number(v.toPrecision(12));
    if (Math.abs(rounded) >= 1e15) return rounded.toExponential(6).replace('.', ',');
    return fmt.format(Object.is(rounded, -0) ? 0 : rounded);
  } catch {
    return null;
  }
}

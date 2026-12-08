import { parseFx, convert, formatMoney } from './fx';

test('reconoce "100 usd a mxn =" en varias formas', () => {
  expect(parseFx('100 USD a mxn =')).toEqual({ amount: 100, from: 'USD', to: 'MXN' });
  expect(parseFx('50 eur en cop')).toEqual({ amount: 50, from: 'EUR', to: 'COP' });
  expect(parseFx('2,5 gbp to usd =')).toEqual({ amount: 2.5, from: 'GBP', to: 'USD' });
});

test('rechaza lo que no es una conversión', () => {
  expect(parseFx('100 usd a mx =')).toBeNull();
  expect(parseFx('hola a todos =')).toBeNull();
  expect(parseFx('usd a mxn =')).toBeNull();
});

test('convierte y da formato', () => {
  expect(convert(100, 17.25)).toBeCloseTo(1725);
  expect(formatMoney(1725, 'MXN')).toBe('1725,00 MXN');
  expect(formatMoney(1234567.891, 'COP')).toBe('1.234.567,89 COP');
});

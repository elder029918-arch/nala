import { evalMath } from './math';

test('operaciones básicas con × ÷ y coma decimal', () => {
  expect(evalMath('12 × 7 =')).toBe('84');
  expect(evalMath('1,5 + 2.5 =')).toBe('4');
  expect(evalMath('9 ÷ 2 =')).toBe('4,5');
  expect(evalMath('0.1+0.2 =')).toBe('0,3');
});

test('potencias, paréntesis, módulo y signo', () => {
  expect(evalMath('2^10 =')).toBe('1024');
  expect(evalMath('(2+3)*4 =')).toBe('20');
  expect(evalMath('10 % 3 =')).toBe('1');
  expect(evalMath('-3 + 5 =')).toBe('2');
  expect(evalMath('2^3^2 =')).toBe('512');
});

test('lo que no es una expresión válida devuelve null', () => {
  expect(evalMath('5/0 =')).toBeNull();
  expect(evalMath('hola =')).toBeNull();
  expect(evalMath('(1+ =')).toBeNull();
  expect(evalMath('12 × 7')).toBeNull();
  expect(evalMath('2^99999 =')).toBeNull();
  expect(evalMath('=')).toBeNull();
});

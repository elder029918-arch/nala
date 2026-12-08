import { registerPage, pages, type NalaPage } from './registry';

const fake = (id: string): NalaPage => ({ id, title: id, icon: '•', component: {} as NalaPage['component'] });

test('mantiene orden de registro y rechaza ids duplicados', () => {
  const a = fake('a');
  const b = fake('b');
  registerPage(a);
  registerPage(b);
  expect(pages().map((p) => p.id)).toEqual(['a', 'b']);
  expect(() => registerPage(a)).toThrow();
});

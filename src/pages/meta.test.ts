import { expect, it } from 'vitest';
import { PAGE_META, PAGE_ACCENT } from './meta';

it('cada página tiene su color', () => {
  for (const id of Object.keys(PAGE_META)) expect(PAGE_ACCENT[id], id).toMatch(/^#[0-9a-f]{6}$/i);
  expect(PAGE_ACCENT.todo).toBe('#30d158');
});

import { expect, test } from 'bun:test';
import { renderToStaticMarkup } from 'react-dom/server';
import { Checkbox } from './Checkbox';

const box = (props: Partial<Parameters<typeof Checkbox>[0]>) =>
  renderToStaticMarkup(<Checkbox checked={false} onChange={() => {}} {...props} />);
const DASH = 'M5.6 9h6.8';

test('a box is on, off, or a dash when only some of what it stands for are on', () => {
  expect(box({ checked: true })).toContain('foam');
  expect(box({ checked: true, some: true })).not.toContain(DASH);
  expect(box({ some: true })).toContain(DASH);
  expect(box({ some: true })).not.toContain('checked=""');
  expect(box({})).not.toContain('foam');
});

test('it stays the browser’s own checkbox, with a name and a ring for the keyboard', () => {
  const page = box({ label: 'All chats', disabled: true });
  expect(page).toMatch(/<input type="checkbox" aria-label="All chats"[^>]*disabled=""/);
  expect(page).toContain('has-focus-visible:outline-accent');
  expect(page).toContain('<svg aria-hidden="true"');
});

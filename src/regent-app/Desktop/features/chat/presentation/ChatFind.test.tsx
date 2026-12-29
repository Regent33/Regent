import { expect, test } from 'bun:test';
import { renderToStaticMarkup } from 'react-dom/server';
import { FindBar } from './ChatFind';

const bar = (query: string, count: number, current: number) =>
  renderToStaticMarkup(
    <FindBar
      find={{ open: true, query, count, current, input: { current: null }, setQuery: () => {}, go: () => {}, close: () => {} }}
    />,
  );

test('says which match is current, out of how many', () => {
  expect(bar('deploy', 12, 2)).toContain('3 of 12');
});

test('says when nothing matches and switches the arrows off', () => {
  const page = bar('zzz', 0, -1);
  expect(page).toContain('No matches');
  expect(page.match(/disabled=""/g)).toHaveLength(2);
});

test('stays quiet before anything is typed', () => {
  const page = bar('', 0, -1);
  expect(page).not.toContain('No matches');
  expect(page).toContain('aria-label="Find in this chat"');
});

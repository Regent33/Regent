import { expect, test } from 'bun:test';
import { renderToStaticMarkup } from 'react-dom/server';
import { ThinkingRow } from './ThinkingRow';

const words = (html: string) => html.replace(/<[^>]+>/g, ' ').replace(/\s+/g, ' ').trim();

test('it says what it is: thinking now, a thought and how long, or an old one', () => {
  expect(words(renderToStaticMarkup(<ThinkingRow text="Let me see." ms={2000} live />))).toBe('Thinking 2s');
  expect(words(renderToStaticMarkup(<ThinkingRow text="Let me see." ms={12_400} />))).toBe('Thought for 12s');
  expect(words(renderToStaticMarkup(<ThinkingRow text="Let me see." ms={65_000} />))).toBe('Thought for 1m 5s');
  expect(words(renderToStaticMarkup(<ThinkingRow text="Let me see." />))).toBe('Thinking');
});

test('it is folded, and a real disclosure the keyboard can open', () => {
  const html = renderToStaticMarkup(<ThinkingRow text="Let me see." ms={1} />);
  expect(html).toMatch(/^<details(?![^>]* open)/);
  expect(html).toContain('<summary');
});

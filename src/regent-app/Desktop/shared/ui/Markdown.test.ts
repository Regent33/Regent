import { expect, test } from 'bun:test';
import type { ReactElement } from 'react';
import { Markdown } from './Markdown';

// Reported 2026-12-24 as lag when the code editor opens: a new list of parts per
// drawing made React build every message of the chat from scratch each time.
test('every drawing hands over the same parts, so nothing in a message is built again', () => {
  const parts = () => {
    const box = Markdown.type({ text: 'Hello' }) as ReactElement<{ children: ReactElement<{ components: object }> }>;
    return box.props.children.props.components;
  };
  expect(parts()).toBe(parts());
});

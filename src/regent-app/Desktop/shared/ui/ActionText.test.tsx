import { expect, test } from 'bun:test';
import { renderToStaticMarkup } from 'react-dom/server';
import { ActionText } from './ActionText';

const page = (action: string) => renderToStaticMarkup(<ActionText lead="Blender: execute blender code" action={action} />);

test('a short question stays one line of words', () => {
  expect(page('{"view":"front"}')).toContain('Blender: execute blender code · view: front');
  expect(page('{"view":"front"}')).not.toContain('<button');
});

test('a long one is folded, says how much there is, and holds all of it', () => {
  const code = Array.from({ length: 63 }, (_, i) => `step(${i})`).join('\n');
  const long = page(JSON.stringify({ code }));
  expect(long).toContain('aria-expanded="false"');
  expect(long).toContain('Show all 64 lines');
  expect(long).toContain('step(62)');
  expect(long).not.toContain('\\n');
});

test('one endless line is folded too', () => {
  expect(page('x'.repeat(2000))).toContain('Show the whole line');
});

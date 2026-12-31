import { expect, test } from 'bun:test';
import { renderToStaticMarkup } from 'react-dom/server';
import { AskText } from './AskText';

const page = (prompt: string) => renderToStaticMarkup(<AskText prompt={prompt} className="p" />);

test('a permission to run a program names the app, and folds the program', () => {
  const code = Array.from({ length: 63 }, (_, i) => `step(${i})`).join('\n');
  const card = page(`Regent wants to use blender (execute blender code): ${JSON.stringify({ code })}. Allow it?`);
  expect(card).toContain('Regent wants to use blender (execute blender code)');
  expect(card).toContain('Show all 64 lines');
  expect(card).toContain('step(62)'); // a yes covers only what can be seen
  expect(card).not.toContain('\\n');
  expect(card).not.toContain('{&quot;code');
});

test('a sentence stays the sentence it was', () => {
  for (const said of ['Regent wants to use computer use: click the Send button. Allow it?', 'Which one: a or b?']) {
    expect(page(said)).toBe(`<p class="p">${said}</p>`);
  }
});

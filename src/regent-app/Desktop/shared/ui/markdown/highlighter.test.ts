import { expect, test } from 'bun:test';
import { highlightCode } from './highlighter';

test('a chat full of code is coloured block by block, the newest first, with room between', async () => {
  await highlightCode('const ready = 1;', 'ts'); // the language is there
  const order: string[] = [];
  const blocks = ['one', 'two', 'three'].map((name) => highlightCode(`const ${name} = 1;`, 'ts').then(() => order.push(name)));
  // What you click meanwhile has to get its turn.
  const click = new Promise<void>((done) => setTimeout(() => done(void order.push('click')), 1));
  await Promise.all([...blocks, click]);
  expect(order.filter((name) => name !== 'click')).toEqual(['three', 'two', 'one']);
  expect(order.at(-1)).not.toBe('click');
});

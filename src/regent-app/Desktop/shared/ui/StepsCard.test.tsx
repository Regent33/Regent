import { expect, test } from 'bun:test';
import { renderToStaticMarkup } from 'react-dom/server';
import type { TranscriptItem } from '@/shared/kernel/transcript';
import { patchLines } from './CodeLines';
import { shownFolded, StepsCard } from './StepsCard';

type Step = Extract<TranscriptItem, { kind: 'tool' }>;
const read = (detail: string): Step => ({ kind: 'tool', name: 'read_file', done: true, detail });
const edit = (path: string): Step => ({ kind: 'tool', name: 'file_edit', done: true, detail: path, adds: 2, dels: 1, code: { kind: 'replace', path, before: 'old', after: `new ${path}` } });
const STEPS = [read('one.ts'), edit('a.ts'), read('two.ts'), edit('b.ts'), read('three.ts')];
const html = (items: readonly Step[], live: boolean) => renderToStaticMarkup(<StepsCard items={items} live={live} />);

test('when it is over many steps are one line, with what they changed', () => {
  const page = html(STEPS, false);
  expect(page).toContain('5 steps');
  expect(page).toContain('aria-expanded="false"');
  expect([page.includes('+4'), page.includes('−2'), page.includes('one.ts')]).toEqual([true, true, false]);
});

test('while he works the code shows as it is written, and the step he is on', () => {
  expect(shownFolded(STEPS, true)).toEqual([1, 3, 4]);
  const page = html(STEPS, true);
  expect(page.match(/<details class="group" open/g)?.length).toBe(1);
  expect([page.includes('new b.ts'), page.includes('three.ts'), page.includes('one.ts')]).toEqual([true, true, false]);
});

test('a few steps stand there as they are', () => {
  const page = html(STEPS.slice(0, 3), false);
  expect([page.includes('one.ts'), page.includes('aria-expanded')]).toEqual([true, false]);
});

test('a patch in the colours of a diff', () => {
  const patch = '*** Begin Patch\n*** Update File: a.ts\n@@\n same\n-old\n+new\n*** End Patch';
  expect(patchLines(patch).map((l) => `${l.kind} ${l.text}`)).toEqual(['hunk a.ts', 'context same', 'removed old', 'added new']);
});

test('the file’s name comes first, and a long one is folded into a window', () => {
  const page = html([{ kind: 'tool', name: 'write_file', done: true, code: { kind: 'write', path: 'src/deep/fold.ts', after: 'x\n'.repeat(40) } }], true);
  expect(page).toContain('>fold.ts</span>');
  expect(page).toContain('>src/deep</span>');
  expect(page).toContain('Show all 40 lines');
});

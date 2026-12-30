import { expect, test } from 'bun:test';
import { changesOf, markOf, treeMarks } from './gitMarks';
import { parseUnifiedDiff } from './parseDiff';

const entry = (status: string, path: string) => ({ path, status, staged: false });
const ENTRIES = [
  entry(' M', 'app/src/a.ts'),
  entry('??', 'app/src/new/b.ts'),
  entry('??', 'app/src/new/c.ts'),
  entry(' D', 'app/old.ts'),
  entry('??', 'docs/elsewhere.md'),
];

test('git’s letters as one mark', () => {
  expect(['??', 'A ', 'AM', ' M', 'M ', ' D', 'R ', 'UU', 'AA'].map(markOf)).toEqual([
    'new', 'new', 'new', 'changed', 'changed', 'deleted', 'renamed', 'conflict', 'conflict',
  ]);
});

test('files and the folders they are in are marked, from the folder that is open', () => {
  expect(Object.fromEntries(treeMarks(ENTRIES, 'app/'))).toEqual({
    'src/a.ts': 'changed', src: 'changed', 'src/new/b.ts': 'new', 'src/new/c.ts': 'new', 'src/new': 'new', 'old.ts': 'deleted',
  });
  expect(treeMarks(ENTRIES, '').get('docs')).toBe('new');
});

// The number said 31 and the list 23: new files were left out (2026-12-30).
test('every file that is counted has a row, also one without lines to show', () => {
  const files = parseUnifiedDiff('diff --git a/app/src/a.ts b/app/src/a.ts\n@@ -1 +1 @@\n-x\n+y\n');
  const rows = changesOf(ENTRIES, files);
  expect(rows.map((row) => row.path)).toEqual(ENTRIES.map((e) => e.path));
  expect([rows[0].diff?.adds, rows[1].diff?.lines]).toEqual([1, []]);
  expect(changesOf(ENTRIES, undefined)[0].diff).toBeUndefined();
});

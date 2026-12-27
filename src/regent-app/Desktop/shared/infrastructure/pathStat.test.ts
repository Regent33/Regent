import { expect, test } from 'bun:test';
import { createPathLookup, type PathHit } from '@/shared/infrastructure/pathStat';

const pdf: PathHit = { path: 'C:\\w\\out\\a.pdf', dir: false, opens: true };

function fake(answer: (path: string) => PathHit | null) {
  const calls: { paths: string[]; base: string | undefined }[] = [];
  const stat = async (paths: string[], base: string | undefined) => {
    calls.push({ paths, base });
    return paths.map(answer);
  };
  return { calls, stat };
}

test('a burst of lookups is one shell call per workspace, and then cached', async () => {
  const { calls, stat } = fake((p) => (p.endsWith('a.pdf') ? pdf : null));
  const lookup = createPathLookup(stat);
  lookup.ensure('C:\\w\\out\\a.pdf', 'C:\\w');
  lookup.ensure('out/a.pdf', 'C:\\w');
  lookup.ensure('out/a.pdf', 'C:\\w'); // a streaming re-render asks again
  lookup.ensure('C:\\nope.txt', 'C:\\w');
  await lookup.flush();
  expect(calls).toHaveLength(2); // rooted paths need no base; relative ones share it
  expect(calls.flatMap((c) => c.paths).sort()).toEqual(['C:\\nope.txt', 'C:\\w\\out\\a.pdf', 'out/a.pdf']);
  expect(lookup.peek('out/a.pdf', 'C:\\w')).toEqual(pdf);
  expect(lookup.peek('C:\\nope.txt', 'C:\\w')).toBeNull();
  lookup.ensure('out/a.pdf', 'C:\\w');
  await lookup.flush();
  expect(calls).toHaveLength(2);
});

test('a relative path with no workspace is never guessed at', async () => {
  const { calls, stat } = fake(() => pdf);
  const lookup = createPathLookup(stat);
  lookup.ensure('out/a.pdf', undefined);
  await lookup.flush();
  expect(calls).toHaveLength(0);
  expect(lookup.peek('out/a.pdf', undefined)).toBeUndefined();
});

test('a miss is looked at again later: Regent may name a file before writing it', async () => {
  let clock = 0;
  let exists = false;
  const { calls, stat } = fake(() => (exists ? pdf : null));
  const lookup = createPathLookup(stat, () => clock);
  lookup.ensure('C:\\w\\out\\a.pdf', undefined);
  await lookup.flush();
  exists = true;
  lookup.ensure('C:\\w\\out\\a.pdf', undefined);
  await lookup.flush();
  expect(calls).toHaveLength(1); // still within the miss window
  clock = 10_000;
  lookup.ensure('C:\\w\\out\\a.pdf', undefined);
  await lookup.flush();
  expect(lookup.peek('C:\\w\\out\\a.pdf', undefined)).toEqual(pdf);
});

test('lookups settle on their own after a quiet moment (debounced)', async () => {
  const { calls, stat } = fake(() => pdf);
  const lookup = createPathLookup(stat, Date.now, 5);
  lookup.ensure('C:\\a.pdf', undefined);
  lookup.ensure('C:\\b.pdf', undefined);
  expect(calls).toHaveLength(0);
  await new Promise((r) => setTimeout(r, 30));
  expect(calls).toEqual([{ paths: ['C:\\a.pdf', 'C:\\b.pdf'], base: undefined }]);
});

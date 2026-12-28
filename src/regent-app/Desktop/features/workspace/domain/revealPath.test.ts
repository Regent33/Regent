import { expect, test } from 'bun:test';
import type { TreeEntry } from '@/features/workspace/domain/workspaceModel';
import { walkToPath } from '@/features/workspace/domain/revealPath';

const dir = (path: string): TreeEntry => ({ name: path.split('/').at(-1) ?? path, path, isDir: true });
const file = (path: string): TreeEntry => ({ name: path.split('/').at(-1) ?? path, path, isDir: false });

const TREE: Record<string, TreeEntry[]> = {
  '': [dir('Out'), dir('src'), file('README.md')],
  Out: [dir('Out/Report'), file('Out/a.pdf')],
  'Out/Report': [file('Out/Report/plan.pdf')],
  src: [file('src/main.ts')],
};

function lister() {
  const asked: string[] = [];
  const list = async (path: string) => {
    asked.push(path);
    return TREE[path];
  };
  return { asked, list };
}

test('walks down from the root, expanding every folder on the way', async () => {
  const { asked, list } = lister();
  const found = await walkToPath('Out/Report/plan.pdf', list);
  expect(found).toEqual({ target: file('Out/Report/plan.pdf'), ancestors: ['Out', 'Out/Report'] });
  expect(asked).toEqual(['', 'Out', 'Out/Report']);
});

test('a chat path in another case finds the tree’s own spelling', async () => {
  const found = await walkToPath('out/report/PLAN.pdf', lister().list);
  expect(found?.target.path).toBe('Out/Report/plan.pdf');
  expect(found?.ancestors).toEqual(['Out', 'Out/Report']);
});

test('a folder is a target too; a root-level file needs no expanding', async () => {
  expect(await walkToPath('src', lister().list)).toEqual({ target: dir('src'), ancestors: [] });
  expect(await walkToPath('README.md', lister().list)).toEqual({ target: file('README.md'), ancestors: [] });
});

test('something the tree does not list is not found, so the OS reveals it instead', async () => {
  expect(await walkToPath('node_modules/x/index.js', lister().list)).toBeUndefined();
  expect(await walkToPath('Out/missing.pdf', lister().list)).toBeUndefined();
  expect(await walkToPath('README.md/x', lister().list)).toBeUndefined();
  expect(await walkToPath('', lister().list)).toBeUndefined();
});

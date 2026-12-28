import { expect, test } from 'bun:test';
import { FOLDER_MIME, type FolderEntry, folderBundle, walkFolder } from './folderBundle';

const file = (name: string, text: string): FolderEntry => ({
  isFile: true,
  isDirectory: false,
  name,
  file: (ok) => ok(new File([text], name)),
});
const broken = (name: string): FolderEntry => ({
  isFile: true,
  isDirectory: false,
  name,
  file: (_ok, fail) => fail(new Error('gone')),
});
// Chromium hands a directory's entries over in batches; an empty batch ends it.
const dir = (name: string, children: FolderEntry[]): FolderEntry => ({
  isFile: false,
  isDirectory: true,
  name,
  createReader: () => {
    const batches = [children.slice(0, 2), children.slice(2), []];
    return { readEntries: (ok) => ok(batches.shift() ?? []) };
  },
});

const project = dir('proj', [
  file('index.php', '<?php echo 1;'),
  dir('src', [file('a.php', 'a'), dir('lib', [file('b.php', 'b')])]),
  dir('.git', [file('HEAD', 'ref')]),
  dir('node_modules', [file('x.js', 'x')]),
  file('README.md', '# proj'),
]);

test('a folder is read with paths inside it, skipping .git and node_modules', async () => {
  const walked = await walkFolder(project);
  expect(walked.files.map((f) => f.rel).sort()).toEqual([
    'README.md',
    'index.php',
    'src/a.php',
    'src/lib/b.php',
  ]);
  expect(walked).toMatchObject({ complete: true, unreadable: 0 });
});

test('a big folder stops at the limit and says so', async () => {
  const walked = await walkFolder(project, { files: 2, bytes: 1024 });
  expect(walked.files).toHaveLength(2);
  expect(walked.complete).toBe(false);
  // A file too big for what is left is skipped; smaller ones still fit.
  const tight = await walkFolder(project, { files: 50, bytes: 14 });
  expect(tight.files.map((f) => f.rel)).toEqual(['index.php', 'src/a.php']);
  expect(tight.complete).toBe(false);
});

test('a file that cannot be read is counted, not fatal', async () => {
  const walked = await walkFolder(dir('p', [broken('locked.db'), file('ok.txt', 'ok')]));
  expect(walked.files.map((f) => f.rel)).toEqual(['ok.txt']);
  expect(walked.unreadable).toBe(1);
});

test('the bundle is one attachment the deacon stages as a folder', async () => {
  const walked = await walkFolder(project);
  const bundle = await folderBundle('proj', walked.files);
  expect(bundle.name).toBe('proj');
  expect(bundle.type).toBe(FOLDER_MIME);
  const parsed = JSON.parse(await bundle.text()) as {
    files: { path: string; data_base64: string }[];
  };
  const lib = parsed.files.find((f) => f.path === 'src/lib/b.php');
  expect(atob(lib?.data_base64 ?? '')).toBe('b');
});

test('a failed directory read is counted alongside successful files', async () => {
  const locked = dir('locked', []);
  locked.createReader = () => ({ readEntries: (_, fail) => fail(new Error('denied')) });
  const result = await walkFolder(dir('root', [file('ok', '1'), locked]));
  expect(result.files.map(f => f.rel)).toEqual(['ok']);
  expect(result.unreadable).toBe(1);
});

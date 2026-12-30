import { expect, test } from 'bun:test';
import { pasteFiles } from './clipboardFiles';
import { FOLDER_MIME, type FolderEntry } from './folderBundle';

async function paste(files: File[], text = '', itemsOnly = false) {
  let prevented = false;
  const received: File[] = [];
  await pasteFiles(
    {
      clipboardData: {
        items: files.map((file) => ({ kind: 'file', getAsFile: () => file })),
        files: itemsOnly ? [] : files,
        getData: () => text,
      },
      preventDefault: () => {
        prevented = true;
      },
    },
    (picked) => received.push(...picked),
  );
  return { prevented, received };
}

test('pasting a screenshot attaches bytes once and suppresses the empty text paste', async () => {
  const result = await paste([new File(['png bytes'], 'image.png', { type: 'image/png' })]);
  expect(result.received).toHaveLength(1);
  expect(await result.received[0]!.text()).toBe('png bytes');
  expect(result.received[0]!.type).toBe('image/png');
  expect(result.prevented).toBe(true);
});

test('a file-list-only clipboard still attaches its files', async () => {
  const received: File[] = [];
  await pasteFiles(
    {
      clipboardData: {
        items: [],
        files: [new File(['pdf'], 'report.pdf')],
        getData: () => '',
      },
      preventDefault: () => {},
    },
    (files) => received.push(...files),
  );
  expect(received.map((file) => file.name)).toEqual(['report.pdf']);
});

test('oversized clipboard images reach size validation without reading their bytes', async () => {
  const large = new File(['x'], 'large.png', { type: 'image/png' });
  Object.defineProperty(large, 'size', { value: 20 * 1024 * 1024 + 1 });
  large.arrayBuffer = () => {
    throw new Error('must not read oversized image');
  };
  expect((await paste([large])).received[0]).toBe(large);
});

test('clipboard item images work even when the file list is empty', async () => {
  const result = await paste([new File(['jpeg'], 'image.jpg', { type: 'image/jpeg' })], '', true);
  expect(result.received).toHaveLength(1);
});

test('repeated screenshots get different names so staging cannot overwrite them', async () => {
  const source = new File(['x'], 'image.png', { type: 'image/png' });
  const first = await paste([source]);
  const second = await paste([source]);
  expect(first.received[0]!.name).not.toBe(second.received[0]!.name);
});

test('ordinary text and mixed clipboard text keep the normal paste behavior', async () => {
  expect((await paste([], 'hello')).prevented).toBe(false);
  const mixed = await paste([new File(['x'], 'image.png', { type: 'image/png' })], 'caption');
  expect(mixed.received).toHaveLength(1);
  expect(mixed.prevented).toBe(false);
});

// Explorer: Ctrl+C on a folder, Ctrl+V in the chat box. The webview hands over
// a File for the folder (no bytes) and, where it can, the folder's entry.
const folderEntry = (name: string, files: Record<string, string>): FolderEntry => ({
  isFile: false,
  isDirectory: true,
  name,
  createReader: () => {
    const batches: FolderEntry[][] = [
      Object.entries(files).map(([file, text]) => ({
        isFile: true,
        isDirectory: false,
        name: file,
        file: (ok) => ok(new File([text], file)),
      })),
      [],
    ];
    return { readEntries: (ok) => ok(batches.shift() ?? []) };
  },
});
const folderFile = (name: string) => {
  const file = new File([], name);
  file.slice = () => {
    throw new DOMException('A requested file or directory could not be found', 'NotFoundError');
  };
  return file;
};

async function pasteItems(items: { file: File; entry?: FolderEntry }[]) {
  const received: File[] = [];
  const problems: string[] = [];
  await pasteFiles(
    {
      clipboardData: {
        items: items.map(({ file, entry }) => ({
          kind: 'file',
          getAsFile: () => file,
          webkitGetAsEntry: () => entry ?? null,
        })),
        files: items.map(({ file }) => file),
        getData: () => '',
      },
      preventDefault: () => {},
    },
    (picked) => received.push(...picked),
    (problem) => problems.push(problem),
  );
  return { received, problems };
}

test('a pasted folder attaches as one folder with its files inside', async () => {
  const entry = folderEntry('proj', { 'index.php': '<?php', 'a.txt': 'a' });
  const { received, problems } = await pasteItems([{ file: folderFile('proj'), entry }]);
  expect(received.map((file) => [file.name, file.type])).toEqual([['proj', FOLDER_MIME]]);
  const bundle = JSON.parse(await received[0]!.text()) as { files: { path: string }[] };
  expect(bundle.files.map((f) => f.path).sort()).toEqual(['a.txt', 'index.php']);
  expect(problems).toEqual([]);
});

test('a pasted item with no readable bytes says so instead of failing at send', async () => {
  const pdf = new File(['%PDF'], 'lab.pdf');
  const { received, problems } = await pasteItems([{ file: folderFile('proj') }, { file: pdf }]);
  expect(received.map((file) => file.name)).toEqual(['lab.pdf']);
  expect(problems).toHaveLength(1);
  expect(problems[0]).toContain('proj');
});

test('a folder entry with no File handle survives a mixed paste', async () => {
  const received: File[] = [];
  const entry = folderEntry('sources', { 'a.txt': 'sample' });
  const other = new File(['b'], 'b.txt');
  await pasteFiles({
    clipboardData: {
      items: [
        { kind: 'file', getAsFile: () => null, webkitGetAsEntry: () => entry },
        { kind: 'file', getAsFile: () => other },
      ],
      files: [other],
      getData: () => '',
    },
    preventDefault() {},
  }, files => received.push(...files));
  expect(received.map(f => f.name)).toEqual(['sources', 'b.txt']);
});

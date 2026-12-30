// Tapping a file in Files puts it on the chat's context chip, every time.
import { afterEach, expect, test } from 'bun:test';
import { renderToStaticMarkup } from 'react-dom/server';
import { clearEditorContext, currentOpenFile } from '@/shared/state/openFile';
import { useOpenFile } from './useWorkspace';

const shell = globalThis as { window?: unknown };
const before = shell.window;
afterEach(() => {
  clearEditorContext();
  if (before === undefined) delete shell.window;
  else shell.window = before;
});

/** The hook's `open`, with the engine answering each read from `files`. */
function opener(files: Record<string, unknown>) {
  const invoke = async (_cmd: string, { params }: { params: { path: string } }) =>
    params.path in files ? { result: files[params.path] } : { error: { message: 'gone' } };
  shell.window = { __TAURI_INTERNALS__: { invoke } };
  let open: ReturnType<typeof useOpenFile>['open'] | undefined;
  const Probe = () => {
    open = useOpenFile('s1').open;
    return null;
  };
  renderToStaticMarkup(<Probe />);
  return open!;
}

test('a tapped file is the chat context, again after the chip was removed', async () => {
  const open = opener({
    'a.php': { text: '<?php', rev: 'r1' },
    'lab.pdf': { binary: true, rev: 'r2' },
  });
  for (const path of ['a.php', 'a.php', 'lab.pdf', 'lab.pdf']) {
    await open(path);
    expect(currentOpenFile().path).toBe(path);
    clearEditorContext(); // the chip's ×
  }
});

test('a file that cannot be read is not offered as context', async () => {
  await opener({})('missing.txt');
  expect(currentOpenFile().path).toBeUndefined();
});

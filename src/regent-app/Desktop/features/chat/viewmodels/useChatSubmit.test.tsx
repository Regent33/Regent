// The file tapped in Files goes out with the next message, unless its chip is off.
import { afterEach, expect, test } from 'bun:test';
import { renderToStaticMarkup } from 'react-dom/server';
import { clearEditorContext, setContextEnabled, setOpenFile } from '@/shared/state/openFile';
import { useChatSubmit } from './useChatSubmit';

const shell = globalThis as { window?: unknown };
const before = shell.window;
afterEach(() => {
  clearEditorContext();
  setContextEnabled(true);
  if (before === undefined) delete shell.window;
  else shell.window = before;
});

/** What `prompt.submit` carried for one message. */
function sent(text: string): Promise<Record<string, unknown>> {
  return new Promise((resolve) => {
    const invoke = async (_cmd: string, { method, params }: { method: string; params: Record<string, unknown> }) => {
      if (method === 'prompt.submit') resolve(params);
      return { result: {} };
    };
    shell.window = { __TAURI_INTERNALS__: { invoke } };
    let submit: ReturnType<typeof useChatSubmit> | undefined;
    const Probe = () => {
      submit = useChatSubmit(async () => ({ ok: true, id: 's1' }), () => {}, { current: true });
      return null;
    };
    renderToStaticMarkup(<Probe />);
    submit!(text);
  });
}

test('the open file goes out with the message, and a chip switched off keeps it back', async () => {
  setOpenFile('docs/lab.pdf');
  expect(await sent('what is this')).toEqual({ session_id: 's1', text: 'what is this', open_file: 'docs/lab.pdf' });
  setContextEnabled(false);
  expect(await sent('and now')).toEqual({ session_id: 's1', text: 'and now' });
});

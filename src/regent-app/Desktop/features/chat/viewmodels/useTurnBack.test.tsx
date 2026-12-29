// Edit and Try again: the engine takes the turn back first, then it goes out again.
import { afterEach, expect, test } from 'bun:test';
import { renderToStaticMarkup } from 'react-dom/server';
import type { ChatEvent, TranscriptItem } from '@/shared/kernel/transcript';
import type { TurnTools } from '@/shared/ui/turnTools';
import { useTurnBack } from './useTurnBack';

const shell = globalThis as { window?: unknown };
const before = shell.window;
afterEach(() => {
  if (before === undefined) delete shell.window;
  else shell.window = before;
});

const items: TranscriptItem[] = [
  { kind: 'user', text: 'look' },
  { kind: 'assistant', text: 'seen', streaming: false },
  { kind: 'user', text: 'and now?' },
  { kind: 'error', message: 'out of credit' },
];
const rows = [
  { id: 7, role: 'user', text: 'look\n[attached file: C:\\s\\a.png]' },
  { id: 8, role: 'assistant', text: 'seen' },
  { id: 9, role: 'user', text: 'and now?' },
  { id: 10, role: 'assistant', text: '(no reply: this turn ended before I answered)' },
];

/** Every step in order: what the engine was asked, what the screen did, what was sent. */
async function steps(
  use: (tools: TurnTools) => void,
  answers: { history?: unknown[]; removed?: boolean; items?: TranscriptItem[] } = {},
): Promise<unknown[][]> {
  const seen: unknown[][] = [];
  const invoke = async (_cmd: string, { method, params }: { method: string; params: Record<string, unknown> }) => {
    seen.push([method, params.message_id ?? params.newest]);
    if (method === 'session.history') return { result: answers.history ?? rows };
    return { result: { removed: answers.removed ?? true, text: rows.find((r) => r.id === params.message_id)?.text } };
  };
  shell.window = { __TAURI_INTERNALS__: { invoke } };
  let tools: TurnTools | undefined;
  const Probe = () => {
    tools = useTurnBack({
      sessionId: 's1',
      items: answers.items ?? items,
      busy: false,
      submit: (text, _files, onDisk) => seen.push(['send', text, onDisk]),
      dispatch: (e: ChatEvent) => seen.push(e.type === 'rewound' ? ['screen', e.at] : [e.type]),
    });
    return null;
  };
  renderToStaticMarkup(<Probe />);
  use(tools!);
  await new Promise((done) => setTimeout(done, 20));
  return seen;
}

const HISTORY = ['session.history', undefined];

test('try again after an error sends the same words once more', async () => {
  expect(await steps((x) => x.again(3))).toEqual([HISTORY, ['session.rewind', 9], ['screen', 2], ['send', 'and now?', []]]);
});

test('an edited message replaces itself and what followed, with its files', async () => {
  expect(await steps((x) => x.edit(0, 'look closer'))).toEqual([
    HISTORY,
    ['session.rewind', 7],
    ['screen', 0],
    ['send', 'look closer', ['C:\\s\\a.png']],
  ]);
});

test('nothing goes when the engine cannot take it back', async () => {
  expect(await steps((x) => x.edit(0, 'x'), { removed: false })).toEqual([HISTORY, ['session.rewind', 7], ['notice']]);
  // Shortened away: an older message without its saved row.
  expect(await steps((x) => x.edit(0, 'x'), { history: rows.slice(2) })).toEqual([HISTORY, ['notice']]);
});

test('a newest message without a row is taken back by its words, or was never saved', async () => {
  const history = rows.slice(0, 2);
  const again = [['screen', 2], ['send', 'and now?', []]];
  expect(await steps((x) => x.again(3), { history })).toEqual([HISTORY, ['session.rewind', 'and now?'], ...again]);
  expect(await steps((x) => x.again(3), { history, removed: false })).toEqual([HISTORY, ['session.rewind', 'and now?'], ...again]);
  const goal: TranscriptItem[] = [...items.slice(0, 2), { kind: 'user', text: '/goal tidy up' }];
  expect((await steps((x) => x.again(2), { history, items: goal }))[1]).toEqual(['session.rewind', 'tidy up']);
});

test('a message that never got out takes nothing back', async () => {
  const unsent: TranscriptItem[] = [...items.slice(0, 2), { kind: 'user', text: 'look', unsent: true }];
  expect(await steps((x) => x.again(2), { items: unsent })).toEqual([HISTORY, ['screen', 2], ['send', 'look', []]]);
});

test('two quick clicks send once', async () => {
  const seen = await steps((x) => {
    x.again(3);
    x.again(3);
  });
  expect(seen.filter((s) => s[0] === 'send')).toHaveLength(1);
});

test('a command the App answered itself is not offered', async () => {
  await steps((x) => {
    expect(x.mine('/status')).toBe(false);
    expect(x.mine('/goal tidy up')).toBe(true);
    expect(x.mine('hello')).toBe(true);
  });
});

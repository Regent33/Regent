import { expect, test } from 'bun:test';
import { detailFromResult, detailFromStart, rowToItems } from '@/features/chat/data/eventDetails';

// The file a tool made is the tool row's detail, so it can be a Ctrl+click link.
test('a made file is the tool row detail, whatever key the tool reports it under', () => {
  const made = (r: object) => detailFromResult(JSON.stringify(r)).detail;
  expect(made({ ok: true, path: 'C:\\w\\clip.mp4' })).toBe('C:\\w\\clip.mp4'); // render_video, edit_video
  expect(made({ success: true, file: 'C:\\w\\a.pdf' })).toBe('C:\\w\\a.pdf'); // send_file
  expect(made({ created: 'C:\\w\\deck.pptx', folder: 'C:\\w' })).toBe('C:\\w\\deck.pptx'); // create_document
  expect(made({ paths: ['C:\\w\\a.mp4', 'C:\\w\\a.png'] })).toBe('C:\\w\\a.mp4 · C:\\w\\a.png'); // export_project
});

// The engine cuts the arguments at 500 characters, so it says itself how many.
test('a step that starts agents says how many', () => {
  const start = (agents: number) => detailFromStart({ tool: 'delegate_task', agents, args_summary: '{"tasks":["read the first de…' });
  expect(start(3)).toBe('3 agents');
  expect(start(1)).toBe('1 agent');
  expect(detailFromStart({ tool: 'terminal', args_summary: '{"command":"dir"}' })).toBe('$ dir');
});

// Eight rows in a row said "regent" and nothing else (owner, 2026-12-26).
test('a step says what it did, not only which tool it was', () => {
  const said = (tool: string, args: object) => detailFromStart({ tool, args_summary: JSON.stringify(args) });
  expect(said('regent', { method: 'kanban.remove', params: { id: 'task_1' } })).toBe('kanban.remove task_1');
  expect(said('regent', { method: 'status.get' })).toBe('status.get');
  expect(said('kanban', { action: 'create', title: 'Order flour' })).toBe('create Order flour');
  expect(said('kanban', { action: 'list' })).toBe('list');
  expect(said('web_search', { query: 'quiet cafes' })).toBe('quiet cafes');
  expect(said('calc', { expression: '6*7' })).toBeUndefined();
});

test('a stored assistant reply replays as an assistant bubble', () => {
  expect(rowToItems({ role: 'assistant', text: 'here it is' })).toEqual([
    { kind: 'assistant', text: 'here it is', streaming: false },
  ]);
});

// The backend keeps the interrupted QUESTION in context by closing the
// exchange with a placeholder reply. Replaying that as a normal bubble made
// Regent look like it had answered "(no reply — …)"; it is bookkeeping.
test('the stopped-turn placeholder replays as a quiet notice, not a reply', () => {
  const replays = (text: string) => rowToItems({ role: 'assistant', text });
  // The engine's two notes, word for word (regent-agent turn.rs, regent-kernel transcript.rs).
  expect(replays('(no reply — the user interrupted me before I answered)')).toEqual([{ kind: 'notice', text: 'Stopped.', tone: 'ok' }]);
  expect(replays('(no reply: this turn ended before I answered)')).toEqual([{ kind: 'notice', text: 'This message got no answer.', tone: 'ok' }]);
});

test('a stopped answer keeps the words that were read', () => {
  const kept = { kind: 'assistant', text: 'Once upon a time', streaming: false };
  const replays = (stopped: 'user' | 'broke') => rowToItems({ role: 'assistant', text: 'Once upon a time', stopped });
  expect(replays('user')).toEqual([kept, { kind: 'notice', text: 'Stopped.', tone: 'ok' }]);
  expect(replays('broke')).toEqual([kept, { kind: 'notice', text: 'The answer broke off here.', tone: 'ok' }]);
});

test('a stored thought keeps how long it took, as the live one shows it', () => {
  expect(rowToItems({ role: 'assistant', text: 'Hello', reasoning: 'Let me see.', reasoning_ms: 12_400 })[0]).toEqual({
    kind: 'thinking',
    text: 'Let me see.',
    ms: 12_400,
  });
  expect(rowToItems({ role: 'assistant', text: 'Hello', reasoning: 'Old.' })[0]).toEqual({ kind: 'thinking', text: 'Old.' });
});

// Back from another page, a coding task was the bare words "Code task" and a
// command only "Terminal" (blind test, 2026-12-30).
test('a chat opened again shows what each step did, and those of a coding task', () => {
  const items = rowToItems({
    role: 'assistant',
    tool_call_details: [
      { name: 'terminal', args_summary: '{"command":"npm test"}', result_summary: '{"exit_code":1,"backend":"local"}\n2 failed' },
      {
        name: 'code_task',
        args_summary: '{}',
        result_summary: '{"success":true}',
        steps: [
          { name: 'read_file', args_summary: '{"path":"gone.md"}', is_error: true, result_summary: '{"error":"no such file"}' },
          { name: 'load_tools', args_summary: '{}' },
          { name: 'file_edit', args_detail: { kind: 'replace', path: 'a.ts', before: 'a', after: 'b' }, result_summary: '{"path":"a.ts","lines_added":2,"lines_removed":1}' },
        ],
      },
    ],
  });
  expect(items).toMatchObject([
    { kind: 'tool', name: 'terminal', done: true, detail: '$ npm test', exit: 1 },
    { kind: 'tool', name: 'code_task', done: true },
    { kind: 'tool', name: 'read_file', isError: true, detail: 'no such file' },
    { kind: 'tool', name: 'file_edit', detail: 'a.ts', adds: 2, dels: 1, code: { after: 'b' } },
  ]);
  expect(items).toHaveLength(4);
});

test('a command that failed says with which number, one that worked says nothing', () => {
  expect(detailFromResult('{"exit_code":1}\nnpm: not found').exit).toBe(1);
  expect(detailFromResult('{"exit_code":0}\nok').exit).toBeUndefined();
});

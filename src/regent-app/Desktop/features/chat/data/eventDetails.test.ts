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

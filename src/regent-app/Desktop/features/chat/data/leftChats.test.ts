// Leaving a chat lost the question Regent was waiting on, the start of the
// running answer, and why an answer didn't come.
import { expect, test } from 'bun:test';
import type { DeaconEvent } from '@/shared/state/deaconBus';
import type { TranscriptState } from '@/shared/kernel/transcript';
import { backToChat, leaveChat } from './leftChats';

const heard = new Set<(event: DeaconEvent) => void>();
const listen = (_: unknown, handler: (event: DeaconEvent) => void) => {
  heard.add(handler);
  return () => void heard.delete(handler);
};
const say = (method: string, params: Record<string, unknown> = {}) => {
  for (const handler of [...heard]) handler({ method, params });
};
const RUNNING: TranscriptState = {
  busy: true,
  items: [
    { kind: 'user', text: 'plan my week' },
    { kind: 'assistant', text: 'Monday: ', streaming: true },
  ],
};

test('the running answer goes on, and a question is still there', () => {
  leaveChat('a', RUNNING, undefined, listen);
  say('message.delta', { text: 'rest' });
  say('approval.request', { tool: 'terminal', action: 'rm x' });
  const now = backToChat('a');
  expect(now?.state.items.slice(1)).toEqual([
    { kind: 'assistant', text: 'Monday: rest', streaming: false },
    { kind: 'approval', tool: 'terminal', action: 'rm x', reason: '' },
  ]);
  expect(heard.size).toBe(0);
  expect(backToChat('a')).toBeUndefined();
});

test('an answer that ended is in the history; one that failed says why', () => {
  leaveChat('a', RUNNING, undefined, listen);
  say('turn.complete');
  expect([backToChat('a'), heard.size]).toEqual([undefined, 0]);
  leaveChat('a', RUNNING, undefined, listen);
  say('turn.complete', { error: 'no key', why: 'no_key', about: 'Groq' });
  expect(backToChat('a')?.state.items.at(-1)).toEqual({ kind: 'error', message: 'no key', why: 'no_key', about: 'Groq' });
});

test('nothing is kept of a chat that is over', () => {
  leaveChat('a', { busy: false, items: [{ kind: 'user', text: 'hi' }, { kind: 'assistant', text: 'Hello', streaming: false }] }, undefined, listen);
  expect(heard.size).toBe(0);
});

// Look at the Board and come back: the code he wrote meanwhile was missing, and
// the chat showed no more of it (owner, 2026-12-30).
test('the steps of its coding session go on, and it is followed again', () => {
  const at: TranscriptState = { busy: true, items: [{ kind: 'tool', name: 'code_task', done: false }] };
  leaveChat('a', at, { active: true, sessions: ['code'] }, listen);
  say('tool.start', { tool: 'write_file', args_detail: { kind: 'write', path: 'a.ts', after: 'x' } });
  const back = backToChat('a');
  expect(back?.work).toEqual({ active: true, sessions: ['code'] });
  expect(back?.state.items.some((i) => i.kind === 'tool' && i.name === 'write_file' && i.code?.after === 'x')).toBe(true);
  expect(heard.size).toBe(0);
});

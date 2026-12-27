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
  leaveChat('a', RUNNING, listen);
  say('message.delta', { text: 'rest' });
  say('approval.request', { tool: 'terminal', action: 'rm x' });
  const now = backToChat('a');
  expect(now?.items.slice(1)).toEqual([
    { kind: 'assistant', text: 'Monday: rest', streaming: false },
    { kind: 'approval', tool: 'terminal', action: 'rm x', reason: '' },
  ]);
  expect(heard.size).toBe(0);
  expect(backToChat('a')).toBeUndefined();
});

test('an answer that ended is in the history; one that failed says why', () => {
  leaveChat('a', RUNNING, listen);
  say('turn.complete');
  expect([backToChat('a'), heard.size]).toEqual([undefined, 0]);
  leaveChat('a', RUNNING, listen);
  say('turn.complete', { error: 'no key', why: 'no_key', about: 'Groq' });
  expect(backToChat('a')?.items.at(-1)).toEqual({ kind: 'error', message: 'no key', why: 'no_key', about: 'Groq' });
});

test('nothing is kept of a chat that is over', () => {
  leaveChat('a', { busy: false, items: [{ kind: 'user', text: 'hi' }, { kind: 'assistant', text: 'Hello', streaming: false }] }, listen);
  expect(heard.size).toBe(0);
});

import { expect, test } from 'bun:test';
import type { TranscriptItem } from '@/shared/kernel/transcript';
import { turnEnds } from './TurnEnd';

const user = (text: string): TranscriptItem => ({ kind: 'user', text });
const said = (text: string): TranscriptItem => ({ kind: 'assistant', text, streaming: false });
const tool: TranscriptItem = { kind: 'tool', name: 'terminal', done: true };
const failed: TranscriptItem = { kind: 'error', message: 'out of credit' };

test('each turn that is over ends once, after its last answer or its error', () => {
  const items = [user('a'), said('let me look'), tool, said('done'), user('b'), failed];
  expect([...turnEnds(items, false)]).toEqual([
    [3, { asked: 'a', answer: 'done' }],
    [5, { asked: 'b' }],
  ]);
});

test('the turn still running has no end, and neither has a message without an answer', () => {
  expect([...turnEnds([user('a'), said('one'), user('b'), said('tw')], true)]).toEqual([[1, { asked: 'a', answer: 'one' }]]);
  expect(turnEnds([user('a')], false).size).toBe(0);
});

test('words Regent said first can be copied', () => {
  expect([...turnEnds([said('Good morning')], false)]).toEqual([[0, { answer: 'Good morning' }]]);
});

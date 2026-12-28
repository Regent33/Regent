import { expect, test } from 'bun:test';
import type { TranscriptItem } from '@/shared/kernel/transcript';
import { type ToolWords, shownItems, toChatEvents } from './chatEvents';

const ev = (method: string, params: Record<string, unknown> = {}) => toChatEvents({ method, params });

test('the deacon events a creation shows become transcript events', () => {
  expect(ev('message.delta', { text: 'Hi' })).toEqual([{ type: 'delta', text: 'Hi' }]);
  expect(ev('message.complete', { reply: 'Done.' })).toEqual([{ type: 'reply', text: 'Done.' }]);
  expect(ev('tool.start', { tool: 'create_project' })).toEqual([{ type: 'tool-start', name: 'create_project' }]);
  expect(ev('tool.complete', { tool: 'create_project', is_error: true })).toEqual([
    { type: 'tool-end', name: 'create_project', isError: true },
  ]);
  expect(ev('approval.request', { tool: 'terminal', action: 'run it', reason: 'why' })).toEqual([
    { type: 'approval', tool: 'terminal', action: 'run it', reason: 'why' },
  ]);
  expect(ev('turn.complete', { error: 'boom' })).toEqual([{ type: 'ended', error: 'boom' }]);
  expect(ev('turn.complete')).toEqual([{ type: 'ended', error: undefined }]);
  expect(ev('turn.interrupted')).toEqual([{ type: 'ended', error: undefined }]);
  expect(ev('deacon.exited')).toEqual([{ type: 'failed', message: 'Regent’s engine stopped.' }]);
});

test('what a creation does not show is left out', () => {
  expect(ev('message.delta', { text: 5 })).toEqual([]);
  expect(ev('tool.start', {})).toEqual([]);
  expect(ev('model.changed', { model: 'x' })).toEqual([]);
});

test('a structured question is passed on as one', () => {
  const questionnaire = { questions: [] };
  expect(ev('question.request', { questionnaire })).toEqual([{ type: 'question', questionnaire }]);
  expect(ev('question.request', { questionnaire: 'no' })).toEqual([]);
});

const words: ToolWords = {
  saving: 'Updating the project…',
  saved: 'Updated the project',
  failed: 'Could not update the project',
  working: 'Working…',
};

test('the thread words the project tool, shows a running step, and drops finished steps', () => {
  const items: TranscriptItem[] = [
    { kind: 'user', text: 'A title card' },
    { kind: 'tool', name: 'load_tools', done: true },
    { kind: 'tool', name: 'create_project', done: true, isError: true },
    { kind: 'tool', name: 'create_project', done: true },
    { kind: 'assistant', text: 'Made it.', streaming: false },
    { kind: 'tool', name: 'create_project', done: false },
    { kind: 'tool', name: 'read_file', done: false },
  ];
  expect(shownItems(items, words)).toEqual([
    { kind: 'user', text: 'A title card' },
    { kind: 'tool', name: 'Could not update the project', done: true, isError: true },
    { kind: 'tool', name: 'Updated the project', done: true },
    { kind: 'assistant', text: 'Made it.', streaming: false },
    { kind: 'tool', name: 'Updating the project…', done: false },
    { kind: 'tool', name: 'Working…', done: false },
  ]);
});
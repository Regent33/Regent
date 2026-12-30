import { expect, test } from 'bun:test';
import { handleChatControl } from './chatControl';

function fixture() {
  const calls: string[] = [];
  const controls = {
    busy: true, pending: true, fresh: () => calls.push('fresh'), stop: () => calls.push('stop'),
    respond: (approved: boolean) => calls.push(approved ? 'approve' : 'deny'),
    note: (message: string) => calls.push('note'),
  };
  return { calls, controls };
}

test('exact interactive commands bypass the busy prompt queue', () => {
  const { calls, controls } = fixture();
  for (const text of ['/stop', '/APPROVE', ' /deny ', '/new', '/clear']) {
    expect(handleChatControl(text, [], controls)).toBe(true);
  }
  expect(calls).toEqual(['stop', 'approve', 'deny', 'note', 'note']);
  controls.busy = false;
  for (const text of ['/new', '/clear']) handleChatControl(text, [], controls);
  expect(calls.slice(-2)).toEqual(['fresh', 'fresh']);
});

test('attachments, extra text or absent approval cannot authorize an action', () => {
  const { calls, controls } = fixture();
  handleChatControl('/approve this', [], controls);
  handleChatControl('/approve', [new File(['a'], 'a.txt')], controls);
  controls.pending = false;
  handleChatControl('/approve', [], controls);
  expect(handleChatControl('/btw what?', [], controls)).toBe(false);
  expect(handleChatControl('just chatting', [], controls)).toBe(false);
  expect(calls).toEqual(['note', 'note', 'note']);
});

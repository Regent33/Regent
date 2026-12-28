import { expect, test } from 'bun:test';
import { goalNote, workCommand } from './workCommands';

/** Runs one command against canned answers: what it showed, asked and sent. */
async function tried(text: string, answers: Record<string, unknown>, busy = false, sessionId: string | null = 's1') {
  const asked: unknown[] = [];
  const sent: string[] = [];
  const context = { busy, send: (t: string) => void sent.push(t), ...(sessionId ? { sessionId } : {}) };
  const shown = await workCommand(text, 0, context, async (method, params) => {
    asked.push([method, params]);
    if (answers[method] instanceof Error) throw answers[method];
    return answers[method];
  });
  return { shown, asked, sent };
}

test('other commands and ordinary messages pass', () => {
  const context = { busy: false, send: () => {} };
  for (const text of ['/goal tests pass', '/steering x', 'say /steer', '/btw hi']) {
    expect(workCommand(text, 0, context)).toBeUndefined();
  }
});

test('/steer reaches the running turn, and is an ordinary message when none runs', async () => {
  const heard = await tried('/steer the tests too', { 'session.steer': { heard: true } }, true);
  expect(heard.asked).toEqual([['session.steer', { session_id: 's1', text: 'the tests too' }]]);
  expect(heard.shown).toContain('the tests too');
  expect(heard.sent).toEqual([]);

  const late = await tried('/steer the tests too', { 'session.steer': { heard: false } }, true);
  expect([late.shown, late.sent]).toEqual(['', ['the tests too']]);
  const idle = await tried('/steer the tests too', {});
  expect([idle.asked, idle.sent]).toEqual([[], ['the tests too']]);
});

test('/subgoal adds to the running goal, and is never sent as a message', async () => {
  const added = await tried('/subgoal the docs too', { 'session.steer': { heard: true } }, true);
  expect(added.asked).toEqual([['session.steer', { session_id: 's1', text: 'the docs too', goal: true }]]);
  expect(added.shown).toContain('the docs too');
  const none = await tried('/subgoal the docs too', { 'session.steer': { heard: false } });
  expect([none.shown, none.sent]).toEqual(['No goal is running. Start one with /goal.', []]);
});

test('/rollback looks first and changes files only after yes', async () => {
  const answers = {
    'session.files': { changes: [{ path: 'a.ts', change: 'modified' }] },
    'session.rollback': { changes: [{ path: 'a.ts', change: 'modified' }] },
  };
  const look = await tried('/rollback', answers);
  expect(look.asked).toEqual([['session.files', { session_id: 's1' }]]);
  expect(look.shown).toContain('modified  a.ts');
  const yes = await tried('/rollback yes', answers);
  expect(yes.asked).toEqual([['session.rollback', { session_id: 's1' }]]);
  expect(yes.shown?.startsWith('Put back')).toBe(true);

  expect((await tried('/rollback everything', answers)).asked).toEqual([]);
  expect((await tried('/rollback yes', answers, true)).asked).toEqual([]);
  expect((await tried('/rollback', answers, false, null)).asked).toEqual([]);
  expect((await tried('/rollback', { 'session.files': { changes: [] } })).shown).toContain('no file changes');
});

test('/branch says where the copy is, and a refusal is shown', async () => {
  const done = await tried('/branch', { 'session.branch': { session_id: 's2', title: 'Plan (copy)' } });
  expect(done.shown).toContain('Plan (copy)');
  const refused = await tried('/branch', { 'session.branch': new Error('your own chats only') });
  expect(refused.shown).toBe('/branch: your own chats only');
});

test('a goal check reads as one line, and an unknown state as nothing', () => {
  const event = { turn: 2, of: 10, note: 'two fail' };
  expect(goalNote({ ...event, state: 'going_on' })).toEqual({ text: 'Round 2 of 10: not there yet. two fail', tone: 'ok' });
  expect(goalNote({ ...event, state: 'needs_you' })?.tone).toBe('warn');
  expect(goalNote({ ...event, state: 'later' })).toBeUndefined();
});

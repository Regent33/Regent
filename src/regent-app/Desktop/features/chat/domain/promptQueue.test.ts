import { expect, test } from 'bun:test';
import { afterTurn, bargeNotice, busySubmitAction } from '@/features/chat/domain/promptQueue';
import { emptyTranscript, reduceTranscript, type ChatEvent } from '@/shared/kernel/transcript';
import { t } from '@/shared/i18n/t';

// Reported: sending mid-turn sat in the queue instead of interrupting. Then
// (2026-12-30) a message stopped half an hour of work: now it can be chosen.
test('Enter does what was chosen, with Ctrl it does the other one', () => {
  expect(busySubmitAction(true, false, 'interrupt')).toBe('barge');
  expect(busySubmitAction(true, true, 'interrupt')).toBe('queue');
  expect(busySubmitAction(true, false, 'queue')).toBe('queue');
  expect(busySubmitAction(true, true, 'queue')).toBe('barge');
});

test('an idle chat just sends, modifier or not', () => {
  for (const mode of ['interrupt', 'queue'] as const) {
    expect(busySubmitAction(false, false, mode)).toBe('send');
    expect(busySubmitAction(false, true, mode)).toBe('send');
  }
});

// Asked for: more than one acknowledgement, so repeated barge-ins don't echo
// the same sentence back. Rotation, not randomness — two in a row never match.
test('the barge acknowledgement rotates and wraps', () => {
  const lines = t().chat.composer.interrupted;
  expect(lines.length).toBeGreaterThan(1);
  expect(bargeNotice(lines, 0)).toBe(lines[0]);
  expect(bargeNotice(lines, 1)).toBe(lines[1]);
  expect(bargeNotice(lines, lines.length)).toBe(lines[0]); // wraps
  expect(bargeNotice(lines, -1)).toBe(lines[lines.length - 1]); // never crashes
});

// The next message lifts the emergency stop, so one that left by itself would
// have set him going again.
test('what waits goes out after an answer, and never after a stop or an error', () => {
  const after = (...events: ChatEvent[]) =>
    afterTurn([{ type: 'submitted', text: 'go' } as ChatEvent, ...events].reduce(reduceTranscript, emptyTranscript).end);
  expect(after({ type: 'ended' })).toBe('send');
  expect(after({ type: 'ended', notice: 'Stopped.' })).toBe('back');
  expect(after({ type: 'ended', error: 'no key' })).toBe('back');
  expect(after({ type: 'failed', message: 'the engine is gone' })).toBe('back');
  expect(after({ type: 'ended', notice: 'Noted.', barge: true })).toBe('wait');
});

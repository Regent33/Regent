import { describe, expect, test } from 'bun:test';
import { pillView } from './pillView';

const base = { caption: '', heard: '', error: null };

describe('the Regent anywhere pill', () => {
  test('the bars mean only one thing: the mic is open', () => {
    expect(pillView({ ...base, phase: 'listening' }).live).toBe(true);
    expect(pillView({ ...base, phase: 'following', caption: 'Done.' }).live).toBe(true);
    for (const phase of ['typing', 'thinking', 'speaking', 'idle'] as const) {
      expect(pillView({ ...base, phase }).live).toBe(false);
    }
  });

  test('waiting for a follow-up and hearing one are labelled apart', () => {
    expect(pillView({ ...base, phase: 'following', caption: 'Done.' }).label).toBe('following');
    expect(pillView({ ...base, phase: 'listening' }).label).toBe('listening');
  });

  test('the answer stays up while Regent waits for the next question', () => {
    expect(pillView({ ...base, phase: 'following', caption: 'Click Layout.' }).body).toEqual({
      kind: 'caption',
      text: 'Click Layout.',
    });
  });

  test('a missed question is said in the body, still listening', () => {
    const view = pillView({ ...base, phase: 'following', caption: 'old', error: "Didn't catch that." });
    expect(view).toMatchObject({ label: 'following', live: true, body: { kind: 'error' } });
  });

  test('your question moves into the pill; the answer is captioned below it', () => {
    expect(pillView({ ...base, phase: 'thinking', heard: 'Where is Layout?' })).toMatchObject({
      heard: 'Where is Layout?',
      body: { kind: 'none' },
    });
    expect(pillView({ ...base, phase: 'speaking', heard: 'Where?', caption: 'Up top.' })).toMatchObject({
      heard: 'Where?',
      body: { kind: 'caption', text: 'Up top.' },
    });
    // Only the question's states name it; listening never shows a stale one.
    expect(pillView({ ...base, phase: 'listening', heard: 'Where?' }).heard).toBeNull();
  });

  test('a problem with nothing running is labelled as one', () => {
    expect(pillView({ ...base, phase: 'idle', error: 'No microphone.' })).toMatchObject({
      label: 'problem',
      body: { kind: 'error', text: 'No microphone.' },
    });
  });
});

test('the first hold asks before the mic opens', () => {
  const v = pillView({ phase: 'consent', caption: '', heard: '', error: null });
  expect(v).toEqual({ label: 'problem', heard: null, live: false, body: { kind: 'consent' } });
});

test('a question Regent waits on outranks its words', () => {
  const card = { id: 'approve-1', questions: [{ id: 'allow', prompt: 'Allow it?', kind: 'confirm' as const }] };
  const v = pillView({ phase: 'speaking', caption: 'Opening it now', heard: '', error: null, question: card });
  expect(v.body).toEqual({ kind: 'ask', questionnaire: card });
});

import { expect, test } from 'bun:test';
import { changeDraft, completeRemoval, completeSave, currentDraft, EMPTY_AGENT, normalizeAgent } from './agentEditor';

const original = { ...EMPTY_AGENT, name: 'planner', description: 'old' };
const updated = { ...original, description: 'updated elsewhere' };

test('an untouched editor follows external updates and deletions', () => {
  const editor = { original, draft: original };
  expect(currentDraft(editor, [updated])).toEqual({ draft: updated, conflict: false });
  expect(currentDraft(editor, [])).toEqual({ draft: null, conflict: false });
});

test('unsaved edits survive refresh, and a concurrent update or deletion blocks stale saves', () => {
  const draft = { ...original, description: 'my typing' };
  const editor = { original, draft };
  expect(currentDraft(editor, [original])).toEqual({ draft, conflict: false });
  expect(currentDraft(editor, [updated])).toEqual({ draft, conflict: true });
  expect(currentDraft(editor, [])).toEqual({ draft, conflict: true });
});

test('new drafts and null model/tool fields remain editable', () => {
  const draft = { ...EMPTY_AGENT, name: 'new' };
  expect(currentDraft({ original: null, draft }, [original])).toEqual({ draft, conflict: false });
  expect(normalizeAgent({ ...original, model: null, tools: null })).toEqual(original);
});

test('typing after an external update cannot erase the conflict', () => {
  const editor = changeDraft({ original, draft: original }, [original], { description: 'my typing' });
  const next = changeDraft(editor, [updated], { system_prompt: 'more typing' });
  expect(next.original).toEqual(original);
  expect(currentDraft(next, [updated]).conflict).toBe(true);
});

test('the first edit after a clean refresh starts from the latest stored version', () => {
  const next = changeDraft({ original, draft: original }, [updated], { system_prompt: 'my prompt' });
  expect(next.original).toEqual(updated);
  expect(next.draft?.description).toBe(updated.description);
  expect(currentDraft(next, [updated]).conflict).toBe(false);
});

test('save completion preserves newer typing and the selection of another agent', () => {
  const draft = { ...original, description: 'typed while saving' };
  const next = completeSave({ original, draft }, updated);
  expect(next.original).toEqual(updated);
  expect(next.draft).toEqual(draft);
  expect(currentDraft(next, [updated]).conflict).toBe(false);
  const other = { ...original, name: 'other' };
  const otherEditor = { original: other, draft: other };
  expect(completeSave(otherEditor, updated)).toBe(otherEditor);
});

test('delete completion clears only the agent that was deleted', () => {
  const editor = { original, draft: original };
  expect(completeRemoval(editor, original.name)).toEqual({ original: null, draft: null });
  expect(completeRemoval(editor, 'other')).toBe(editor);
});

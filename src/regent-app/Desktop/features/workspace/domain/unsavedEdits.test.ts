import { expect, test } from 'bun:test';
import { deskOf, leave, type OpenFile, UnsavedEdits } from './unsavedEdits';

const file = (path: string): OpenFile => ({ path, text: 'as read', rev: 'r1' });

test('edits wait while another file is open, and come back once', () => {
  const unsaved = new UnsavedEdits();
  const edited = { file: file('a.ts'), draft: 'changed' };
  unsaved.keep(edited);
  expect(unsaved.take('b.ts')).toBeUndefined();
  expect(unsaved.take('a.ts')).toEqual(edited);
  // Saved from here on: the old edits must not come back over it.
  expect(unsaved.take('a.ts')).toBeUndefined();
});

test('the editor closes with edits, and opens again with them', () => {
  const edited = { file: file('a.ts'), draft: 'changed' };
  leave(deskOf('chat', 'D:/one'), edited);
  leave(deskOf('chat', 'D:/one'), undefined); // closed again before the file was back
  expect(deskOf('chat', 'D:/two').open).toBeUndefined(); // another folder, another a.ts
  const desk = deskOf('chat', 'D:/one');
  expect(desk.open).toBe('a.ts');
  expect(desk.edits.take('a.ts')).toEqual(edited);
});

test('a file without edits, or none at all, is read again', () => {
  const unsaved = new UnsavedEdits();
  unsaved.keep(undefined);
  unsaved.keep({ file: file('a.ts'), draft: 'as read' });
  expect(unsaved.take('a.ts')).toBeUndefined();
});

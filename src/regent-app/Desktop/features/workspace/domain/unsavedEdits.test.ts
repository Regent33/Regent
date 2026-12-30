import { expect, test } from 'bun:test';
import { deskOf, leave, type OpenFile, opened, UnsavedEdits, unsavedFiles, written } from './unsavedEdits';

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

// Every file with Windows line ends opened as "Not saved", and Save then
// changed each of its lines (blind test, 2026-12-30).
test('a file keeps the line ends it has', () => {
  const windows = opened('a.md', 'one\r\ntwo\r\n', 'r1');
  expect(windows.text).toBe('one\ntwo\n');
  expect(written(windows, 'one\ntwo\nthree\n')).toBe('one\r\ntwo\r\nthree\r\n');
  const unix = opened('b.md', 'one\ntwo\n', 'r1');
  expect(unix).toEqual({ path: 'b.md', text: 'one\ntwo\n', rev: 'r1' });
  expect(written(unix, 'one\n')).toBe('one\n');
});

test('what would be gone when Regent closes is known, also while it is on the screen', () => {
  const desk = deskOf('closing', 'D:/one');
  let draft = 'as read';
  desk.shown = () => ({ file: file('open.ts'), draft });
  const here = () => unsavedFiles().filter((path) => /open|other/.test(path));
  expect(here()).toEqual([]);
  draft = 'changed';
  desk.edits.keep({ file: file('other.ts'), draft: 'changed' });
  expect(here()).toEqual(['other.ts', 'open.ts']);
  leave(desk, desk.shown());
  expect(here()).toEqual(['other.ts', 'open.ts']);
});

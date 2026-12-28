import { expect, test } from 'bun:test';
import { type Press, type Switcher, press } from './switcherPress';

const down = (name: string, held: Partial<Press> = {}): Press => ({
  type: 'keydown', key: name, ctrlKey: false, shiftKey: false, altKey: false, metaKey: false, ...held,
});
const ctrl = (name: string, held: Partial<Press> = {}) => down(name, { ctrlKey: true, ...held });
const letGo = { ...down('Control'), type: 'keyup' };
const at = (n: number, extra: Partial<Switcher> = {}): Switcher => ({ query: '', at: n, typing: false, ...extra });

test('Ctrl+Tab opens on the chat before this one, Ctrl+Shift+Tab on the last', () => {
  expect(press(undefined, ctrl('Tab'), 5, 1)).toEqual(at(1));
  expect(press(undefined, ctrl('Tab', { shiftKey: true }), 5, 1)).toEqual(at(4));
  expect(press(undefined, ctrl('Tab'), 1, 1)).toEqual(at(0)); // this chat is the only one
});

test('nothing else opens it: Tab alone, or the Ctrl+Alt of Regent anywhere', () => {
  expect(press(undefined, down('Tab'), 5, 1)).toBeUndefined();
  expect(press(undefined, ctrl('Tab', { altKey: true }), 5, 1)).toBeUndefined();
  expect(press(undefined, letGo, 5, 1)).toBeUndefined();
});

test('Tab, Shift+Tab and the arrows move, going round at both ends', () => {
  expect(press(at(4), ctrl('Tab'), 5, 1)).toEqual(at(0));
  expect(press(at(0), ctrl('Tab', { shiftKey: true }), 5, 1)).toEqual(at(4));
  expect(press(at(1), ctrl('ArrowDown'), 5, 1)).toEqual(at(2));
  expect(press(at(1), ctrl('ArrowUp'), 5, 1)).toEqual(at(0));
});

test('letting go of Ctrl opens the chat, Esc does not', () => {
  expect(press(at(2), letGo, 5, 1)).toBe('open');
  expect(press(at(2), ctrl('Escape'), 5, 1)).toBe('cancel');
});

test('once something is typed Ctrl can be let go, and Enter opens', () => {
  const typed = press(at(2), ctrl('k'), 5, 1);
  expect(typed).toEqual(at(0, { query: 'k', typing: true }));
  expect(press(typed as Switcher, letGo, 5, 1)).toBeUndefined();
  expect(press(typed as Switcher, down('y'), 5, 1)).toBeUndefined(); // the field takes it
  expect(press(typed as Switcher, down('Enter'), 5, 1)).toBe('open');
  expect(press(at(0, { query: 'ky', typing: true }), ctrl('Backspace'), 5, 1)).toEqual(at(0, { query: 'k', typing: true }));
});

test('Enter with nothing in the list opens nothing', () => {
  expect(press(at(0, { query: 'zzz', typing: true }), down('Enter'), 0, 1)).toBe('cancel');
});

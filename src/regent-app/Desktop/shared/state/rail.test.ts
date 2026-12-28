import { expect, test } from 'bun:test';
import { chatsBesideFiles, panelsNow, railInFull, railOnCall, showChats, toggleRail } from './rail';

test('a call folds the menu, and after it the menu is as it was', () => {
  expect(panelsNow().rail).toBe(true);
  railOnCall(true);
  expect(panelsNow().rail).toBe(false);
  toggleRail(); // opened during the call
  expect(panelsNow().rail).toBe(true);
  toggleRail();
  railOnCall();
  expect(panelsNow().rail).toBe(true);
});

test('a menu folded by hand stays folded through a call', () => {
  toggleRail();
  railOnCall(false);
  expect(panelsNow().rail).toBe(false);
  railOnCall();
  expect(panelsNow().rail).toBe(false);
  toggleRail();
});

test('full screen folds the menu, and after it the menu is as it was', () => {
  railInFull(true);
  expect(panelsNow().rail).toBe(false);
  toggleRail(); // opened in full screen
  expect(panelsNow().rail).toBe(true);
  railOnCall(true); // a call begins there: it stays how you put it
  railInFull(false);
  expect(panelsNow().rail).toBe(false);
  railOnCall();
  expect(panelsNow().rail).toBe(true);
});

test('files in a small window fold the Chats panel, and after them it is as it was', () => {
  chatsBesideFiles(true);
  expect(panelsNow().chats).toBe(false);
  showChats(true); // opened beside the files
  expect(panelsNow().chats).toBe(true);
  showChats(false);
  chatsBesideFiles(false);
  expect(panelsNow().chats).toBe(true);
});

test('the Chats panel folds on its own', () => {
  showChats(false);
  expect(panelsNow()).toEqual({ rail: true, chats: false });
  showChats(true);
  expect(panelsNow().chats).toBe(true);
});

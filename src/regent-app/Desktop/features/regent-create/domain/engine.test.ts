import { expect, test } from 'bun:test';
import { failure } from '@/shared/kernel/result';
import { classifyFailure, isEngineTooOld } from './engine';

test('an engine without create.* answers method not found, and that is told apart', () => {
  // The Tauri bridge hands back the JSON-RPC error: code in the cause, text in the message.
  const real = failure('rpc', 'method not found: create.list', { code: -32601, message: 'method not found: create.list' });
  expect(isEngineTooOld(real)).toBe(true);
  expect(isEngineTooOld(failure('rpc', 'whatever', { code: -32601 }))).toBe(true);
  // Words alone are enough when no code travels with them, in any case and wording.
  expect(isEngineTooOld(failure('rpc', 'Method not found'))).toBe(true);
  expect(isEngineTooOld(failure('rpc', 'unknown method create.get'))).toBe(true);
  expect(isEngineTooOld(failure('ipc', 'deacon_request create.list: method not found: create.list'))).toBe(true);
});

test('other failures are not blamed on an old engine', () => {
  expect(isEngineTooOld(failure('rpc', 'no such project: pitch', { code: -32000 }))).toBe(false);
  expect(isEngineTooOld(failure('ipc', 'the pipe is closed'))).toBe(false);
  expect(isEngineTooOld(failure('no-shell', 'not running inside the desktop shell'))).toBe(false);
  expect(isEngineTooOld(failure('shape', 'the agent sent an unreadable project'))).toBe(false);
});

test('a failure becomes the problem the page shows', () => {
  expect(classifyFailure(failure('rpc', 'method not found: create.get', { code: -32601 }))).toEqual({ kind: 'outdated' });
  expect(classifyFailure(failure('rpc', 'no such project: x', { code: -32000 }))).toEqual({
    kind: 'failed',
    message: 'no such project: x',
  });
});

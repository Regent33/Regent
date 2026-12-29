import { expect, test } from 'bun:test';
import { keepErrors } from './errorLog';

test('an error of the App goes to the log, and one that repeats stops', () => {
  const sent: string[] = [];
  const on: Record<string, (e: unknown) => void> = {};
  const page = { addEventListener: (name: string, cb: (e: unknown) => void) => { on[name] = cb; } };
  keepErrors(page as never, async (method, { message }) => sent.push(`${method}: ${message}`));
  on.error!({ message: 'x is undefined', filename: 'http://tauri.localhost/assets/Board-1.js', lineno: 7 });
  on.unhandledrejection!({ reason: new TypeError('no') });
  expect(sent).toEqual(['logs.note: x is undefined (Board-1.js:7)', 'logs.note: TypeError: no']);
  for (let i = 0; i < 50; i++) on.error!({ message: 'again', filename: '', lineno: 0 });
  expect(sent).toHaveLength(20);
});

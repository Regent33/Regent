import { expect, test } from 'bun:test';
import { callerWords } from './verifyInterruption';

test('an echo of a reply or a short filler cannot be sent as a new turn', () => {
  const spoken = { reply: 'Here is the full answer', filler: 'One moment' };
  expect(callerWords('the full answer', spoken)).toBeUndefined();
  expect(callerWords('One moment.', spoken)).toBeUndefined();
  expect(callerWords('stop', spoken)).toBe('stop');
  expect(callerWords('please show my file', spoken)).toBe('please show my file');
  expect(callerWords('', spoken)).toBeUndefined();
});

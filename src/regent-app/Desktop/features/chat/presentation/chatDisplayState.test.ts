import { expect, test } from 'bun:test';
import { chatBusy } from '@/features/chat/presentation/chatDisplayState';

test('persistent turn activity keeps chat busy after local state remounts', () => {
  expect(chatBusy(false, 'running')).toBe(true);
  expect(chatBusy(true, 'idle')).toBe(true);
  expect(chatBusy(false, 'done')).toBe(false);
});

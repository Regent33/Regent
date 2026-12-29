import { expect, test } from 'bun:test';
import type { ChatEvent } from '@/shared/kernel/transcript';
import { createStagingEnd } from './stagingEnd';

function rig(names: string[]) {
  const events: ChatEvent[] = [];
  return { events, end: createStagingEnd(names, (e) => events.push(e)) };
}

test('ends the staging of exactly the names it was made for, once', () => {
  const { events, end } = rig(['a.png']);
  end();
  end(['/h/attachments/s1/a.png']);
  expect(events).toEqual([{ type: 'staged', names: ['a.png'] }]);
});

test('carries the staged paths when the upload worked', () => {
  const { events, end } = rig(['a.png']);
  end(['/h/attachments/s1/a.png']);
  expect(events).toEqual([{ type: 'staged', names: ['a.png'], paths: ['/h/attachments/s1/a.png'] }]);
});

test('a message with no attachments has no staging to end', () => {
  const { events, end } = rig([]);
  end();
  expect(events).toEqual([]);
});

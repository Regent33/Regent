import { expect, test } from 'bun:test';
import { holdEverywhereMic, watchEverywhereMic } from './micHandoff';

const delay = (ms: number) => new Promise((resolve) => setTimeout(resolve, ms));

test('Butler yields during an existing popup and resumes on release', async () => {
  const release = holdEverywhereMic();
  const events: boolean[] = [];
  const stop = watchEverywhereMic((held) => events.push(held));
  try {
    await delay(40);
    expect(events).toEqual([true]);
    release();
    await delay(40);
    expect(events).toEqual([true, false]);
  } finally {
    release();
    stop();
  }
});

test('new holds interrupt once and unmounted Butler stops observing', async () => {
  const events: boolean[] = [];
  const stop = watchEverywhereMic((held) => events.push(held));
  const release = holdEverywhereMic();
  try {
    await delay(40);
    stop();
    release();
    await delay(40);
    expect(events).toEqual([true]);
  } finally {
    release();
    stop();
  }
});

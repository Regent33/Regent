import { expect, test } from 'bun:test';
import { noteOpenMic, watchOpenMics } from './openMics';

test('a mic counts as open until it is stopped, and says so as it opens', async () => {
  let opened = 0;
  const mics = watchOpenMics(() => { opened += 1; });
  const track = { readyState: 'live' };
  try {
    expect(await mics.any()).toBe(false);
    noteOpenMic({ getTracks: () => [track] } as unknown as MediaStream);
    await new Promise((resolve) => setTimeout(resolve, 40));
    expect(opened).toBe(1);
    expect(await mics.any()).toBe(true);
    track.readyState = 'ended';
    expect(await mics.any()).toBe(false);
  } finally {
    mics.stop();
  }
});

// The just-sent message echoes once its pictures have local previews (so its
// first render shows them), but never waits long on a slow decode, and two
// submits always echo in the order they were made.
import { afterEach, beforeEach, expect, test } from 'bun:test';
import { localPreview } from '@/shared/state/localPreviews';
import { installFakeDecoder, png } from '@/shared/state/localPreviews.testkit';
import { echoAfterPreviews } from './echoAfterPreviews';

let kit: ReturnType<typeof installFakeDecoder>;
beforeEach(() => {
  kit = installFakeDecoder();
});
afterEach(() => kit.restore());

test('the preview is remembered BEFORE the echo is dispatched', async () => {
  let seen: unknown = 'not echoed';
  await echoAfterPreviews(Promise.resolve(), [png('shot.png')], () => {
    seen = localPreview('shot.png');
  });
  expect(seen).toEqual({ url: 'blob:test/0', width: 1920, height: 1080 });
});

test('a decode that never settles still echoes once the wait runs out', async () => {
  kit.stall = true;
  const started = performance.now();
  let echoed = false;
  await echoAfterPreviews(Promise.resolve(), [png('huge.png')], () => {
    echoed = true;
  }, 20);
  expect(echoed).toBe(true);
  expect(performance.now() - started).toBeLessThan(1000);
});

test('echoes keep submit order when only the first one has to wait', async () => {
  kit.stall = true;
  const order: string[] = [];
  const first = echoAfterPreviews(Promise.resolve(), [png('big.png')], () => order.push('first'), 30);
  const second = echoAfterPreviews(first, [], () => order.push('second'), 30);
  await second;
  expect(order).toEqual(['first', 'second']);
});

test('an echo that throws does not poison the chain for the next submit', async () => {
  const order: string[] = [];
  const first = echoAfterPreviews(Promise.resolve(), [], () => {
    throw new Error('dispatch blew up');
  });
  const second = echoAfterPreviews(first, [], () => order.push('second'));
  await second;
  expect(order).toEqual(['second']);
});

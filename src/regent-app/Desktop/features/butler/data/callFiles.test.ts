import { afterEach, beforeEach, expect, test } from 'bun:test';
import { addCallFiles, filesSent, filesTaken, forgetCallFiles, removeCallFile, waitingFiles } from './callFiles';
import { fetchCallToken } from './speechClient';

// The voice server has shown that it is Regent's own.
beforeEach(async () => { await fetchCallToken(async () => 'proven'); });

const real = globalThis.fetch;
let posts: string[];
let status: number;
beforeEach(() => {
  posts = [];
  status = 200;
  globalThis.fetch = (async (url: string, init: RequestInit) => {
    const { pathname, searchParams } = new URL(url);
    posts.push(`${pathname} ${searchParams.get('name')?.slice(-7)} ${(init.body as File | undefined)?.size ?? 0}`);
    return new Response(JSON.stringify(status === 200 ? { ok: true } : { error: 'No call is running.' }), { status });
  }) as typeof fetch;
});
afterEach(() => {
  globalThis.fetch = real;
  forgetCallFiles();
});
const file = (name: string, bytes = 'abc') => new File([bytes], name, { type: 'text/plain' });

test('a file goes to the call at once, and waits until a turn takes it', async () => {
  addCallFiles([file('one.txt'), file('two.txt')]);
  await filesSent();
  expect(posts).toEqual(['/call/file one.txt 3', '/call/file two.txt 3']);
  const names = waitingFiles().files.map((f) => f.name);
  expect(new Set(names).size).toBe(2);
  // Nothing to put on the page: neither is a picture.
  expect(filesTaken([names[0]])).toEqual([]);
  expect(waitingFiles().files.map((f) => f.name)).toEqual([names[1]]);
  expect(filesTaken(undefined)).toEqual([]);
});

test('one taken back is taken back at the call too', async () => {
  addCallFiles([file('one.txt')]);
  removeCallFile(waitingFiles().files[0].name);
  expect(waitingFiles().files).toEqual([]);
  await filesSent();
  await new Promise((r) => setTimeout(r, 5));
  expect(posts).toEqual(['/call/file one.txt 3', '/call/file/remove one.txt 0']);
});

test('one that could not be handed over says why and does not wait', async () => {
  status = 503;
  addCallFiles([file('one.txt')]);
  await filesSent();
  expect(waitingFiles()).toEqual({ files: [], problem: 'No call is running.' });
});

test('one over the limit is refused, the others go', async () => {
  const big = file('big.png');
  Object.defineProperty(big, 'size', { value: 21 * 1024 * 1024 });
  addCallFiles([big, file('one.txt')]);
  expect(waitingFiles().files).toHaveLength(1);
  expect(waitingFiles().problem).toContain('20 MB');
});

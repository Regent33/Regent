import { afterAll, expect, test } from 'bun:test';

// A pretend engine and browser storage, before the store reads either.
const kept = new Map<string, Record<string, unknown>>();
const nobody = { error: { code: -32602, message: 'there is no profile of that name' } };
const people = ['profile/default', 'profile/coach', 'agent/rev', 'agent/drafter'];
let broken = false;
const asked: string[] = [];

function engine(method: string, p: Record<string, unknown>) {
  asked.push(method);
  if (method === 'picture.list') {
    return { result: [...kept].map(([key, picture]) => ({ owner: key.split('/')[0], name: key.split('/')[1], picture })) };
  }
  const key = `${p.owner}/${p.name}`;
  if (broken) return { error: { code: -32000, message: 'the disk is full' } };
  if (!people.includes(key)) return nobody;
  if (p.remove === true) kept.delete(key);
  else kept.set(key, (p.look as Record<string, unknown>) ?? { photo: `data:image/jpeg;base64,${String(p.photo)}` });
  return { result: { ok: true } };
}

const drawing = Array.from({ length: 14 }, () => '######........');
const worn = { shape: 'drawn:a1', color: 'sky', face: 'eyes' };
const teapot = { shape: 'teapot', color: 'pink', face: 'wink' };
const files: Record<string, string> = {
  'regent.agentLooks': JSON.stringify({ rev: worn, coach: teapot, gone: teapot }),
  'regent.agentDrawings': JSON.stringify({ 'drawn:a1': drawing }),
};
const global = globalThis as unknown as { window?: unknown };
const before = global.window;
global.window = {
  localStorage: { getItem: (k: string) => files[k] ?? null, setItem: (k: string, v: string) => void (files[k] = v) },
  __TAURI_INTERNALS__: { invoke: async (_: string, a: { method: string; params: Record<string, unknown> }) => engine(a.method, a.params) },
};
afterAll(() => void (global.window = before));
const looks = await import('./agentLooks');

test('looks an older App kept here move to the engine once, with their drawing', async () => {
  // First a bad moment: nothing may be forgotten.
  broken = true;
  await looks.loadPictures();
  expect(kept.size).toBe(0);
  expect(Object.keys(JSON.parse(files['regent.agentLooks']))).toEqual(['rev', 'coach', 'gone']);
  broken = false;
  await looks.loadPictures();
  expect([...kept]).toEqual([['agent/rev', { ...worn, drawing }], ['profile/coach', teapot]]);
  expect(files['regent.agentLooks']).toBe('{}');
  // Done: from now on it only reads.
  asked.length = 0;
  await looks.loadPictures();
  expect(asked).toEqual(['picture.list']);
});

test('what the engine keeps is read back, and nonsense is not', () => {
  const read = looks.readPictures([
    { owner: 'profile', name: 'default', picture: { photo: 'data:image/png;base64,AAAA' } },
    { owner: 'agent', name: '__proto__', picture: { ...worn, drawing } },
    { owner: 'pet', name: 'rex', picture: teapot },
    { owner: 'profile', name: 'coach', picture: { shape: 'nope' } },
    'x',
  ]);
  expect(Object.keys(read.pictures)).toEqual(['profile/default', 'agent/__proto__']);
  expect(read.drawings['drawn:a1']).toEqual(drawing);
  expect(Object.keys(looks.readPictures(undefined).pictures)).toEqual([]);
});

test('a photo goes as its bytes, is taken away again, and a refusal is told', async () => {
  expect(await looks.setPicture('profile', 'default', { photo: 'data:image/webp;base64,QUJD' })).toBeUndefined();
  expect(kept.get('profile/default')).toEqual({ photo: 'data:image/jpeg;base64,QUJD' });
  expect(await looks.setPicture('profile', 'default', null)).toBeUndefined();
  expect(kept.has('profile/default')).toBe(false);
  expect(await looks.setPicture('profile', 'nobody', null)).toContain('no profile');
});

test('a drawing deleted here is taken from whoever wears it', async () => {
  await looks.setPicture('agent', 'drafter', worn as never);
  expect(kept.get('agent/drafter')).toEqual({ ...worn, drawing });
  await looks.deleteDrawing('drawn:a1');
  expect(kept.has('agent/drafter')).toBe(false);
  expect(files['regent.agentDrawings']).toBe('{}');
});

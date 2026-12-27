import { afterEach, expect, test } from 'bun:test';
import tauri from '@/src-tauri/tauri.conf.json';
import { fileUrl, readStart } from './artifactFile';

const real = globalThis.fetch;
afterEach(() => {
  globalThis.fetch = real;
});

/** Answers as the shell does: at most `piece` bytes at once. */
function serve(file: Uint8Array, piece: number): string[] {
  const asked: string[] = [];
  globalThis.fetch = (async (url: string) => {
    const [, from, to] = /part=(\d+)-(\d+)$/.exec(url)!;
    asked.push(`${from}-${to}`);
    if (Number(from) >= file.length) return new Response(null, { status: 416 });
    const part = file.slice(Number(from), Math.min(Number(to) + 1, Number(from) + piece));
    return new Response(part, {
      status: 206,
      headers: { 'content-range': `bytes ${from}-${Number(from) + part.length - 1}/${file.length}` },
    });
  }) as typeof fetch;
  return asked;
}

test('a name is an address on every system, whatever signs it has', () => {
  expect(fileUrl('chat/pitch/my deck é#1?.pptx', true)).toBe('http://regent-artifact.localhost/chat/pitch/my%20deck%20%C3%A9%231%3F.pptx');
  expect(fileUrl('a.pdf', false)).toBe('regent-artifact://localhost/a.pdf');
  expect(fileUrl('notes/', true)).toBe('http://regent-artifact.localhost/notes/');
});

test('a file is read piece by piece, and never past the limit', async () => {
  const file = Uint8Array.from({ length: 1000 }, (_, i) => i % 251);
  const asked = serve(file, 300);
  expect(await readStart('a.bin', 5000)).toEqual({ bytes: file, total: 1000 });
  expect(asked.length).toBe(4);
  const { bytes, total } = await readStart('a.bin', 450);
  expect([bytes.length, total]).toEqual([450, 1000]);
  serve(new Uint8Array(), 300);
  expect(await readStart('empty', 5000)).toEqual({ bytes: new Uint8Array(), total: 0 });
});

test('what the shell refuses is an error', async () => {
  globalThis.fetch = (async () => new Response('not allowed', { status: 403 })) as unknown as typeof fetch;
  expect(await readStart('../x', 10).catch(String)).toBe('Error: not allowed');
});

test("the window's rule lets the App read and show these files, and never run or frame one", () => {
  const rules = Object.fromEntries(tauri.app.security.csp.split('; ').map((rule) => [rule.split(' ')[0]!, rule]));
  for (const name of ['img-src', 'media-src', 'connect-src'])
    expect(rules[name]).toContain('regent-artifact: http://regent-artifact.localhost');
  for (const name of ['default-src', 'script-src', 'style-src', 'worker-src', 'frame-src', 'font-src'])
    expect(rules[name]).not.toContain('regent-artifact');
  expect(rules['script-src']).toBe("script-src 'self'");
});

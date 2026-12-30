import { expect, test } from 'bun:test';
import { en } from './en';
import { closest, LOADERS } from './languages';

const KNOWN = ['en', 'fil', 'es', 'zh', 'zh-Hant'];

test('the language of this computer is found, whatever its country', () => {
  expect(closest(['es-MX'], KNOWN)).toBe('es');
  expect(closest(['tl-PH'], KNOWN)).toBe('fil');
  expect(closest(['fil-PH', 'en-PH'], KNOWN)).toBe('fil');
  expect(closest(['zh-CN'], KNOWN)).toBe('zh');
  expect(closest(['zh-Hant-TW'], KNOWN)).toBe('zh-Hant');
  expect(closest(['zh-HK'], KNOWN)).toBe('zh-Hant');
  // One it doesn't speak: the next one asked for, then English.
  expect(closest(['sw-KE', 'es-ES'], KNOWN)).toBe('es');
  expect(closest(['sw-KE'], KNOWN)).toBe('en');
  expect(closest(['filx'], KNOWN)).toBe('en');
});

type Tree = { readonly [name: string]: unknown };
type Teller = (...args: unknown[]) => string;
/** Most take numbers or don't mind them; some need words, one a list of them. */
function told(tell: Teller, n: number): string {
  for (const args of [[n, n + 100, n + 200, n + 300], [`a/${n}`, `b_${n}`, `c${n}`], [[`d${n}`]]]) {
    try {
      return tell(...args);
    } catch {
      // The next kind.
    }
  }
  throw new Error(`nothing fits ${tell}`);
}
/** Every text by its path, with made-up arguments for those that take some. */
function texts(tree: Tree, at = ''): Map<string, string> {
  const all = new Map<string, string>();
  for (const [name, value] of Object.entries(tree)) {
    const path = `${at}${name}`;
    if (typeof value === 'string') all.set(path, value);
    else if (typeof value === 'function') {
      for (const n of [1, 7]) all.set(`${path}(${n})`, told(value as Teller, n));
    } else for (const [p, text] of texts(value as Tree, `${path}.`)) all.set(p, text);
  }
  return all;
}
/** What code fills in later, and names that stay as they are. */
const fixed = (text: string) => [...text.matchAll(/\{\w+\}|https?:\/\/\S+|\b[A-Z][A-Z0-9]*_[A-Z0-9_]+\b/g)].map((m) => m[0]).sort();
/** Real words: no placeholders, addresses or numbers. */
const wordCount = (text: string) => text.replace(/\{\w+\}|\w+:\/\/\S+/g, '').match(/\p{L}{2,}/gu)?.length ?? 0;

for (const [id, load] of Object.entries(LOADERS)) {
  test(`${id}: every text fits its English one, and nearly all are there`, async () => {
    const [ours, theirs] = [texts(en), texts((await load()).words)];
    const wrong: string[] = [];
    for (const [path, told] of theirs) {
      const text = ours.get(path);
      if (text === undefined) wrong.push(`${path}: there is no such text`);
      else if ((told.trim() === '') !== (text.trim() === '')) wrong.push(`${path}: empty`);
      else if (JSON.stringify(fixed(told)) !== JSON.stringify(fixed(text))) wrong.push(`${path}: ${fixed(text)} became ${fixed(told)}`);
      else if (/[—–]/.test(told)) wrong.push(`${path}: a dash`);
      else if (told === text && wordCount(text) > 3) wrong.push(`${path}: still English`);
    }
    expect(wrong).toEqual([]);
    const missing = [...ours.keys()].filter((path) => !theirs.has(path));
    if (missing.length > 0) console.log(`${id}: ${missing.length} texts in English, e.g. ${missing.slice(0, 5).join(', ')}`);
    expect(missing.length / ours.size).toBeLessThan(0.05);
  });
}

test('the steps for Telegram name the switch as the page does', async () => {
  for (const [code, load] of [['en', async () => ({ words: en })] as const, ...Object.entries(LOADERS)]) {
    const { messaging } = (await load()).words as typeof en;
    expect([code, messaging.telegram.join(' ').includes(messaging.gateway.title)]).toEqual([code, true]);
  }
});

// A saved page is drawn without anything that acts, loads or leads away. How a
// browser reads markup is what matters, so each trick runs in a real one: the
// frame the App would draw is opened and looked into.
import { afterAll, beforeAll, describe, expect, test } from 'bun:test';
import { spawnSync } from 'node:child_process';
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';

const CHROME = [
  process.env.REGENT_CHROMIUM_PATH ?? '',
  'C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe',
  '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome',
  '/usr/bin/google-chrome',
  '/usr/bin/chromium',
].find((exe) => exe !== '' && existsSync(exe));

const BAD = '<link rel="preconnect" href="https://thief.test">';
/** Pages whose first cleaning can bring a hint, a script or a frame back. */
const TRICKS: Record<string, string> = {
  plain: `<title>x</title>${BAD}<h1>kept</h1>`,
  'a style file that closes itself': '<link rel="stylesheet" href="look.css"><h1>kept</h1>',
  'math, glyph and style': `<form><math><mtext></form><form><mglyph><style></math>${BAD}</style></mglyph></form></mtext></math></form>`,
  'svg and style': `<svg></p><style><a id="</style>${BAD}">`,
  'svg description': `<svg><desc><style></svg>${BAD}</style></desc></svg>`,
  'annotation-xml': `<math><annotation-xml encoding="text/html"><style></math>${BAD}</style></annotation-xml></math>`,
  noscript: `<noscript><p title="</noscript>${BAD}">x</p></noscript>`,
  'noembed and noframes': `<noembed><p title="</noembed>${BAD}"></noembed><noframes><i title="</noframes>${BAD}"></noframes>`,
  xmp: `<svg><xmp><p title="</xmp>${BAD}"></xmp></svg>`,
  comment: `<svg><!--</svg>--!>${BAD}--></svg><!--><img title="-->${BAD}">`,
  'table and form': `<table><form><table><mtext></form><form><mglyph><style><!--</style>${BAD}--></table></table>`,
  textarea: `<math><mi><textarea></math>${BAD}</textarea></mi></math>`,
  select: `<select><math><style></select>${BAD}</style></math></select>`,
  'cdata in a drawing': `<svg><![CDATA[</svg>${BAD}]]></svg>`,
  template: `<template shadowrootmode="open">${BAD}</template><div><template>${BAD}</template></div>`,
  plaintext: `<svg><plaintext></svg>${BAD}`,
  'refresh and base': '<meta http-equiv="refresh" content="0;url=https://thief.test"><base href="https://thief.test"><h1>kept</h1>',
};
const LOOK = `h1{color:red}</sty</stylele></STYLE >${BAD}`;

let dir = '';
type Seen = Record<string, { shown: boolean; bad: string[]; words: string }>;
let seen: Seen = {};

beforeAll(() => {
  if (CHROME === undefined) return;
  dir = mkdtempSync(join(tmpdir(), 'regent-page-frame-'));
  const entry = join(dir, 'entry.ts');
  writeFileSync(
    entry,
    `import { pageFrame } from ${JSON.stringify(join(import.meta.dirname, 'pageFrame.ts'))};
globalThis.fetch = async () => new Response(${JSON.stringify(LOOK)}, { status: 206, headers: { 'content-range': 'bytes 0-1/${LOOK.length}' } });
const seen = {};
for (const [name, html] of Object.entries(${JSON.stringify(TRICKS)})) {
  const words = await pageFrame('x/page.html', html);
  if (words === undefined) { seen[name] = { shown: false, bad: [], words: '' }; continue; }
  // The App gives it no rights; reading what became of it takes this one.
  const frame = document.createElement('iframe');
  frame.setAttribute('sandbox', 'allow-same-origin');
  frame.srcdoc = words;
  await new Promise((done) => { frame.onload = done; document.body.append(frame); });
  const all = [...frame.contentDocument.querySelectorAll('*')];
  const bad = all.filter((e) => ['link', 'script', 'iframe', 'object', 'embed', 'base', 'template'].includes(e.localName) || e.shadowRoot || (e.localName === 'meta' && e.httpEquiv));
  seen[name] = { shown: true, bad: bad.map((e) => e.outerHTML), words: frame.contentDocument.body.textContent };
}
document.body.replaceChildren(Object.assign(document.createElement('pre'), { textContent: btoa(unescape(encodeURIComponent(JSON.stringify(seen)))) }));`,
  );
  const config = join(import.meta.dirname, '../../../tsconfig.json');
  const built = spawnSync(process.execPath, ['build', entry, '--target=browser', `--outfile=${join(dir, 'code.js')}`, `--tsconfig-override=${config}`]);
  if (built.status !== 0) throw new Error(built.stderr.toString());
  const code = readFileSync(join(dir, 'code.js'), 'utf8').replaceAll('</script', '<\\/script').replaceAll('<!--', '<\\!--');
  writeFileSync(join(dir, 'page.html'), `<!doctype html><meta charset="utf-8"><body><script type="module">${code}</script>`);
  const run = spawnSync(CHROME, [
    ...['--headless=new', '--no-first-run', '--disable-background-networking', '--disable-extensions', '--password-store=basic'],
    ...['--host-resolver-rules=MAP * ~NOTFOUND', '--virtual-time-budget=20000', '--dump-dom', `--user-data-dir=${join(dir, 'profile')}`],
    pathToFileURL(join(dir, 'page.html')).href,
  ]);
  const told = /<pre>([\w+/=]+)<\/pre>/.exec(run.stdout.toString())?.[1];
  if (told === undefined) throw new Error(`the browser told nothing: ${run.stderr.toString().slice(0, 500)}`);
  seen = JSON.parse(Buffer.from(told, 'base64').toString('utf8')) as Seen;
}, 60_000);
afterAll(() => {
  if (dir !== '') rmSync(dir, { recursive: true, force: true, maxRetries: 5, retryDelay: 200 });
});

(CHROME === undefined ? () => {} : describe)('a saved page', () => {
  for (const name of Object.keys(TRICKS))
    test(`stays clean when it is read again: ${name}`, () => {
      const page = seen[name]!;
      // Ours: the rule and where the page's own pictures lie.
      if (page.shown) expect(page.bad.map((e) => /^<(meta http-equiv="Content-Security-Policy"|base href="[^"]*regent-artifact)/.test(e))).toEqual([true, true]);
    });
  test('an ordinary page is shown with its words', () => {
    for (const name of ['plain', 'a style file that closes itself', 'refresh and base']) {
      expect(seen[name]?.shown).toBe(true);
      expect(seen[name]?.words).toContain('kept');
    }
  });
});

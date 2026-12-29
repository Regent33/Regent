// Every colour utility the code uses must name a token that exists, in both
// themes. `bg-surface-raised` and `border-border-subtle` once did not, so the
// decoding tile was invisible and cards fell back to Tailwind's currentColor.
import { expect, test } from 'bun:test';

// The runner is Bun; the app's own types do not carry it (see bun-test.d.ts).
declare const Bun: { file(path: URL): { text(): Promise<string> } };

const read = (file: string) => Bun.file(new URL(file, import.meta.url)).text();
const css = (await read('./tokens.css')) + (await read('./globals.css'));

// Canvas and app/effort.css read these by name: no utility, still both themes.
for (const name of ['ultra-ink', 'silver', 'silver-bright', 'silver-core', 'silver-edge']) {
  test(`effort-${name} is declared in light and both dark blocks`, () => {
    expect(css.match(new RegExp(String.raw`^\s*--effort-${name}: #`, 'gm'))).toHaveLength(3);
  });
}

for (const name of ['surface-raised', 'border-subtle']) {
  test(`${name} is mapped for Tailwind and declared in light and both dark blocks`, () => {
    expect(css).toContain(`--color-${name}: var(--${name});`);
    // :root, the OS-driven dark block and the explicit dark block.
    expect(css.match(new RegExp(String.raw`^\s*--${name}:`, 'gm'))).toHaveLength(3);
  });
}

// The browser draws the password Eye, number arrows and list pop-ups itself. It
// drew them for a light page in the dark theme: a dark Eye on a dark field.
test('controls the browser draws follow the theme', () => {
  expect(css.match(/^\s*--scheme: \w+;/gm)?.map((line) => line.trim())).toEqual([
    '--scheme: light;',
    '--scheme: dark;',
    '--scheme: dark;',
  ]);
  expect(css).toMatch(/:where\(input, textarea, select\) \{\s*color-scheme: var\(--scheme\);/);
});

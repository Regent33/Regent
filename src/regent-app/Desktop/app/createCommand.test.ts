// The Create page reads a reloaded conversation back by the exact words
// regent-agent's `/create` rewrite opens with (create_command.rs, `fn make`),
// so a person sees only their brief. Nothing else ties the two together:
// this test rebuilds the rewrite from the Rust source, the way the preview's
// CSP test reads the renderer's host list, so a change of wording on either
// side fails here instead of quietly showing the instructions (critic M13).
import { expect, test } from 'bun:test';
import { historyItems } from '@/features/regent-create/domain/prompt';

// The runner is Bun; the app's own types do not carry it (see bun-test.d.ts).
declare const Bun: { file(path: URL): { text(): Promise<string> } };

const RUST = '../../../crates/regent-agent/src/domain/create_command.rs';
const source = await Bun.file(new URL(RUST, import.meta.url)).text();

/** The `format!` string in `fn make`, as the text it builds. */
function makeTemplate(rust: string): string {
  const body = rust.slice(rust.indexOf('fn make('));
  const open = body.indexOf('"', body.indexOf('format!('));
  let i = open + 1;
  while (body[i] !== '"' || body[i - 1] === '\\') i += 1;
  return body
    .slice(open + 1, i)
    .replace(/\\\r?\n\s*/g, '')
    .replace(/\\n/g, '\n')
    .replace(/\\"/g, '"');
}

test('history shows the brief from the very text /create sends', () => {
  const template = makeTemplate(source);
  expect(template).toContain('{what}');
  const brief = 'a 6 s logo sting for Regent';
  const stored = template.replace('{what}', brief).replace('{kind_step}', 'Pick a kind.');
  expect(historyItems([{ role: 'user', text: stored }])).toEqual([{ kind: 'user', text: brief }]);
});

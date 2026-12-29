// What Regent is told about his diagrams (src/shared/contracts/diagrams.txt)
// against what the App can really draw: every kind is in the list, nothing else
// is, and the fields are the ones it reads.
import { expect, test } from 'bun:test';
import { readFileSync } from 'node:fs';
import { FLAT_KINDS, SPACE_KINDS } from '../kinds';
import { validate } from '../presentValidate';
import { FIRST, SPACE } from './samples';
import { BIOLOGY_SAMPLES } from './samplesBio';
import { CODED } from './samplesCode';
import { NEWER } from './samplesNew';

const told = readFileSync(new URL('../../../../../shared/contracts/diagrams.txt', import.meta.url), 'utf8').split(/\r?\n/).filter((l) => l !== '' && !l.startsWith('['));
const lines = new Map(told.map((l) => [l.slice(0, l.indexOf(' ')), l]));
const samples = [...FIRST, ...SPACE, ...NEWER, ...CODED, ...BIOLOGY_SAMPLES];
/** The names of the fields at the top of `{a:[{b}],c?}`: a, and c which may be missing. */
function fields(line: string): { name: string; must: boolean }[] {
  const out: { name: string; must: boolean }[] = [];
  let [deep, word] = [0, ''];
  for (const c of `${line.slice(line.indexOf('{'))}`) {
    if ('{['.includes(c)) { deep++; if (deep === 1) word = ''; continue; }
    if ('}]'.includes(c)) { deep--; if (deep === 0) { if (word !== '') out.push({ name: word.replace(/[?:].*$/, ''), must: !/^\w+\?/.test(word) }); break; } continue; }
    if (deep !== 1) continue;
    if (c === ',') { if (word !== '') out.push({ name: word.replace(/[?:].*$/, ''), must: !/^\w+\?/.test(word) }); word = ''; } else word += c;
  }
  return out;
}

test('every kind is told once, and only those there are', () => {
  const first = new Set([...FIRST, ...SPACE].map((s) => s.spec.type));
  const all = new Set([...Object.keys(FLAT_KINDS), ...Object.keys(SPACE_KINDS), ...first]);
  // Two that only say "same fields" on the line of a third.
  const said = new Set([...lines.keys(), 'stacked', 'areas', 'molecule']);
  expect([...all].filter((k) => !said.has(k))).toEqual([]);
  expect([...lines.keys()].filter((k) => !all.has(k) && k !== 'molecule')).toEqual([]);
  expect(told.length).toBe(lines.size);
});

test('the fields are the ones a real example uses', () => {
  const wrong: string[] = [];
  for (const { spec } of samples) {
    const line = lines.get(spec.type);
    if (line === undefined) continue;
    const known = fields(line);
    for (const key of Object.keys(spec)) if (key !== 'type' && key !== 'title' && !known.some((f) => f.name === key)) wrong.push(`${spec.type}: "${key}" is not told`);
    for (const f of known) if (f.must && !(f.name in spec)) wrong.push(`${spec.type}: "${f.name}" is told as needed`);
  }
  expect([...new Set(wrong)]).toEqual([]);
});

test('what is told as needed is enough', () => {
  const short: string[] = [];
  for (const { spec } of samples) {
    const line = lines.get(spec.type);
    // A number line needs one of its three lists, whichever.
    if (line === undefined || spec.type === 'numberline') continue;
    const bare = Object.fromEntries(Object.entries(spec).filter(([k]) => k === 'type' || k === 'title' || fields(line).some((f) => f.must && f.name === k)));
    if (validate(bare) === null) short.push(spec.type);
  }
  expect([...new Set(short)]).toEqual([]);
});

// A diagram grows with every word that is written of it, and never shows its JSON.
import { describe, expect, test } from 'bun:test';
import { closeJson, growingReply } from '../growing';
import { printOf } from '../draw';
import { pieceSaid } from '../saying';
import { validate } from '../presentValidate';
import { FIRST, SPACE } from './samples';
import { BIOLOGY_SAMPLES } from './samplesBio';
import { CODED } from './samplesCode';
import { NEWER } from './samplesNew';

const FLOW = { type: 'flow', title: 'Tea', nodes: [{ id: 'a', label: 'Boil water' }, { id: 'b', label: 'Pour it over' }, { id: 'c', label: 'Wait four minutes' }], edges: [{ from: 'a', to: 'b' }, { from: 'b', to: 'c' }] };

describe('half-written JSON', () => {
  test('is closed after its last whole value', () => {
    expect(closeJson('{"a":1,"b":[1,2,{"c":"x')).toBe('{"a":1,"b":[1,2]}');
    expect(closeJson('{"a":"x","b')).toBe('{"a":"x"}');
    expect(closeJson('{"a":"say \\"hi\\" {","b":')).toBe('{"a":"say \\"hi\\" {"}');
    expect(closeJson('no json')).toBeNull();
  });
  test('never ends in the middle of an entry', () => {
    expect(closeJson('{"nodes":[{"id":"a","label":"Boil"},{"id":"b"')).toBe('{"nodes":[{"id":"a","label":"Boil"}]}');
    expect(closeJson('{"items":[{"name":"X","points":["p","q')).toBe('{"items":[{"name":"X","points":["p"]}]}');
  });
  test('gives valid JSON at every single letter', () => {
    const all = JSON.stringify(FLOW);
    for (let n = 1; n <= all.length; n++) expect(() => JSON.parse(closeJson(all.slice(0, n)) ?? '{}')).not.toThrow();
  });
});

describe('a reply on its way', () => {
  const reply = `Here you go.\n\n\`\`\`json\n${JSON.stringify(FLOW)}\n\`\`\``;
  test('a piece more with every node, and never fewer; the words stay clean', () => {
    let most = 0;
    for (let n = 1; n <= reply.length; n += 3) {
      const got = growingReply(reply.slice(0, n));
      if (got === undefined) continue;
      expect(got.text).toBe('Here you go.');
      const many = got.spec?.type === 'flow' ? got.spec.nodes.length : 0;
      expect(many).toBeGreaterThanOrEqual(most);
      most = many;
    }
    expect(most).toBe(3);
  });
  test('other JSON is none of its business', () => {
    expect(growingReply('```json\n{"type":"module","main":"ind')).toBeUndefined();
    expect(growingReply('Just words so far')).toBeUndefined();
  });
});

test('no kind that is on screen goes away again while the rest of it is written', () => {
  const lost: string[] = [];
  for (const { name, spec } of [...FIRST, ...SPACE, ...NEWER, ...CODED, ...BIOLOGY_SAMPLES]) {
    const all = JSON.stringify(spec);
    let seen = false;
    for (let n = 24; n <= all.length; n += 7) {
      const now = growingReply(all.slice(0, n))?.spec ?? null;
      if (now === null && seen) { lost.push(`${name} at ${n} of ${all.length}`); break; }
      seen ||= now !== null;
    }
  }
  expect(lost).toEqual([]);
});

test('the piece Regent talks about is found by its own words', () => {
  const print = printOf(validate(FLOW) as Parameters<typeof printOf>[0]);
  const at = (said: string) => { const i = pieceSaid(print, said); return i === undefined ? undefined : print.pieces[i].texts.map((t) => t.text).join(' '); };
  expect(at('First you boil the water')).toContain('Boil water');
  expect(at('First you boil the water, then you pour it over the leaves')).toContain('Pour it over');
  expect(at('Nothing of this is in there')).toBeUndefined();
});

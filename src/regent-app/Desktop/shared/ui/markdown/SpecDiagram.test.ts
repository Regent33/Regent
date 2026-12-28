// Every kind of diagram must also draw in a chat, under every tag a model
// realistically reaches for: the two chat paths once disagreed about the same
// block, and the second diagram of a reply came out as raw JSON.
import { describe, expect, test } from 'bun:test';
import { BIOLOGY_SAMPLES } from '@/shared/diagram/tests/samplesBio';
import { CODED } from '@/shared/diagram/tests/samplesCode';
import { FIRST, SPACE } from '@/shared/diagram/tests/samples';
import { NEWER } from '@/shared/diagram/tests/samplesNew';
import { specFromCode } from '@/shared/ui/markdown/SpecDiagram';

const one = new Map([...FIRST, ...SPACE, ...NEWER, ...CODED, ...BIOLOGY_SAMPLES].map((s) => [s.spec.type, JSON.stringify(s.spec)]));

describe('a chat draws every kind', () => {
  for (const [type, body] of one) test(type, () => {
    for (const tag of ['json', 'present', '', type, type.toUpperCase(), ` ${type} `]) expect([tag, specFromCode(tag, body) === null]).toEqual([tag, false]);
  });

  test('also half-written, as soon as there is something to draw', () => {
    const body = one.get('timeline')!;
    expect(specFromCode('json', body.slice(0, Math.floor(body.length * 0.7)))).toMatchObject({ type: 'timeline' });
    expect(specFromCode('json', '{"type":"timeline","title":"T')).toBeNull();
  });

  test('real code stays code', () => {
    expect(specFromCode('python', one.get('flow')!)).toBeNull();
    for (const code of ['{"type":"module","main":"index.js"}', '{"type":"object","properties":{"a":{"type":"string"}}}', '{"type":"array","items":{"type":"number"}}', '{"type":"function","function":{"name":"x"}}', '{"type":"text","text":"hi"}', '[1,2,3]', '{"not":"a spec"}']) expect([code, specFromCode('json', code)]).toEqual([code, null]);
    expect(specFromCode('', 'plain prose')).toBeNull();
  });
});

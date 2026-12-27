// Every kind of diagram, from what a model writes to what is printed: it can be
// read, nothing is NaN or cut off, and no two texts lie on each other.
import { describe, expect, test } from 'bun:test';
import { printOf, sceneOf } from '../draw';
import { inSpace } from '../inSpace';
import { FLAT_KINDS, SPACE_KINDS } from '../kinds';
import type { Print } from '../print/press';
import { project } from '../space/view';
import { validate } from '../presentValidate';
import { FIRST, SPACE } from './samples';
import { HARD } from './samplesHard';
import { BIOLOGY_SAMPLES } from './samplesBio';
import { CODED } from './samplesCode';
import { NEWER } from './samplesNew';

const all: (readonly [string, Record<string, unknown>])[] = [...[...FIRST, ...SPACE, ...NEWER, ...CODED, ...BIOLOGY_SAMPLES].map((s) => [`${s.name} (${s.spec.type})`, s.spec] as const), ...Object.entries(HARD).map(([name, s]) => [`hard: ${name}`, s] as const)];

/** Texts that lie on each other, dots that are nowhere, and what lies outside of the sheet. */
function faults(print: Print): string[] {
  const out: string[] = [];
  const [l, t, w, h] = print.box;
  if (![l, t, w, h].every(Number.isFinite) || w > 1500 || h > 1500) out.push(`size ${Math.round(w)} x ${Math.round(h)}`);
  const texts = print.pieces.flatMap((p) => p.texts);
  texts.forEach((a, i) => texts.slice(i + 1).forEach((b) => {
    const [x, y] = [Math.min(a.box[2], b.box[2]) - Math.max(a.box[0], b.box[0]), Math.min(a.box[3], b.box[3]) - Math.max(a.box[1], b.box[1])];
    if (x > 3 && y > 3) out.push(`"${a.text}" on "${b.text}"`);
  }));
  let dots = 0;
  for (const p of print.pieces) {
    if (/NaN|undefined|Infinity/.test(p.over)) out.push('a broken number in its words');
    if (p.dots.some((v) => !Number.isFinite(v))) out.push('a dot that is nowhere');
    dots += p.dots.length / 6;
    for (const moment of [0, 0.7, 3.1, 11]) for (const draw of p.live) draw(moment, (x, y, s) => {
      dots += 0.25;
      if (!Number.isFinite(x + y + s) || x < l - 24 || y < t - 24 || x > l + w + 24 || y > t + h + 24) out.push(`moves out to ${Math.round(x)} ${Math.round(y)}`);
    });
  }
  if (dots > 9000) out.push(`${Math.round(dots)} dots`);
  return [...new Set(out)].slice(0, 5);
}

describe('every kind', () => {
  for (const [name, raw] of all) test(name, () => {
    const spec = validate(raw);
    expect(spec).not.toBeNull();
    if (spec === null) return;
    if (inSpace(spec)) {
      const scene = sceneOf(spec);
      for (const yaw of [0, 0.7, 2, 4]) for (const pitch of [-1.2, 0.4, 1.4]) {
        const { dots } = project(scene, { yaw, pitch }, 200, 8, true);
        expect(dots.length).toBeGreaterThan(100);
        expect(dots.some((d) => !Number.isFinite(d.x + d.y + d.r) || Math.hypot(d.x, d.y) > 380)).toBe(false);
      }
      return;
    }
    expect(faults(printOf(spec, 760))).toEqual([]);
  });

  test('has an example here', () => {
    const shown = new Set(all.map(([, s]) => s.type));
    expect(Object.keys({ ...FLAT_KINDS, ...SPACE_KINDS }).filter((k) => !shown.has(k))).toEqual([]);
  });
});

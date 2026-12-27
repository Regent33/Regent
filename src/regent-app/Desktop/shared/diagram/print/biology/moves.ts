// Things on the move: water through a skin that holds sugar back, and an enzyme
// at work, again and again.
import type { MoreOf } from '../../kinds';
import { number, outside, wrap } from '../lines';
import { type At, clamp, Sheet } from '../press';
import { beads, body, type Box, cut, drift, during, edge, type Far, grains, type Grains, melt, noise, oval, round, smooth, stamp } from './shapes';

export function osmosis(s: MoreOf<'osmosis'>): Sheet {
  const sheet = new Sheet();
  const [W, H] = [232, 262];
  const more = s.right.amount - s.left.amount;
  const way = Math.sign(more);
  // The fuller side gets fuller, the further apart they were the more so.
  const rise = way * (14 + 30 * clamp(Math.abs(more) / 25));
  const level = (t: number) => (way === 0 ? 0 : rise * smooth(((t + 2.4) % 11) / 7));
  const top = Math.max(s.left.amount, s.right.amount, 1e-9);
  sheet.part(() => { sheet.row([[-W, -H + 20], [-W, 0], [W, 0], [W, -H + 20]], { size: 0.95, every: 8 }); });
  const SUGAR = round(9.5, 0.92, 6.2);
  const deep = 190;
  sheet.part(() => {
    sheet.live([-W + 6, -H + 14, W - 6, -8], (t, put) => {
      const up = level(t);
      for (let i = 0; i < 230; i++) {
        const right = i % 2 === 1;
        const high = deep + (right ? up : -up);
        const [dx, dy] = drift(i, t, 4);
        put((right ? 1 : -1) * (18 + (W - 34) * noise(i, 1)) + dx, -14 - (high - 22) * noise(i, 2) + dy, 0.62, 'sea');
      }
      for (const side of [-1, 1]) for (let x = 12; x < W - 8; x += 8) put(side * x, -(deep + side * up) + 1.6 * Math.sin(x / 22 + t * 1.8), 0.72, 'sea');
    });
  });
  for (const [side, it] of [[-1, s.left], [1, s.right]] as const) sheet.part(() => {
    const n = it.amount <= 0 ? 0 : Math.max(1, Math.round((it.amount / top) * 12));
    if (n > 0) sheet.live([side < 0 ? -W + 6 : 6, -deep, side < 0 ? -6 : W - 6, -8], (t, put) => { for (let i = 0; i < n; i++) { const [dx, dy] = drift(i + side * 40, t, 7); stamp(put, SUGAR, side * (34 + (W - 66) * ((i % 4) + 0.5) / 4) + dx, -30 - 116 * (((Math.floor(i / 4) + (i % 2) * 0.5) % 3) / 2.5) + dy); } });
    sheet.lines(side * (W / 2 + 4), 32, wrap(it.name, 200, 18, 2, 650), { size: 18, weight: 650 });
    sheet.text(side * (W / 2 + 4), 32 + 24 * wrap(it.name, 200, 18, 2, 650).length, `${number(it.amount)}% ${s.what}`, { size: 14, tone: 'soft' });
  });
  sheet.part(() => {
    // Holes that let water through, but nothing larger.
    for (let y = -10; y > -H + 24; y -= 15) { sheet.dot(0, y, 1.1); sheet.dot(0, y - 6, 0.7); }
    sheet.live([-70, -deep + 20, 70, -20], (t, put) => { for (let i = 0; i < 16; i++) {
      const to = way === 0 ? (i % 2 === 0 ? 1 : -1) : i < 12 ? way : -way;
      const k = (t * (0.13 + 0.05 * noise(i, 3)) + noise(i, 4)) % 1;
      put(to * (-62 + 124 * smooth(k)), -32 - 9.4 * i - 0 * k, 1.15 * during(k, 0, 0.2) * (1 - during(k, 0.8, 1)), 'sea');
    } });
    sheet.text(0, -H + 4, 'A skin with tiny holes', { size: 14, tone: 'soft' });
  });
  sheet.part(() => sheet.text(0, 112, way === 0 ? 'Both sides are equal: as much water goes left as right' : `Water moves to the side with more ${s.what}`, { size: 17, weight: 640 }));
  return sheet;
}

/** The two halves of what it works on, and the pocket they fit into. */
const LEFT: Far = oval(-15, -34, 17);
const RIGHT: Far = (x, y) => outside(x, y, 17, -34, 30, 34, 3);
const AREA: Box = [-90, -90, 90, 80];
const lump = (f: Far): Grains => [...edge(f, AREA, 3).flatMap((l) => beads(l, 0.8, 6.2)), ...grains(f, AREA, 0.78, 6, 6.6)];
export function enzyme(s: MoreOf<'enzyme'>): Sheet {
  const sheet = new Sheet();
  const [a, b] = [lump(LEFT), lump(RIGHT)];
  const hole = melt(4, (x, y) => LEFT(x, y) - 7, (x, y) => RIGHT(x, y) - 7, (x, y) => outside(x, y, 0, -62, 72, 56, 4));
  const whole: Far = cut(melt(30, oval(-26, 8, 50, 46), oval(30, 10, 48, 44), oval(0, 26, 54, 38)), hole);
  const far = 238;
  const LOOP = 5;
  const two = s.products.length > 1;
  const stage = (x: number, i: number, name: string) => sheet.part(() => {
    body(sheet, (px, py) => whole(px - x, py), [x - 90, -60, x + 90, 80], { rim: 0.8, fill: (d) => 0.3 + 0.36 * clamp(1 - d / 34), pad: 7 });
    // Where it all happens is lit.
    for (const line of edge((px, py) => whole(px - x, py) + 4, [x - 90, -60, x + 90, 80])) for (const [px, py] of beads(line, 1, 7)) if (hole(px - x, py) < 7 && py > -52) sheet.dot(px, py, 0.95, 'sea');
    sheet.text(x, 34, i === 0 ? s.enzyme : '', { size: 15, weight: 660 });
    sheet.text(x, 104, name, { size: 16, weight: 640 });
  });
  const put2 = (x: number, move: (t: number) => { a: At; b: At; ta?: number; tb?: number; show?: number }, box: Box) => sheet.live(box, (t, put) => {
    const m = move(t);
    if ((m.show ?? 1) < 0.03) return;
    stamp(put, a, x + m.a[0], m.a[1], 'ink', m.ta, 1, m.show);
    stamp(put, b, x + m.b[0], m.b[1], 'ink', m.tb, 1, m.show);
  });
  const at = (t: number) => ((t + 0.5) % LOOP) / LOOP;
  const over = (x: number, words: readonly string[]) => words.forEach((w, i) => { const mid = x + (words.length === 1 ? 0 : (i - 0.5) * 128); sheet.lines(mid, -160, wrap(w, 120, 15, 2, 640), { size: 15, weight: 640 }); });
  stage(-far, 0, 'It fits');
  sheet.part(() => { put2(-far, (t) => { const k = at(t); const down = -78 * (1 - during(k, 0.05, 0.6)); const show = during(k, 0, 0.08) * (1 - during(k, 0.9, 1)); return { a: [0, down], b: [0, down], show }; }, [-far - 50, -150, -far + 50, 0]); over(-far, [s.substrate]); });
  sheet.part(() => sheet.row([[-far + 100, 10], [-104, 10]], { size: 0.6, tone: 'sea', arrow: true }));
  stage(0, 1, 'It reacts');
  sheet.part(() => put2(0, (t) => { const pull = 2.6 * (0.5 + 0.5 * Math.sin(t * 3.2)); return { a: [-pull, 0.8 * Math.sin(t * 9)], b: [pull, 0.8 * Math.cos(t * 8)] }; }, [-50, -70, 50, 0]));
  sheet.part(() => sheet.row([[104, 10], [far - 100, 10]], { size: 0.6, tone: 'sea', arrow: true }));
  stage(far, 2, 'It lets go, and starts again');
  sheet.part(() => { put2(far, (t) => { const k = at(t); const up = during(k, 0.1, 0.8); const apart = two ? 44 * up : 0; const show = during(k, 0, 0.1) * (1 - during(k, 0.9, 1)); return { a: [-apart, -86 * up], b: [apart, -78 * up], ta: two ? -0.5 * up : 0, tb: two ? 0.6 * up : 0, show }; }, [far - 100, -158, far + 100, 0]); over(far, s.products); });
  return sheet;
}

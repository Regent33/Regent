// A piece of skin, cut out like a slice of cake.
import type { MoreOf } from '../../kinds';
import { type At, clamp, Sheet } from '../press';
import { along, beads, body, type Box, curve, cut, during, edge, type Far, melt, noise, onto, oval, ring, round, stamp, tube } from './shapes';
import { type Named, tags } from './tags';

export function skin(s: MoreOf<'skin'>): Sheet {
  const sheet = new Sheet();
  const pen = onto(sheet);
  const [W, box]: [number, Box] = [196, [-196, -110, 196, 262]];
  const top = (x: number) => 3 * Math.sin(x / 15);
  /** Where the outer skin ends: it holds on to the one below with small pegs. */
  const peg = (x: number) => 46 + 8 * Math.sin(x / 13);
  const fat = (x: number) => 176 + 7 * Math.sin(x / 34);
  const names: Named[] = [
    { name: 'Horny layer', at: [-168, 5], side: 'left', more: 'dead cells that protect' }, { name: 'Epidermis', at: [-150, 34], side: 'left', more: 'outer skin, new every month' }, { name: 'Dermis', at: [-150, 118], side: 'left', more: 'strong and elastic' }, { name: 'Blood vessels', at: [-150, 188], side: 'left', more: 'bring food and warmth' }, { name: 'Fat layer', at: [-150, 220], side: 'left', more: 'keeps warm' },
    { name: 'Hair', at: [22, -60], side: 'right' }, { name: 'Oil gland', at: [6, 72], side: 'right' }, { name: 'Hair muscle', at: [20, 95], side: 'right', more: 'makes goose bumps' }, { name: 'Touch sensor', at: [97, 66], side: 'right' }, { name: 'Sweat gland', at: [146, 142], side: 'right', more: 'cools' },
  ];
  const { tag, tone } = tags(sheet, s, names, { left: -212, right: 212, top: -50, bottom: 224, wide: 116 }, 'Epidermis');
  const shaft: At[] = [[-58, 168], [-44, 118], [-22, 46], [-6, 0], [14, -44], [44, -96]];
  const root = melt(6, tube(curve(shaft.slice(0, 4)), 9), oval(-58, 166, 16, 14));
  const gland = melt(5, oval(-9, 74, 10, 12), oval(2, 82, 9, 11), tube([[-26, 62], [-10, 72]], 5));
  /** On the side the hair leans to: it pulls the root under it, so the hair stands up. The gland lies between them. */
  const pull = tube([[-46, 142], [54, 62]], 5.5);
  const knot = curve([[124, 150], [146, 142], [140, 164], [118, 160], [114, 140], [134, 130], [156, 146], [150, 168], [126, 172], [108, 156], [116, 134], [128, 124]]);
  const duct = curve([[128, 124], [122, 104], [130, 88], [122, 70], [130, 56], [122, 38], [130, 22], [126, 2]]);
  const busy: Far = (x, y) => Math.min(root(x, y), gland(x, y), pull(x, y), oval(86, 70, 15, 20)(x, y), oval(132, 150, 34, 32)(x, y), Math.abs(x - 126) - 9);
  sheet.part(() => {
    for (const d of [0, 6.5, 13]) for (let x = -W; x <= W; x += 7.4) if (Math.abs(x + 3 - d * 0.2) > 9 && Math.abs(x - 126) > 7) sheet.dot(x + (d === 6.5 ? 3.7 : 0), top(x) + d, d === 0 ? 1.05 : 0.85, tone('Horny layer'));
    tag('Horny layer');
  });
  sheet.part(() => {
    // Living cells: round at the bottom, flatter on their way up.
    for (let x = -W; x <= W; x += 7.4) { for (let y = 22 + top(x); y < peg(x) - 5; y += 7.4) if (root(x, y) > 3 && Math.abs(x - 126) > 9) sheet.dot(x, y, 0.62, tone('Epidermis')); if (root(x, peg(x)) > 3 && Math.abs(x - 126) > 9) sheet.dot(x, peg(x), 0.98, tone('Epidermis')); }
    tag('Epidermis');
  });
  sheet.part(() => { sheet.field([-W, 48, W, 186], (x, y) => (y > peg(x) + 9 && y < fat(x) - 9 && busy(x, y) > 8 ? 0.24 : 0), tone('Dermis', 'soft')); for (let i = 0; i < 24; i++) { const [x, y] = [-186 + 360 * noise(i, 1), 72 + 84 * noise(i, 2)]; const line = curve([[x, y], [x + 9, y - 3], [x + 18, y + 2], [x + 27, y - 1]]); if (line.every(([a, b]) => busy(a, b) > 8 && b < fat(a) - 10 && b > peg(a) + 10)) stamp(pen, beads(line, 0.5, 5.4), 0, 0, tone('Dermis', 'soft')); } tag('Dermis'); });
  sheet.part(() => { for (let j = 0; j < 3; j++) for (let i = 0; i < 12; i++) { const [x, y] = [-W + 18 + i * 33 + (j % 2) * 16, 200 + j * 27]; if (x > W - 10 || root(x, y) < 18) continue; stamp(pen, beads(ring(0, 0, 13.4, 11.4), 0.58, 6), x, y, tone('Fat layer')); } tag('Fat layer'); });
  sheet.part(() => {
    for (const [d, t] of [[0, 'ink'], [9, 'soft']] as const) sheet.row(curve([[-W, 188 + d], [-110, 184 + d], [-20, 190 + d], [60, 184 + d], [W, 188 + d]]), { size: 0.9, every: 7, tone: tone('Blood vessels', t), flow: true });
    // Fine loops rise into the pegs.
    for (const x of [-172, -112, 62, 178]) sheet.row(curve([[x - 3, 186], [x - 7, 130], [x - 5, 74], [x, 64], [x + 5, 74], [x + 4, 130], [x + 8, 194]]), { size: 0.42, every: 6.4, tone: tone('Blood vessels') });
    tag('Blood vessels');
  });
  sheet.part(() => { body(sheet, cut(root, (x, y) => tube(curve(shaft.slice(0, 4)), 1)(x, y) - 1), box, { rim: 0.7, every: 6.6, tone: tone('Hair') }); stamp(pen, round(7, 1, 5.4), -58, 168, tone('Hair')); sheet.live([-70, -100, 60, 176], (t, put) => { const line = curve(shaft); const sway = 3 * Math.sin(t * 1.1); for (const [x, y] of beads(line, 1, 6)) put(x + sway * clamp(-y / 60) ** 2, y, 1.05, tone('Hair')); }); tag('Hair'); });
  sheet.part(() => { body(sheet, cut(gland, (x, y) => root(x, y) - 3), box, { rim: 0.72, every: 6.4, fill: 0.62, pad: 5, pitch: 6, tone: tone('Oil gland') }); tag('Oil gland'); });
  sheet.part(() => { for (const l of edge(cut(pull, (x, y) => root(x, y) - 3), box)) sheet.row(l, { size: 0.62, every: 6.4, tone: tone('Hair muscle') }); sheet.row([[-38, 136], [48, 67]], { size: 0.5, every: 6.4, tone: tone('Hair muscle') }); tag('Hair muscle'); });
  sheet.part(() => { stamp(pen, beads(ring(0, 0, 10, 15), 0.72, 6), 86, 70, tone('Touch sensor')); for (const d of [-7, 0, 7]) stamp(pen, beads([[-5, 0], [5, 0]], 0.62, 5), 86, 70 + d, tone('Touch sensor')); sheet.row(curve([[86, 86], [82, 120], [90, 176], [84, 260]]), { size: 0.44, tone: tone('Touch sensor'), flow: true }); tag('Touch sensor'); });
  const up = along([...knot, ...duct]);
  sheet.part(() => {
    sheet.row(knot, { size: 0.9, every: 6.4, tone: tone('Sweat gland') }); sheet.row(duct, { size: 0.72, every: 6.4, tone: tone('Sweat gland') });
    sheet.live([100, -46, 164, 178], (t, put) => { for (let i = 0; i < 7; i++) { const k = (t * 0.1 + i / 7) % 1; const [x, y] = k < 0.86 ? up(k / 0.86) : [126 + 2 * Math.sin(k * 60), 2 - 40 * ((k - 0.86) / 0.14)]; put(x, y, 1.5 * during(k, 0, 0.05) * (1 - during(k, 0.93, 1)), 'sea'); } });
    tag('Sweat gland');
  });
  return sheet;
}

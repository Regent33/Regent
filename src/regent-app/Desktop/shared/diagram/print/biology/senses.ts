// Brain and senses: which part does what, how light becomes a picture, how
// sound becomes a signal, and what lies in the skin.
import type { MoreOf } from '../../kinds';
import { type At, Sheet, type Tone } from '../press';
import { along, beads, blob, body, both, type Box, curve, cut, during, edge, type Far, melt, mix, noise, onto, oval, ring, round, stamp, TAU, tube } from './shapes';
import { meant, type Named, pin, tags } from './tags';

/** How far a place lies to the right of a line from `a` to `b` that winds a little, as a furrow does. */
const beside = (a: At, b: At): Far => {
  const long = Math.hypot(b[0] - a[0], b[1] - a[1]);
  return (x, y) => { const on = ((x - a[0]) * (b[0] - a[0]) + (y - a[1]) * (b[1] - a[1])) / long; return ((x - a[0]) * (b[1] - a[1]) - (y - a[1]) * (b[0] - a[0])) / long + 6.5 * Math.sin(on / 14) + 3 * Math.sin(on / 6.3 + 1); };
};
const not = (f: Far): Far => (x, y) => -f(x, y);
export function brain(s: MoreOf<'brain'>): Sheet {
  const sheet = new Sheet();
  const box: Box = [-184, -150, 190, 176];
  const all = blob(curve([[-164, 14], [-176, -28], [-158, -82], [-110, -122], [-44, -142], [30, -142], [100, -122], [148, -80], [168, -28], [156, 22], [118, 42], [70, 46], [22, 66], [-38, 80], [-86, 70], [-104, 44], [-134, 40]], true));
  const [front, low, rear] = [beside([4, -150], [-34, 10]), beside([-120, 38], [64, -8]), beside([112, -130], [92, 60])];
  const cut_ = 3.4;
  const lobes: [string, Far, At, string, 'left' | 'right'][] = [
    ['Frontal lobe', both(all, (x, y) => front(x, y) + cut_, (x, y) => -low(x, y) + cut_), [-126, -76], 'plans, decides, moves and speaks', 'left'],
    ['Temporal lobe', both(all, (x, y) => low(x, y) + cut_, (x, y) => rear(x, y) + cut_), [-72, 52], 'hears, and remembers', 'left'],
    ['Parietal lobe', both(all, (x, y) => -front(x, y) + cut_, (x, y) => -low(x, y) + cut_, (x, y) => rear(x, y) + cut_), [76, -118], 'feels touch, knows where things are', 'right'],
    ['Occipital lobe', both(all, (x, y) => -rear(x, y) + cut_), [150, -34], 'sees', 'right'],
  ];
  // Signs of the half planes are found out once, so that every lobe holds its own place.
  const holds = (f: Far, at: At) => f(...at) < 0;
  const { tag, tone, on } = tags(sheet, s, [...lobes.map(([name, , at, more, side]) => ({ name, at, more, side })), { name: 'Cerebellum', at: [146, 84], side: 'right', more: 'balance and fine movement' }, { name: 'Brain stem', at: [46, 130], side: 'left', more: 'breath and heartbeat' }], { left: -198, right: 196, top: -110, bottom: 130, wide: 124 }, 'Frontal lobe');
  /** Lines that wind like the folds of a brain. */
  const folds: Far = (x, y) => Math.sin(x * 0.094 + 1.9 * Math.sin(y * 0.062)) + Math.sin(y * 0.108 + 1.9 * Math.sin(x * 0.055 + 1)) + 0.1;
  const winding = edge(folds, box, 5).flatMap((l) => beads(l, 1, 6.8));
  const little = both(oval(112, 80, 58, 33, -0.12), (x, y) => 9 - all(x, y));
  sheet.part(() => { body(sheet, both(tube(curve([[34, 72], [50, 108], [54, 168]]), (k) => 17 - 4 * k), (x, y) => 9 - all(x, y), (x, y) => 7 - little(x, y)), box, { rim: 0.84, fill: 0.4, tone: tone('Brain stem') }); tag('Brain stem'); });
  sheet.part(() => { body(sheet, little, box, { rim: 0.84, tone: tone('Cerebellum') }); for (let y = 54; y <= 110; y += 8.5) { const line = Array.from({ length: 60 }, (_, i): At => [54 + i * 2, y - (i * 2 - 58) * 0.12 + 3 * Math.sin(i / 9)]); for (const [x, yy] of beads(line, 1, 6.6)) if (little(x, yy) < -6) sheet.dot(x, yy, 0.52, tone('Cerebellum')); } tag('Cerebellum'); });
  for (const [name, f, at] of lobes) sheet.part(() => {
    const own = holds(f, at) ? f : not(f);
    body(sheet, own, box, { rim: 0.84, tone: tone(name) });
    for (const [x, y] of winding) if (own(x, y) < -7) sheet.dot(x, y, on(name) ? 0.66 : 0.5, tone(name));
    tag(name);
  });
  // Thoughts: small groups of cells fire here and there, most of all where it is lit.
  const spots = Array.from({ length: 34 }, (_, i): At => [-160 + 320 * noise(i, 1), -132 + 200 * noise(i, 2)]).filter(([x, y]) => all(x, y) < -16);
  const own = lobes.find(([name]) => on(name))?.[1];
  sheet.part(() => sheet.live(box, (t, put) => spots.forEach(([x, y], i) => { const k = (t * (0.35 + 0.3 * noise(i, 3)) + noise(i, 4)) % 1; const strong = own !== undefined && own(x, y) < 0 ? 1.5 : 0.95; const glow = Math.sin(Math.min(1, k * 2.6) * Math.PI); if (glow > 0.05) for (let j = 0; j < 7; j++) put(x + (j === 0 ? 0 : 7.5 * Math.cos(j * 1.047)), y + (j === 0 ? 0 : 7.5 * Math.sin(j * 1.047)), strong * glow * (j === 0 ? 1.2 : 0.62), 'sea'); })));
  return sheet;
}

export function eye(s: MoreOf<'eye'>): Sheet {
  const sheet = new Sheet();
  const [R, box]: [number, Box] = [128, [-160, -140, 216, 140]];
  const ball = melt(10, oval(0, 0, R), oval(-86, 0, 62));
  const names: Named[] = [
    { name: 'Iris', at: [-100, -44], side: 'left', more: 'makes the pupil wide or narrow' }, { name: 'Pupil', at: [-101, 12], side: 'left', more: 'lets light in' }, { name: 'Cornea', at: [-136, 34], side: 'left' }, { name: 'Lens', at: [-72, 36], side: 'left', more: 'makes it sharp' },
    { name: 'White of the eye', at: [84, -97], side: 'right' }, { name: 'Retina', at: [92, -52], side: 'right', more: 'turns light into signals' }, { name: 'Yellow spot', at: [106, 0], side: 'right', more: 'here one sees best' }, { name: 'Optic nerve', at: [166, 62], side: 'right', more: 'to the brain' },
  ];
  const { tag, tone } = tags(sheet, s, names, { left: -190, right: 222, top: -112, bottom: 112, wide: 116 }, 'Retina');
  const nerve = tube(curve([[104, 40], [150, 60], [212, 74]]), 12);
  sheet.part(() => { for (const l of edge(melt(4, ball, nerve), [-160, -140, 206, 140])) for (const [x, y] of beads(l, 1, 8)) sheet.dot(x, y, x < -118 ? 0.6 : 1, tone(x < -118 ? 'Cornea' : 'White of the eye')); tag('White of the eye'); tag('Cornea'); });
  sheet.part(() => { body(sheet, cut((x, y) => ball(x, y) + 26, (x) => x + 58), box, { rim: 0, fill: 0.16, tone: 'soft' }); });
  sheet.part(() => { sheet.row(ring(0, 0, R - 11, R - 11, 0, 0.52, 1.98), { size: 0.5, tone: 'soft' }); sheet.row(ring(0, 0, R - 11, R - 11, 0, -1.98, 0.24), { size: 0.5, tone: 'soft' }); for (const [a, b] of [[0.54, 1.86], [-1.86, 0.22]]) sheet.row(ring(0, 0, R - 20, R - 20, 0, a, b), { size: 0.95, tone: tone('Retina') }); tag('Retina'); });
  sheet.part(() => { for (const y of [-6, 0, 6]) sheet.dot(107 - Math.abs(y) * 0.2, y, 1.25, tone('Yellow spot')); tag('Yellow spot'); });
  sheet.part(() => { for (const d of [-6, 0, 6]) sheet.row(curve([[112, 42 + d], [150, 60 + d], [208, 73 + d]]), { size: 0.55, tone: tone('Optic nerve'), flow: true }); tag('Optic nerve'); });
  sheet.part(() => {
    // The iris breathes: wider in the dark, narrower in the light.
    sheet.live([-112, -76, -88, 76], (t, put) => { const gap = 25 + 3 * Math.sin(t * 0.7); for (const side of [-1, 1]) for (let y = gap; y <= 62; y += 6.4) { put(-100 + (y - 40) * 0.1, side * y, 0.95, tone('Iris')); put(-93.4 + (y - 40) * 0.1, side * y, 0.7, tone('Iris')); } });
    tag('Iris'); tag('Pupil');
  });
  const lens = oval(-70, 0, 17, 42);
  sheet.part(() => { body(sheet, lens, [-96, -50, -44, 50], { rim: 0.8, every: 6.6, fill: 0.46, tone: tone('Lens') }); for (const side of [-1, 1]) for (const [x, y] of [[-70, 47], [-68, 60], [-76, 60]] as const) for (let k = 0; k <= 3; k++) sheet.dot(x + (k * (x + 70)) / 3, side * (45 + (k * (y - 45)) / 3 + 4), 0.42, 'soft'); tag('Lens'); });
  // Where the rays from something far away meet.
  const meet = s.sight === 'short' ? 52 : s.sight === 'long' ? 158 : 106;
  const back = (y: number): At => { const x = Math.min(106, Math.sqrt(Math.max(0, 108 ** 2 - y * y))); return [x, y]; };
  const rays = [-19, 0, 19].map((y): At[] => { const [a, b]: [At, At] = [[-142, y], [-70, y * 0.94]]; const end = back(b[1] * (1 - (106 + 70) / (meet + 70))); return [[-186, y], a, b, end]; });
  sheet.part(() => {
    for (const r of rays) sheet.row(r, { size: 0.3, tone: 'sea', every: 6.6 });
    sheet.live([-190, -30, 116, 30], (t, put) => rays.forEach((r, i) => { const at = along(r); for (let j = 0; j < 7; j++) { const k = (t * 0.32 + j / 7 + i * 0.02) % 1; for (let q = 0; q < 3; q++) put(...at(Math.max(0, k - q * 0.012)), (1.05 - q * 0.2) * during(k, 0, 0.06), 'sea'); } }));
  });
  const says = { normal: 'The rays meet on the retina: a sharp picture', short: 'Short-sighted: the rays meet in front of the retina, far things blur', long: 'Long-sighted: the rays would meet behind the retina, near things blur' }[s.sight];
  sheet.part(() => { if (s.sight === 'short') sheet.dot(meet, 0, 1.9, 'sea'); sheet.text(14, 172, says, { size: 16, weight: 640 }); });
  return sheet;
}

export function ear(s: MoreOf<'ear'>): Sheet {
  const sheet = new Sheet();
  const pen = onto(sheet);
  const lit = meant(s.mark, ['Ear canal', 'Eardrum', 'Ossicles', 'Semicircular canals', 'Cochlea', 'Auditory nerve', 'Ear tube', 'Outer ear'], 'Cochlea');
  const tone = (n: string, other: Tone = 'ink'): Tone => (n === lit ? 'sea' : other);
  const mark = (n: string) => ({ lit: n === lit });
  const shake = (t: number) => 2.2 * Math.sin(t * 9);
  sheet.part(() => {
    const shell = curve([[-196, -10], [-206, -34], [-222, -70], [-252, -92], [-286, -78], [-300, -34], [-290, 12], [-270, 46], [-256, 86], [-232, 98], [-214, 76], [-206, 42], [-196, 26]]);
    sheet.row(shell, { size: 0.98, every: 8, tone: tone('Outer ear') });
    sheet.row(curve([[-216, -34], [-236, -66], [-264, -66], [-278, -30], [-264, 10], [-246, 34], [-240, 66]]), { size: 0.6, tone: tone('Outer ear') });
    sheet.row(curve([[-206, -8], [-230, -24], [-248, -8], [-240, 16], [-218, 24]]), { size: 0.5, tone: tone('Outer ear') });
    pin(sheet, s, 'Outer ear', 'catches sound', [-258, 142], [-244, 97], mark('Outer ear'));
  });
  sheet.part(() => { sheet.row(curve([[-196, -10], [-150, -14], [-98, -10]]), { size: 0.8, tone: tone('Ear canal') }); sheet.row(curve([[-196, 26], [-150, 24], [-90, 32]]), { size: 0.8, tone: tone('Ear canal') }); pin(sheet, s, 'Ear canal', '', [-152, -72], [-146, -14], mark('Ear canal')); });
  sheet.part(() => { sheet.live([-106, -18, -76, 40], (t, put) => { for (let i = 0; i <= 8; i++) { const k = i / 8; put(-98 + 8 * k + shake(t) * Math.sin(k * Math.PI), -12 + 46 * k, 1.05, tone('Eardrum')); } }); pin(sheet, s, 'Eardrum', 'shakes with the sound', [-122, 98], [-93, 26], { ...mark('Eardrum'), wide: 90 }); });
  // The three smallest bones of the body, each pushing the next.
  sheet.part(() => {
    const bones = [...beads(curve([[-88, 14], [-76, -8], [-66, -22]]), 1.05, 5.6), ...round(7, 1, 5.4).map(([x, y, z]) => [x - 63, y - 26, z] as const), ...beads(curve([[-54, -26], [-42, -18], [-40, 2]]), 1.05, 5.6), ...beads([[-34, 4], [-22, -5], [-10, -6]], 0.82, 5.4), ...beads([[-34, 4], [-22, 12], [-10, 12]], 0.82, 5.4), ...beads([[-10, -9], [-10, 15]], 0.95, 5.4)];
    sheet.live([-100, -44, 0, 26], (t, put) => stamp(put, bones, 0.7 * shake(t), 0, tone('Ossicles')));
    pin(sheet, s, 'Ossicles', 'three tiny bones', [-66, -122], [-62, -34], { ...mark('Ossicles'), wide: 90 });
  });
  sheet.part(() => { for (const [cx, cy, rx, ry, a] of [[6, -46, 17, 30, -0.42], [54, -50, 17, 30, 0.42], [30, -22, 40, 9, 0]] as const) stamp(pen, beads(ring(0, 0, rx, ry), 0.74, 6.6), cx, cy, tone('Semicircular canals'), a); pin(sheet, s, 'Semicircular canals', 'sense of balance', [74, -124], [66, -76], mark('Semicircular canals')); });
  // A snail's shell: two and a half turns, getting narrower.
  const coil = Array.from({ length: 141 }, (_, i): At => { const k = i / 140; const a = 2.9 - k * 2.6 * TAU; const r = 60 * (1 - k) ** 0.8 + 5; return [64 + r * Math.cos(a), 42 + r * 0.94 * Math.sin(a)]; });
  const snail = tube(coil, (k) => 10.5 - 6 * k);
  sheet.part(() => { sheet.row([[-6, -6], [16, 4], [8, 22]], { size: 0.62, tone: tone('Cochlea') }); for (const l of edge(snail, [-20, -40, 150, 124], 4)) sheet.row(l, { size: 0.78, every: 6.6, tone: tone('Cochlea') }); pin(sheet, s, 'Cochlea', 'turns shaking into signals', [104, 150], [80, 102], { ...mark('Cochlea'), wide: 176 }); });
  sheet.part(() => { for (const d of [-9, -3, 3, 9]) sheet.row(curve([[122, 26 + d * 0.8], [164, 6 + d], [222, -4 + d * 1.2]]), { size: 0.62, tone: tone('Auditory nerve'), flow: true }); pin(sheet, s, 'Auditory nerve', 'to the brain', [204, 62], [196, 12], mark('Auditory nerve')); });
  sheet.part(() => { for (const d of [-6, 6]) sheet.row(curve([[-64 + d, 36], [-50 + d, 74], [-18 + d, 118], [4 + d, 160]]), { size: 0.6, tone: tone('Ear tube') }); pin(sheet, s, 'Ear tube', 'to the throat', [-70, 188], [-24, 116], mark('Ear tube')); });
  const run = along(coil);
  sheet.part(() => {
    sheet.live([-348, -60, 130, 120], (t, put) => {
      // Sound comes in as arcs, runs down the canal, and goes round the snail.
      for (let w = 0; w < 3; w++) { const k = (t * 0.4 + w / 3) % 1; const r = 92 - 74 * k; for (let j = -6; j <= 6; j++) { const a = Math.PI + j * 0.12; put(-216 + (r + 28) * Math.cos(a), 8 + (r + 28) * Math.sin(a), 0.95 * during(k, 0, 0.2) * (1 - during(k, 0.85, 1)), 'sea'); } }
      for (let j = 0; j < 5; j++) { const k = (t * 0.4 + j / 5) % 1; const x = mix([-206, 0], [-100, 0], k)[0]; for (let y = -4; y <= 20; y += 6) put(x + 4 * Math.cos(y / 14 - 0.6), y, 0.85 * during(k, 0, 0.2) * (1 - during(k, 0.85, 1)), 'sea'); }
      for (let j = 0; j < 26; j++) { const k = (t * 0.22 + j / 26) % 1; put(...run(k), 1.25 * (1 - 0.5 * k), lit === 'Cochlea' ? 'ink' : 'sea'); }
    });
    if (s.labels) sheet.text(-338, -84, 'Sound', { size: 15, weight: 640 });
  });
  return sheet;
}

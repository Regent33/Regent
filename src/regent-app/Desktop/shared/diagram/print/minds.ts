// Inside a model: one neuron, a text in tokens, attention, the layers of a
// transformer, the next word, a filter over a picture, and noise that clears up.
import type { MoreOf } from '../kinds';
import { ACTIVATE, convolve, softmax } from '../learning';
import { bezier, number, width, wrap } from './lines';
import { about } from './mechanics';
import { type At, clamp, Sheet, type Tone } from './press';

export function neuron(s: MoreOf<'neuron'>): Sheet {
  const sheet = new Sheet();
  const n = s.inputs.length;
  const sum = s.inputs.reduce((a, i) => a + i.value * i.weight, s.bias);
  const out = ACTIVATE[s.activation](sum);
  const top = Math.max(...s.inputs.map((i) => Math.abs(i.weight)), 1e-9);
  const y = (i: number) => (i - (n - 1) / 2) * 70;
  sheet.part(() => { sheet.disc(320, 0, 58, { strong: 0.9, soft: 14 }); sheet.chip(320, 0, 78, 46, { reach: 6, strong: 0.2 }); sheet.lines(320, 0, ['Sum', about(sum)], { size: 17, weight: 680 }); });
  s.inputs.forEach((p, i) => sheet.part(() => {
    if (p.name !== '') sheet.text(-34, y(i), p.name, { size: 16, weight: 620, anchor: 'end' });
    sheet.chip(0, y(i), 48, 36, { reach: 18 });
    sheet.text(0, y(i), about(p.value), { size: 16, weight: 640, clear: false });
    sheet.row(bezier([38, y(i)], [130, y(i)], [180, y(i) * 0.3], [250, y(i) * 0.22], 50), { size: 0.24 + 0.66 * (Math.abs(p.weight) / top), tone: p.weight >= 0 ? 'sea' : 'ink', flow: true });
    sheet.text(104, y(i) - 15, `× ${about(p.weight)}`, { size: 15, weight: 620 });
  }));
  if (s.bias !== 0) sheet.part(() => { sheet.row([[320, y(n - 1) + 62], [320, 72]], { size: 0.4, tone: 'soft', arrow: true }); sheet.text(320, y(n - 1) + 82, `Bias ${about(s.bias)}`, { size: 15, weight: 620 }); });
  sheet.part(() => {
    sheet.row([[388, 0], [440, 0]], { size: 0.6, tone: 'sea', arrow: true });
    // The bend it goes through, with the place where this one stands.
    const f = ACTIVATE[s.activation];
    const [a, b] = [f(-3), f(3)];
    const at = (v: number): At => [504 + (clamp(v, -3, 3) / 3) * 44, 26 - ((f(clamp(v, -3, 3)) - a) / (b - a || 1)) * 52];
    sheet.row(Array.from({ length: 49 }, (_, k) => at(-3 + k / 8)), { size: 0.5, every: 6 });
    sheet.dot(...at(sum), 1.8, 'sea');
    sheet.text(504, 54, s.activation, { size: 14, tone: 'soft' });
    sheet.row([[568, 0], [620, 0]], { size: 0.6, tone: 'sea', arrow: true });
  });
  sheet.part(() => { sheet.chip(676, 0, 84, 48, { fill: 'sea' }); sheet.text(676, 0, about(out), { size: 20, weight: 680, tone: 'paper', clear: false }); });
  return sheet;
}

export function tokens(s: MoreOf<'tokens'>): Sheet {
  const sheet = new Sheet();
  let [x, y] = [0, 0];
  s.pieces.forEach((p, i) => sheet.part(() => {
    const w = Math.max(30, width(p, 18, 600) + 24);
    if (x + w > 660) [x, y] = [0, y + 78];
    sheet.chip(x + w / 2, y, w, 38, { r: 11, reach: 13, strong: 0.7, tone: i % 2 === 0 ? 'sea' : 'ink' });
    sheet.text(x + w / 2, y, p, { size: 18, weight: 600, clear: false });
    sheet.text(x + w / 2, y + 34, String(i + 1), { size: 12, tone: 'soft' });
    x += w + 14;
  }));
  const letters = s.pieces.join('').length;
  sheet.part(() => sheet.text(0, y + 78, `${s.pieces.length} tokens for ${letters} letters`, { size: 18, weight: 640, anchor: 'start' }));
  return sheet;
}

/** Every word looks at the others, one after the other; the thicker, the more it matters. */
export function attention(s: MoreOf<'attention'>): Sheet {
  const sheet = new Sheet();
  const n = s.words.length;
  const wide = s.words.map((w) => width(w, 19, 620) + 26);
  const mid = wide.map((w, i) => wide.slice(0, i).reduce((a, b) => a + b, 0) + w / 2);
  // One row of weights is for the word in focus, several are one for each word.
  const one = s.weights.filter((r) => r.length > 1).length === 1;
  const focus = clamp(Math.round(s.focus ?? s.weights.findIndex((r) => r.length > 1)), 0, n - 1);
  const rows = one ? new Map([[focus, s.weights.find((r) => r.length > 1)!]]) : new Map(s.weights.flatMap((r, i) => (r.length > 1 && i < n ? [[i, r] as const] : [])));
  const turns = [...rows.keys()];
  const first = Math.max(0, turns.indexOf(focus));
  const arc = (a: number, b: number): At[] => { const far = Math.abs(a - b); return bezier([a, -22], [a, -30 - far * 0.42], [b, -30 - far * 0.42], [b, -22], Math.max(16, Math.round(far / 5))); };
  const high = Math.max(...turns.flatMap((i) => mid.map((m) => Math.abs(m - mid[i])))) * 0.32 + 30;
  s.words.forEach((w, i) => sheet.part(() => { sheet.text(mid[i], 0, w, { size: 19, weight: 620 }); }));
  sheet.part(() => sheet.live([0, -high, mid[n - 1] + wide[n - 1] / 2, 30], (t, pen) => {
    const turn = turns[(first + Math.floor(t / 2.4)) % turns.length];
    const show = turns.length === 1 ? 1 : clamp(Math.min(t % 2.4, 2.4 - (t % 2.4)) * 4 + (t < 0.6 ? 1 : 0));
    const row = rows.get(turn)!;
    const top = Math.max(...row, 1e-9);
    for (let a = -wide[turn] / 2 + 8; a <= wide[turn] / 2 - 8; a += 8) pen(mid[turn] + a, 20, 0.85 * show, 'sea');
    row.slice(0, n).forEach((v, i) => {
      if (i === turn || v / top < 0.04) return;
      const k = v / top;
      const line = arc(mid[turn], mid[i]);
      line.forEach(([x, y], j) => pen(x, y, show * (0.14 + 0.76 * k) * (1 + 0.5 * Math.max(0, Math.sin(t * 5 - j * 0.42)) * k), k > 0.6 ? 'sea' : 'ink'));
      for (let a = -wide[i] / 2 + 10; a <= wide[i] / 2 - 10; a += 8) pen(mid[i] + a, 20, show * k * 0.8, 'ink');
    });
  }));
  return sheet;
}

export function transformer(s: MoreOf<'transformer'>): Sheet {
  const sheet = new Sheet();
  const W = 330;
  const wide = s.words.map((w) => width(w, 16, 600) + 26);
  const all = wide.reduce((a, b) => a + b + 10, -10);
  const mids = wide.map((w, i) => -all / 2 + wide.slice(0, i).reduce((a, b) => a + b + 10, 0) + w / 2);
  const plate = (y: number, name: string, more: string, tone: Tone) => sheet.part(() => { sheet.chip(0, y, W, 52, { reach: 18, strong: 0.7, tone }); sheet.text(0, y - 9, name, { size: 17, weight: 650, clear: false }); sheet.text(0, y + 12, more, { size: 13, tone: 'soft', clear: false }); });
  const up = (from: number, to: number) => sheet.part(() => { for (const x of mids) sheet.row([[x * 0.9, from], [x * 0.9, to]], { size: 0.36, tone: 'sea', flow: true, every: 7 }); });
  sheet.part(() => s.words.forEach((w, i) => { sheet.chip(mids[i], 0, wide[i], 34, { reach: 12 }); sheet.text(mids[i], 0, w, { size: 16, weight: 600, clear: false }); }));
  up(-30, -60);
  plate(-102, 'Words become numbers', 'each one with its place in the row', 'ink');
  up(-142, -178);
  plate(-220, 'Attention', 'every word looks at the others', 'sea');
  up(-260, -284);
  plate(-324, 'Thinking', 'about each word by itself', 'ink');
  sheet.part(() => {
    // What comes in is also led past both, so nothing gets lost.
    sheet.row([[W / 2 + 30, -178], [W / 2 + 52, -178], [W / 2 + 52, -366], [W / 2 + 30, -366]], { size: 0.4, tone: 'soft', flow: true });
    sheet.text(W / 2 + 68, -272, `${number(s.layers)} times`, { size: 17, weight: 660, anchor: 'start' });
    sheet.text(W / 2 + 68, -250, 'one after the other', { size: 13, tone: 'soft', anchor: 'start' });
  });
  up(-364, -392);
  plate(-434, 'Chances', 'for every word there is', 'ink');
  sheet.part(() => { sheet.row([[0, -474], [0, -508]], { size: 0.6, tone: 'sea', arrow: true }); const w = width(s.next, 19, 660) + 40; sheet.chip(0, -540, w, 40, { fill: 'sea' }); sheet.text(0, -540, s.next, { size: 19, weight: 660, tone: 'paper', clear: false }); });
  return sheet;
}

export function nextword(s: MoreOf<'nextword'>): Sheet {
  const sheet = new Sheet();
  const v = s.words.map((w) => w.score);
  // Chances that add up to about one, or raw scores.
  const all = v.reduce((a, b) => a + b, 0);
  const chances = v.every((x) => x >= 0) && (Math.abs(all - 1) < 0.25 || Math.abs(all - 100) < 25);
  const p = softmax(chances ? v.map((x) => Math.log(Math.max(x / all, 1e-6))) : v, s.temperature);
  const rows = s.words.map((w, i) => ({ word: w.word, p: p[i] })).sort((a, b) => b.p - a.p);
  const [W, left] = [330, Math.max(...rows.map((r) => width(r.word, 18, 620))) + 18];
  if (s.prompt !== '') sheet.part(() => wrap(`${s.prompt} …`, 440, 19, 2, 600).forEach((l, i, a) => sheet.text(0, -54 - (a.length - 1 - i) * 25, l, { size: 19, weight: 600, anchor: 'start' })));
  rows.forEach((r, i) => sheet.part(() => {
    const y = i * 44;
    sheet.text(left - 12, y, r.word, { size: 18, weight: i === 0 ? 680 : 560, anchor: 'end' });
    sheet.field([left, y - 12, left + W, y + 12], (x) => (x < left + 8 + r.p * (W - 8) ? 0.42 + 0.52 * clamp((x - left) / Math.max(r.p * W, 1)) : 0), i === 0 ? 'sea' : 'ink');
    sheet.text(left + 22 + r.p * W, y, `${Math.round(r.p * 1000) / 10}%`, { size: 16, weight: 640, anchor: 'start' });
  }));
  // It draws lots: the likely ones come up more often.
  sheet.part(() => sheet.live([left - 6, -14, left, rows.length * 44], (t, pen) => { let q = (Math.sin(Math.floor(t / 0.9) * 78.233) * 43758.5453) % 1; if (q < 0) q += 1; let i = 0; while (i < rows.length - 1 && q > rows[i].p) q -= rows[i++].p; for (const d of [-8, 0, 8]) pen(left - 4, i * 44 + d, 0.95 * clamp(3 - (t % 0.9) * 3), 'sea'); }));
  sheet.part(() => sheet.text(0, rows.length * 44 + 22, s.temperature < 0.6 ? `Temperature ${s.temperature}: it nearly always takes the first` : s.temperature > 1.3 ? `Temperature ${s.temperature}: it tries unlikely words too` : `Temperature ${s.temperature}`, { size: 16, tone: 'soft', anchor: 'start' }));
  return sheet;
}

export function convolution(s: MoreOf<'convolution'>): Sheet {
  const sheet = new Sheet();
  const out = convolve(s.image, s.filter.filter((_, i) => i < s.image.length).map((r) => r.slice(0, s.image[0].length)));
  const C = 40;
  const [fh, fw] = [Math.min(s.filter.length, s.image.length), Math.min(s.filter[0].length, s.image[0].length)];
  const [ih, iw, oh, ow] = [s.image.length, s.image[0].length, out.length, out[0].length];
  const H = ih * C;
  const block = (all: readonly (readonly number[])[], left: number, top: number, name: string) => {
    const most = Math.max(...all.flat().map(Math.abs), 1e-9);
    all.forEach((row, y) => sheet.part(() => row.forEach((v, x) => { const k = Math.abs(v) / most; for (const a of [-12, -4, 4, 12]) for (const b of [-12, -4, 4, 12]) sheet.dot(left + (x + 0.5) * C + a, top + (y + 0.5) * C + b, 0.12 + 0.84 * k, v < 0 ? 'sea' : 'ink'); })));
    sheet.part(() => sheet.text(left + (all[0].length * C) / 2, top + all.length * C + 24, name, { size: 16, weight: 640 }));
  };
  const [fx, ox] = [iw * C + 70, iw * C + 70 + fw * C + 80];
  block(s.image, 0, 0, 'Picture');
  const ft = (H - fh * C) / 2;
  s.filter.slice(0, fh).forEach((row, y) => sheet.part(() => row.slice(0, fw).forEach((v, x) => { sheet.chip(fx + (x + 0.5) * C, ft + (y + 0.5) * C, C - 10, C - 10, { r: 8, reach: 5, strong: 0.55 }); sheet.text(fx + (x + 0.5) * C, ft + (y + 0.5) * C, number(v), { size: 15, weight: 640, clear: false, tone: v < 0 ? 'sea' : 'ink' }); })));
  sheet.part(() => { sheet.text(fx + (fw * C) / 2, ft + fh * C + 24, 'Filter', { size: 16, weight: 640 }); sheet.text(fx - 35, H / 2, '×', { size: 24 }); sheet.text(ox - 40, H / 2, '=', { size: 24 }); });
  const ot = (H - oh * C) / 2;
  block(out, ox, ot, s.name || 'What it finds');
  sheet.part(() => sheet.live([-4, -4, ox + ow * C + 4, H + 4], (t, pen) => {
    const k = Math.floor(t / 0.42) % (ow * oh);
    const [x, y] = [k % ow, Math.floor(k / ow)];
    const ring = (l: number, u: number, w: number, h: number) => { for (let a = 0; a <= w; a += 8) for (const b of [0, h]) pen(l + a, u + b, 0.8, 'sea'); for (let b = 8; b < h; b += 8) for (const a of [0, w]) pen(l + a, u + b, 0.8, 'sea'); };
    ring(x * C, y * C, fw * C, fh * C);
    ring(ox + x * C, ot + y * C, C, C);
  }));
  return sheet;
}

type Inside = (x: number, y: number) => boolean;
const ball = (cx: number, cy: number, r: number): Inside => (x, y) => Math.hypot(x - cx, y - cy) < r;
/** x to the right and y up, both from -1 to 1. */
const SHAPES: Record<MoreOf<'diffusion'>['shape'], Inside> = {
  heart: (x, y) => { const [a, b] = [x * 1.22, y * 1.16 + 0.14]; return (a * a + b * b - 0.72) ** 3 - a * a * b ** 3 < 0; },
  star: (x, y) => { const a = Math.atan2(x, y); const k = Math.abs(((((a * 5) / (2 * Math.PI)) % 1) + 1.5) % 1 - 0.5) * 2; return Math.hypot(x, y) < 0.4 + 0.55 * k ** 1.25; },
  moon: (x, y) => ball(0, 0, 0.88)(x, y) && !ball(0.42, 0.2, 0.74)(x, y),
  house: (x, y) => (Math.abs(x) < 0.62 && y > -0.82 && y < 0.1 && !(Math.abs(x) < 0.17 && y < -0.3)) || (y >= 0.1 && y < 0.86 - Math.abs(x) * 0.92) || (x > 0.38 && x < 0.56 && y > 0.1 && y < 0.76),
  tree: (x, y) => (Math.abs(x) < 0.1 && y > -0.9 && y < -0.5) || [[-0.5, 0.74], [-0.08, 0.56], [0.32, 0.4]].some(([b, w]) => y > b && y < b + 0.58 && Math.abs(x) < w * (1 - (y - b) / 0.62)),
  smile: (x, y) => ball(0, 0, 0.9)(x, y) && !ball(-0.32, 0.26, 0.13)(x, y) && !ball(0.32, 0.26, 0.13)(x, y) && !(y < -0.1 && ball(0, -0.02, 0.58)(x, y) && !ball(0, 0.08, 0.5)(x, y)),
  cat: (x, y) => (ball(0, -0.12, 0.7)(x, y) || (y > 0.2 && y < 0.92 - Math.abs(Math.abs(x) - 0.44) * 2.1 && Math.abs(Math.abs(x) - 0.44) < 0.3)) && !ball(-0.27, 0, 0.1)(x, y) && !ball(0.27, 0, 0.1)(x, y) && !(Math.abs(x) < 0.08 - (-0.2 - y) * 0.5 && y < -0.2 && y > -0.32),
  flower: (x, y) => (Math.hypot(x, y - 0.24) < 0.36 + 0.24 * Math.cos(6 * Math.atan2(y - 0.24, x)) && !ball(0, 0.24, 0.12)(x, y)) || (Math.abs(x) < 0.045 && y < 0 && y > -0.94) || ball(0.24, -0.56, 0.17)(x, y),
};
/** From noise to a picture, a little clearer with every step, again and again. */
export function diffusion(s: MoreOf<'diffusion'>): Sheet {
  const sheet = new Sheet();
  const R = 176;
  const inside = SHAPES[s.shape];
  const dots: { x: number; y: number; on: boolean; noise: number }[] = [];
  for (let y = -R; y <= R; y += 8) for (let x = -R; x <= R; x += 8) { const n = Math.abs(Math.sin(x * 12.9898 + y * 78.233) * 43758.5453) % 1; dots.push({ x, y, on: inside(x / R, -y / R), noise: n }); }
  const LOOP = 7;
  /** How clear it is, from 0 to 1; it rests when it is done. A still picture shows it half way. */
  const clear = (t: number) => (t === 0.6 ? 0.55 : clamp((t % LOOP) / 4.6));
  sheet.part(() => sheet.live([-R - 4, -R - 4, R + 4, R + 4], (t, pen) => {
    const k = clear(t);
    const q = k * k * (3 - 2 * k);
    const tick = Math.floor(t * 12);
    for (const d of dots) {
      const flick = Math.abs(Math.sin((d.noise * 1e3 + tick) * 1.37)) ** 2;
      const size = (1 - q) * (0.1 + 0.8 * flick) + q * (d.on ? 0.95 : 0.1);
      pen(d.x, d.y, size, d.on && q > 0.32 + d.noise * 0.4 ? 'sea' : 'ink');
    }
  }));
  sheet.part(() => {
    sheet.text(-R, R + 34, 'Noise', { size: 15, weight: 620, anchor: 'start' });
    sheet.text(R, R + 34, 'Picture', { size: 15, weight: 620, anchor: 'end' });
    sheet.row([[-R + 60, R + 34], [R - 70, R + 34]], { size: 0.26, tone: 'soft', every: 8 });
    sheet.live([-R, R + 20, R, R + 46], (t, pen) => { const x = -R + 60 + clear(t) * (2 * R - 130); pen(x, R + 34, 1.7, 'sea'); });
  });
  if (s.prompt !== '') sheet.part(() => sheet.lines(0, -R - 38, wrap(`"${s.prompt}"`, 420, 18, 2, 620), { size: 18, weight: 620 }));
  return sheet;
}

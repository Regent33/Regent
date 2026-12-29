// Many of a kind: hunters and hunted, growth until a place is full, an illness
// that goes round, and a trait that wins. Every curve is worked out, and the
// crowd beside it does what the curve says.
import type { MoreOf } from '../../kinds';
import { chosen, filling, hunt, spread } from '../../living';
import { frame, room } from '../axes';
import { number, wrap } from '../lines';
import { type At, clamp, type Pen, Sheet, type Tone } from '../press';
import { beads, blob, curve, drift, during, type Grains, noise, onto, ring, round, stamp, TAU } from './shapes';
import { note } from './tags';

const at = <T>(all: readonly T[], k: number): T => all[Math.min(all.length - 1, Math.max(0, Math.round(k * (all.length - 1))))];
/** A dot that runs along a curve, with a short tail. */
const head = (put: Pen, place: (k: number) => At, k: number, tone: Tone, size = 2) => { for (let j = 0; j < 8; j++) put(...place(Math.max(0, k - j * 0.006)), size - j * 0.2, tone); };

export function predatorprey(s: MoreOf<'predatorprey'>): Sheet {
  const sheet = new Sheet();
  const rates = { birth: s.birth, eaten: s.eaten ?? s.birth / Math.max(1e-9, s.hunter.start * 1.7), gain: s.gain ?? s.death / Math.max(1e-9, s.prey.start * 1.25), death: s.death };
  const time = Math.min(400, (3.1 * TAU) / Math.sqrt(rates.birth * rates.death));
  const all = hunt(s.prey.start, s.hunter.start, rates, time, 300);
  const top = Math.max(...all.flat());
  const f = frame(sheet, [0, time], room([0, top], true), { w: 480, h: 280, xName: s.time, yName: 'how many' });
  const place = (i: 0 | 1) => (k: number): At => [f.x(k * time), f.y(at(all, k)[i])];
  [s.prey, s.hunter].forEach((it, i) => sheet.part(() => {
    const tone: Tone = i === 0 ? 'ink' : 'sea';
    const line = all.map((_, j) => place(i as 0 | 1)(j / (all.length - 1)));
    sheet.row(line, { size: 0.72, tone, every: 7 });
    const peak = all.slice(0, 200).reduce((b, v, j) => (v[i] > all[b][i] ? j : b), 0);
    sheet.text(line[peak][0], line[peak][1] - 18, it.name, { size: 16, weight: 670, tone });
  }));
  // The same as a herd in a field, as many as there are at that moment.
  const [l, r, t0, b] = [526, 688, 20, 270];
  const still = Array.from({ length: 74 }, (_, i): At => [l + (r - l) * noise(i, 1), t0 + (b - t0) * noise(i, 2)]);
  const best = [Math.max(...all.map((v) => v[0])), Math.max(...all.map((v) => v[1]))];
  sheet.part(() => {
    sheet.row([[l - 14, t0 - 14], [r + 14, t0 - 14], [r + 14, b + 14], [l - 14, b + 14], [l - 14, t0 - 14]], { size: 0.3, tone: 'soft' });
    sheet.live([l - 14, 0, r + 14, b + 14], (t, put) => {
      const k = ((t + 2.4) % 18) / 18;
      const [x, y] = at(all, k);
      still.forEach((p, i) => { const hunter = i >= 56; const many = hunter ? (y / best[1]) * 18 : (x / best[0]) * 56; const show = clamp(many - (hunter ? i - 56 : i) + 0.5); if (show < 0.03) return; const [dx, dy] = drift(i, t * (hunter ? 1.6 : 1), 8); if (hunter) stamp(put, round(5.4, 1, 5), p[0] + dx, p[1] + dy, 'sea', 0, 1, show); else { put(p[0] + dx, p[1] + dy, 1.35 * show, 'ink'); } });
      put(l - 14, t0, 0.01);
    });
    note(sheet, (l + r) / 2, b + 34, 'the same as a herd in a field', 190);
  });
  sheet.part(() => sheet.live([0, 0, f.w, f.h], (t, put) => { const k = ((t + 2.4) % 18) / 18; head(put, place(0), k, 'ink'); head(put, place(1), k, 'sea'); }));
  sheet.part(() => note(sheet, 340, 358, `More ${s.prey.name.toLowerCase()} feed more ${s.hunter.name.toLowerCase()}; then the ${s.prey.name.toLowerCase()} get few, and the ${s.hunter.name.toLowerCase()} starve`, 660, { size: 17, weight: 640, tone: 'ink' }));
  return sheet;
}

export function logistic(s: MoreOf<'logistic'>): Sheet {
  const sheet = new Sheet();
  const start = Math.min(s.start, s.limit * 0.98);
  const long = Math.min(1e6, (Math.log((s.limit - start) / start) + 5) / s.rate);
  const f = frame(sheet, [0, Math.max(long, 1e-6)], [0, s.limit * 1.18], { w: 430, h: 290, xName: s.time, yName: s.name });
  const grown = (t: number) => filling(start, s.rate, s.limit, t);
  const place = (k: number): At => [f.x(k * long), f.y(grown(k * long))];
  sheet.part(() => { sheet.row([[0, f.y(s.limit)], [430, f.y(s.limit)]], { size: 0.42, tone: 'soft', every: 9 }); sheet.text(430, f.y(s.limit) - 16, `Room for ${number(s.limit)}`, { size: 15, weight: 620, anchor: 'end' }); });
  sheet.part(() => {
    // Without a limit it would go on like this.
    const free: At[] = [];
    for (let i = 0; i <= 200; i++) { const [t, v] = [(i / 200) * long, start * Math.exp((s.rate * i * long) / 200)]; if (v > s.limit * 1.16) break; free.push([f.x(t), f.y(v)]); }
    if (free.length > 2) { sheet.row(free, { size: 0.4, tone: 'soft', every: 9 }); const [ex, ey] = free.find((p) => p[1] <= f.y(s.limit * 0.62)) ?? free[free.length - 1]; const near = ex < 170; sheet.text(near ? free[free.length - 1][0] + 12 : ex - 14, near ? free[free.length - 1][1] : ey, 'if nothing held it back', { size: 13, tone: 'soft', anchor: near ? 'start' : 'end' }); }
  });
  sheet.part(() => sheet.row(Array.from({ length: 121 }, (_, i) => place(i / 120)), { size: 0.86, tone: 'sea', every: 7 }));
  const half = Math.max(0, Math.log((s.limit - start) / start) / s.rate);
  if (half > 0) sheet.part(() => { sheet.dot(f.x(half), f.y(s.limit / 2), 1.8); sheet.text(f.x(half) + 16, f.y(s.limit / 2) + 4, 'fastest here', { size: 14, weight: 620, anchor: 'start' }); });
  // A dish that fills up: they divide next to each other until it is full.
  const [cx, cy, R] = [580, 146, 94];
  const spots = Array.from({ length: 300 }, (_, i): At => { const r = (R - 12) * Math.sqrt((i + 0.5) / 300); return [cx + r * Math.cos(i * 2.39996), cy + r * Math.sin(i * 2.39996)]; });
  sheet.part(() => {
    sheet.row(ring(cx, cy, R), { size: 0.92, every: 8 }); sheet.row(ring(cx, cy, R + 9), { size: 0.4, every: 8, tone: 'soft' });
    sheet.live([cx - R, cy - R, cx + R, cy + R], (t, put) => { const share = grown((((t + 4) % 12) / 10.4) * long) / s.limit; const many = Math.max(1, share * 300); spots.forEach(([x, y], i) => { if (i > many) return; const [dx, dy] = drift(i, t, 0.9); put(x + dx, y + dy, 1.12 * clamp(many - i + 0.4), 'sea'); }); });
    note(sheet, cx, cy + R + 30, 'fuller and fuller, slower and slower', 220);
  });
  sheet.part(() => sheet.live([0, f.y(s.limit) - 6, 446, 294], (t, put) => head(put, place, Math.min(1, ((t + 4) % 12) / 10.4), 'ink')));
  return sheet;
}

export function epidemic(s: MoreOf<'epidemic'>): Sheet {
  const sheet = new Sheet();
  const spreading = s.r * (1 - s.immune);
  const first = 0.002 * (1 - s.immune);
  // As long as it takes until hardly anyone is ill any more.
  const ahead = spread(first, spreading, s.days, s.days * 160, 400);
  const last = ahead.reduce((b, v, j) => (v[1] > Math.max(0.002, first * 0.4) ? j : b), 0);
  const time = Math.max(s.days * 6, (last / 400) * s.days * 160 * 1.12);
  const all = spread(first, spreading, s.days, time, 300).map(([a, b, c]) => { const k = 1 - s.immune; return [a * k, b * k, c * k + s.immune] as const; });
  const f = frame(sheet, [0, time], [0, 100], { w: 400, h: 290, xName: 'days', yName: '% of all people' });
  const place = (i: 0 | 1 | 2) => (k: number): At => [f.x(k * time), f.y(at(all, k)[i] * 100)];
  const lines = ([0, 1, 2] as const).map((i) => all.map((_, j) => place(i)(j / (all.length - 1))));
  const worst = all.reduce((b, v, j) => (v[1] > all[b][1] ? j : b), 0);
  sheet.part(() => sheet.field([0, 0, 400, 288], (x, y) => { const v = f.y(at(all, x / 400)[1] * 100); return y > v + 6 ? 0.42 : 0; }, 'sea'));
  const names: readonly (readonly [string, number, number, 'start' | 'middle' | 'end', Tone])[] = [['Can catch it', 408, clamp(lines[0][300][1], 14, 276), 'start', 'soft'], ['Ill now', lines[1][worst][0], lines[1][worst][1] - 18, 'middle', 'sea'], ['Over it', 408, clamp(lines[2][300][1], 14, 276), 'start', 'ink']];
  const close = Math.abs(names[0][2] - names[2][2]) < 20 ? (names[0][2] <= names[2][2] ? -10 : 10) : 0;
  names.forEach(([name, x, y, anchor, tone], i) => sheet.part(() => { sheet.row(lines[i], { size: i === 1 ? 0.92 : 0.66, tone, every: 7 }); sheet.text(x, y + (i === 0 ? close : i === 2 ? -close : 0), name, { size: 15, weight: 650, anchor, tone: tone === 'soft' ? 'soft' : tone }); }));
  // The same people, one dot each: it jumps from neighbour to neighbour.
  const [cols, rows, l, t0] = [13, 20, 520, 10];
  const people = Array.from({ length: cols * rows }, (_, i): At => [l + (i % cols) * 13, t0 + Math.floor(i / cols) * 13.6]);
  const mid = people[Math.floor((rows / 2) * cols + cols / 2)];
  const order = people.map((p, i) => ({ i, far: Math.hypot(p[0] - mid[0], p[1] - mid[1]) + 70 * noise(i, 3) })).sort((a, b) => a.far - b.far);
  const rank = people.map(() => 0);
  order.forEach(({ i }, k) => { rank[i] = (k + 0.5) / people.length; });
  // Who was immune before is spread among all.
  const safe = people.map((_, i) => noise(i, 9) < s.immune);
  const open = Math.max(1e-6, 1 - s.immune);
  sheet.part(() => {
    sheet.live([l - 6, t0 - 6, l + cols * 13, t0 + rows * 13.6], (t, put) => { const v = at(all, Math.min(1, ((t + 4.4) % 14) / 12)); const [had, over] = [1 - v[0] / open, (v[2] - s.immune) / open]; people.forEach(([x, y], i) => { const [ill, well] = [rank[i] < had, rank[i] < over]; put(x, y, safe[i] ? 0.62 : ill && !well ? 1.42 : well ? 0.95 : 0.62, safe[i] || well ? 'ink' : ill ? 'sea' : 'soft'); }); });
  });
  sheet.part(() => sheet.live([0, 0, 406, 292], (t, put) => { const k = Math.min(1, ((t + 4.4) % 14) / 12); head(put, place(1), k, 'sea', 2.2); }));
  const [peak, end] = [all[worst][1] * 100, (all[300][2] - s.immune) * 100];
  const stop = Math.max(0, (1 - 1 / s.r) * 100);
  sheet.part(() => {
    sheet.text(330, 356, spreading <= 1 ? 'Each one infects less than one other: it dies out' : `At the worst ${Math.round(peak)}% are ill at once, in the end ${Math.round(end)}% had it`, { size: 17, weight: 650 });
    if (s.r > 1) sheet.text(330, 381, `With R at ${number(s.r)}, it stops growing once ${Math.round(stop)}% are immune`, { size: 14, tone: 'soft' });
  });
  return sheet;
}

/** A moth with open wings, seen from above: full of dots when it is dark, only an outline when it is light. */
const WINGS = [curve([[2.5, -3], [12, -13], [22, -13], [19, -3], [9, 2]], true), curve([[3, 3], [12, 3], [15, 10], [8, 14], [3.5, 9]], true)];
const FAINT: Grains = [...WINGS.flatMap((w) => [-1, 1].flatMap((side) => beads(w, 0.56, 5.8).map(([x, y, z]) => [side * x, y, z] as const))), ...[-4, 1, 6, 11].map((y) => [0, y, 0.62] as const)];
const MOTH: Grains = [...FAINT.map(([x, y]) => [x, y, 0.72] as const), ...WINGS.flatMap((w) => { const f = blob(w); const out: Grains = []; for (let x = 4; x < 24; x += 5.4) for (let y = -11; y < 14; y += 5.4) if (f(x, y) < -2.4) out.push([x, y, 0.7], [-x, y, 0.7]); return out; })];
export function selection(s: MoreOf<'selection'>): Sheet {
  const sheet = new Sheet();
  const share = chosen(s.share / 100, s.better, Math.round(s.rounds));
  const n = Math.round(s.rounds);
  const shown = [...new Set([0, 1, 2, 3].map((i) => Math.round((i * n) / 3)))];
  const [cols, rows, W, H] = [3, 4, 184, 38];
  const says = (g: number) => `${Math.round(share[g] * 100)}% ${s.trait}`;
  const tall = Math.max(...shown.map((g) => wrap(says(g), W - 14, 17, 2, 680).length));
  shown.forEach((g, k) => sheet.part(() => {
    const x0 = (k - (shown.length - 1) / 2) * W;
    const many = cols * rows;
    const own = Math.round(share[g] * many);
    // The same places every time, so one sees who was replaced.
    const order = Array.from({ length: many }, (_, i) => i).sort((a, b) => noise(a, 5) - noise(b, 5));
    const wins = new Set(order.slice(0, own));
    const spot = (i: number): At => [x0 + ((i % cols) - 1) * 52, 8 + Math.floor(i / cols) * H];
    // Most of them sit still; those that flutter or get eaten move.
    const lively = (i: number) => (wins.has(i) ? i % 3 === k % 3 : k < shown.length - 1 && noise(i, k + 11) < 0.55);
    for (let i = 0; i < many; i++) if (!lively(i)) stamp(onto(sheet), wins.has(i) ? MOTH : FAINT, ...spot(i), wins.has(i) ? 'sea' : 'ink', 0.25 * Math.sin(i * 2));
    sheet.live([x0 - 78, -14, x0 + 78, rows * H], (t, put) => { for (let i = 0; i < many; i++) { if (!lively(i)) continue; const [x, y] = spot(i); const [dx, dy] = drift(i + k * 20, t, 1.6); const win = wins.has(i); const turn = 0.25 * Math.sin(t * 0.8 + i * 2); const beat = 0.92 + 0.08 * Math.sin(t * 5 + i);
      // Those who stand out are taken more often.
      const eaten = !win ? during((t * 0.25 + noise(i, 7)) % 1, 0.72, 0.86) : 0;
      stamp(put, win ? MOTH : FAINT, x + dx, y + dy, win ? 'sea' : 'ink', turn, beat, 1 - eaten); } });
    wrap(says(g), W - 14, 17, 2, 680).forEach((l, i) => sheet.text(x0, rows * H + 18 + i * 20, l, { size: 17, weight: 680, tone: 'sea' }));
    sheet.text(x0, rows * H + 20 + tall * 20, g === 0 ? 'at the start' : `after ${g} ${g === 1 ? 'generation' : 'generations'}`, { size: 13, tone: 'soft' });
  }));
  for (let k = 1; k < shown.length; k++) sheet.part(() => { const x = (k - shown.length / 2) * W; sheet.row([[x - 8, 66], [x + 10, 66]], { size: 0.6, arrow: true }); });
  // How it went, generation by generation.
  const [w, h, top] = [shown.length * W - 60, 96, rows * H + 56 + tall * 20];
  const place = (i: number): At => [-w / 2 + (i / n) * w, top + h * (1 - share[i])];
  sheet.part(() => {
    sheet.field([-w / 2, top, w / 2, top + h], (x, y) => { const k = clamp((x + w / 2) / w) * n; const i = Math.min(n - 1, Math.floor(k)); const v = share[i] + (share[i + 1] - share[i]) * (k - i); return y > top + h * (1 - v) + 6 ? 0.42 : 0; }, 'sea');
    sheet.row([[-w / 2, top + h + 4], [w / 2, top + h + 4]], { size: 0.4, tone: 'soft' });
    sheet.row(share.map((_, i) => place(i)), { size: 0.86, tone: 'sea', every: 7, flow: true });
    sheet.text(-w / 2 - 12, top + 6, '100%', { size: 13, tone: 'soft', anchor: 'end' }); sheet.text(-w / 2 - 12, top + h, '0%', { size: 13, tone: 'soft', anchor: 'end' });
  });
  const why = s.why === '' ? `${s.trait.charAt(0).toUpperCase() + s.trait.slice(1)} ones have ${number(s.better)} times as many young` : `${s.why}: ${number(s.better)} times as many young`;
  sheet.part(() => wrap(why, 620, 17, 2, 640).forEach((l, i) => sheet.text(0, top + h + 36 + i * 22, l, { size: 17, weight: 640 })));
  return sheet;
}

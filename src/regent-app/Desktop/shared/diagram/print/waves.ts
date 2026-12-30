// Waves and light: waves that travel, the whole spectrum, a lens and its image,
// and light that bends as it enters something else.
import type { MoreOf } from '../kinds';
import { number } from './lines';
import { about } from './mechanics';
import { type At, clamp, Sheet, type Tone } from './press';

const TAU = 2 * Math.PI;
const RAD = Math.PI / 180;

export function wave(s: MoreOf<'wave'>): Sheet {
  const sheet = new Sheet();
  const [W, H] = [600, 44];
  const [high, long] = [Math.max(...s.waves.map((w) => w.height)), Math.max(...s.waves.map((w) => w.length))];
  const px = (w: { length: number }) => Math.max((w.length / long) * (W / 2.4), 40);
  const rows: { name: string; note: string; tone: Tone; at: (x: number, t: number) => number; first?: { height: number; length: number } }[] = s.waves.map((w, i) => ({
    name: w.name, tone: (['sea', 'ink', 'soft'] as const)[i], first: w,
    note: `${number(w.length)}${s.unit === '' ? '' : ` ${s.unit}`} long`,
    at: (x, t) => (w.height / high) * H * Math.sin((TAU * x) / px(w) - t * 2.4 * Math.sqrt((W / 2.4) / px(w))),
  }));
  if (s.sum && rows.length > 1) {
    const all = rows.map((r) => r.at);
    rows.push({ name: 'Together', note: '', tone: 'sea', at: (x, t) => all.reduce((a, f) => a + f(x, t), 0) });
  }
  let y = 0;
  rows.forEach((r, i) => {
    const tall = r.first === undefined ? H * rows.length * 0.72 : (r.first.height / high) * H;
    y += tall + (i === 0 ? 0 : 62);
    const mid = y;
    sheet.part(() => {
      sheet.row([[0, mid], [W, mid]], { size: 0.18, tone: 'soft' });
      sheet.live([-6, mid - tall - 6, W + 6, mid + tall + 6], (t, pen) => { for (let x = 0; x <= W; x += 7) pen(x, mid + r.at(x, t), r.first === undefined ? 0.95 : 0.8, r.tone); });
      if (r.name !== '') sheet.text(-22, mid, r.name, { size: 17, weight: 630, anchor: 'end' });
      if (r.first !== undefined) {
        const [a, b] = [W / 2 - px(r.first) / 2, W / 2 + px(r.first) / 2];
        sheet.row([[a, mid + tall + 20], [b, mid + tall + 20]], { size: 0.3, tone: 'soft', flow: true });
        for (const x of [a, b]) sheet.dot(x, mid + tall + 20, 0.9, 'soft');
        sheet.text(W / 2, mid + tall + 38, r.note, { size: 14, tone: 'soft' });
        sheet.text(W + 22, mid, `${number(r.first.height)}${s.unit === '' ? '' : ` ${s.unit}`} high`, { size: 14, tone: 'soft', anchor: 'start' });
      }
    });
    y += tall;
  });
  return sheet;
}

const BANDS = [['Gamma', 0.01], ['X-ray', 10], ['Ultraviolet', 380], ['Visible', 750], ['Infrared', 1e6], ['Microwave', 1e9], ['Radio', 1e13]] as const;
/** From the shortest waves to the longest, each ten times the one before. */
export function spectrum(s: MoreOf<'spectrum'>): Sheet {
  const sheet = new Sheet();
  const W = 660;
  const x = (nm: number) => ((Math.log10(clamp(nm, 1e-4, 1e13)) + 4) / 17) * W;
  // The waves grow longer to the right: the turns are added up on the way.
  const turns: number[] = [];
  for (let i = 0, a = 0; i <= W; i += 5) { turns.push(a); a += 5 / (9 + 62 * (i / W) ** 2.2); }
  sheet.part(() => sheet.live([0, -34, W, 34], (t, pen) => turns.forEach((a, i) => {
    const seen = i * 5 >= x(380) && i * 5 <= x(750);
    pen(i * 5, 28 * Math.sin(TAU * a - t * 2.6), seen ? 1.1 : 0.62, seen ? 'sea' : 'ink');
  })));
  let from = 1e-4;
  BANDS.forEach(([name, to], i) => {
    const [a, b] = [x(from), x(to)];
    from = to;
    sheet.part(() => {
      const mid = (a + b) / 2;
      const low = i === 3;
      if (i > 0) sheet.row([[a, -44], [a, 44]], { size: 0.24, tone: 'soft', every: 7 });
      sheet.text(mid, low ? 84 : 62, name, { size: low ? 17 : 15, weight: low ? 660 : 560, tone: low ? 'ink' : 'soft' });
      if (low) sheet.row([[mid, 48], [mid, 70]], { size: 0.4, tone: 'sea', every: 6 });
    });
  });
  const taken: number[] = [];
  [...s.marks].sort((a, b) => a.nm - b.nm).forEach((m) => sheet.part(() => {
    const at = x(m.nm);
    let up = 0;
    while (taken[up] !== undefined && at - taken[up] < 120) up++;
    taken[up] = at;
    sheet.row([[at, -66 - up * 30], [at, -36]], { size: 0.36, arrow: true });
    sheet.text(at, -82 - up * 30, m.name, { size: 16, weight: 630 });
  }));
  return sheet;
}

/** An arrow, the lens, and where its picture stands: worked out, not guessed. */
export function lens(s: MoreOf<'lens'>): Sheet {
  const sheet = new Sheet();
  const spread = s.kind === 'diverging' || s.kind === 'spreading';
  const f = spread ? -s.focal : s.focal;
  const g = s.distance;
  const none = Math.abs(g - f) < f * 0.02;
  const b = none ? Infinity : 1 / (1 / f - 1 / g);
  const m = none ? 0 : -b / g;
  const [left, right] = [Math.max(g, Math.abs(f) * 1.2, b < 0 ? -b : 0), Math.max(Math.abs(f) * 1.4, b > 0 && !none ? Math.min(b, g * 4) : 0) * 1.12];
  const k = 620 / (left + right);
  const h = Math.min(86, 150 / Math.max(1, Math.abs(m)));
  const [ox, tip] = [-g * k, -h];
  sheet.part(() => {
    sheet.row([[-left * k - 12, 0], [right * k + 12, 0]], { size: 0.24, tone: 'soft' });
    for (const side of [-1, 1]) { sheet.dot(side * s.focal * k, 0, 1.3); sheet.text(side * s.focal * k, 24, side === -1 ? 'F' : "F'", { size: 15, tone: 'soft' }); }
  });
  sheet.part(() => {
    const H = 164;
    sheet.field([-24, -H, 24, H], (x, y) => { const w = spread ? 5 + 15 * (y / H) ** 2 : 19 * (1 - (y / H) ** 2); return Math.abs(x) <= w ? 0.66 : 0; }, 'sea');
  });
  sheet.part(() => { sheet.row([[ox, 0], [ox, tip]], { size: 0.95, arrow: true, flow: false }); sheet.text(ox, 24, 'Object', { size: 15, weight: 620 }); });
  const end = right * k;
  const slope1 = (0 - tip) / (f * k);
  const ray = (line: At[]) => sheet.row(line, { size: 0.42, tone: 'ink', arrow: true });
  sheet.part(() => {
    ray([[ox, tip], [0, tip], [end, tip + slope1 * end]]);
    ray([[ox, tip], [end, (tip / ox) * end]]);
    if (b < 0) {
      const back = b * k * 1.0;
      sheet.row([[0, tip], [back, tip + slope1 * back]], { size: 0.22, tone: 'soft' });
      sheet.row([[ox, tip], [back, (tip / ox) * back]], { size: 0.22, tone: 'soft' });
    }
  });
  if (!none && Math.abs(b) < left + right * 1.2) sheet.part(() => {
    sheet.row([[b * k, 0], [b * k, tip * m]], { size: b > 0 ? 0.95 : 0.55, tone: 'sea', arrow: true, flow: false });
    sheet.text(b * k, m < 0 ? -24 : 24, 'Image', { size: 15, weight: 620 });
  });
  const said = none ? 'The rays leave side by side: no image' : `Image ${about(Math.abs(b))} ${s.unit} ${b > 0 ? 'behind' : 'in front of'} the lens, ${about(Math.abs(m))} times as large, ${m < 0 ? 'upside down' : 'upright'}`;
  sheet.part(() => sheet.text(((right - left) * k) / 2, 206, said, { size: 18, weight: 620 }));
  return sheet;
}

export function refraction(s: MoreOf<'refraction'>): Sheet {
  const sheet = new Sheet();
  const [W, H] = [270, 168];
  const a = s.angle * RAD;
  const sin = (s.from.n / s.to.n) * Math.sin(a);
  const back = sin > 1;
  const b = Math.asin(clamp(sin, -1, 1));
  sheet.part(() => {
    sheet.field([-W, 0, W, H], (_, y) => 0.2 + 0.24 * clamp((s.to.n - 1) / 1.4) * (1 - y / H / 2));
    sheet.row([[-W, 0], [W, 0]], { size: 0.6 });
    sheet.row([[0, -H], [0, H]], { size: 0.26, tone: 'soft' });
    sheet.text(-W + 4, -20, `${s.from.name}, n = ${number(s.from.n)}`, { size: 15, tone: 'soft', anchor: 'start' });
    sheet.text(-W + 4, 24, `${s.to.name}, n = ${number(s.to.n)}`, { size: 15, weight: 600, anchor: 'start' });
  });
  const out = (angle: number, sign: 1 | -1, r: number): At => [Math.sin(angle) * r, sign * Math.cos(angle) * r];
  sheet.part(() => {
    sheet.row([[-Math.sin(a) * H, -Math.cos(a) * H], [-Math.sin(a) * 8, -Math.cos(a) * 8]], { size: 0.9, tone: 'sea', arrow: true });
    const mid = a / 2;
    sheet.row(Array.from({ length: 20 }, (_, i): At => [-Math.sin((a * i) / 19) * 58, -Math.cos((a * i) / 19) * 58]), { size: 0.4, every: 6 });
    sheet.text(-Math.sin(mid) * 86, -Math.cos(mid) * 86, `${number(s.angle)}°`, { size: 17, weight: 650 });
  });
  sheet.part(() => {
    if (back) return void sheet.row([[Math.sin(a) * 8, -Math.cos(a) * 8], out(a, -1, H)], { size: 0.9, tone: 'sea', arrow: true });
    sheet.row([out(b, 1, 8), out(b, 1, H)], { size: 0.9, tone: 'sea', arrow: true });
    sheet.row(Array.from({ length: 20 }, (_, i): At => out((b * i) / 19, 1, 58)), { size: 0.4, every: 6 });
    const p = out(b / 2, 1, 88);
    sheet.text(p[0], p[1], `${about(b / RAD)}°`, { size: 17, weight: 650 });
  });
  sheet.part(() => sheet.text(0, H + 36, back ? 'All of the light goes back' : s.to.n > s.from.n ? 'It bends toward the straight line down' : 'It bends away from the straight line down', { size: 18, weight: 620 }));
  return sheet;
}

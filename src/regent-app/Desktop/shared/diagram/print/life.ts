// Life and sky: how old a country is, who descends from whom, the phases of
// the moon and a heart that beats.
import type { MoreOf } from '../kinds';
import type { Branch } from '../read';
import { number, wrap } from './lines';
import { type At, clamp, Sheet } from './press';

export function population(s: MoreOf<'population'>): Sheet {
  const sheet = new Sheet();
  const [W, rowH, gap] = [246, 30, 34];
  const n = Math.min(s.ages.length, s.left.values.length, s.right.values.length);
  const top = Math.max(...s.left.values.slice(0, n), ...s.right.values.slice(0, n), 1e-9);
  sheet.part(() => {
    sheet.text(-gap - W / 2, -n * rowH - 18, s.left.name, { size: 18, weight: 650 });
    sheet.text(gap + W / 2, -n * rowH - 18, s.right.name, { size: 18, weight: 650 });
  });
  // The youngest stand at the bottom.
  for (let i = 0; i < n; i++) sheet.part(() => {
    const y = -i * rowH;
    sheet.text(0, y - rowH / 2, s.ages[i], { size: 14, tone: 'soft' });
    for (const side of [-1, 1] as const) {
      const v = (side === -1 ? s.left : s.right).values[i];
      const long = (v / top) * W;
      sheet.field([Math.min(side * gap, side * (gap + long)), y - rowH + 5, Math.max(side * gap, side * (gap + long)), y - 4], (x) => 0.34 + 0.6 * clamp((Math.abs(x) - gap) / W + 0.2), side === -1 ? 'ink' : 'sea');
      sheet.text(side * (gap + long + 12), y - rowH / 2, number(v), { size: 13, tone: 'soft', anchor: side === -1 ? 'end' : 'start' });
    }
  });
  sheet.part(() => sheet.text(0, 22, s.unit, { size: 14, tone: 'soft' }));
  return sheet;
}

/** A tree of descent: every fork a common ancestor, all who live today at its end. */
export function cladogram(s: MoreOf<'cladogram'>): Sheet {
  const sheet = new Sheet();
  const rowH = 38;
  const deep = (b: Branch): number => 1 + Math.max(0, ...b.children.map(deep));
  const all = deep(s.root);
  const colW = Math.min(150, 520 / Math.max(1, all - 1));
  let next = 0;
  const spot = new Map<Branch, number>();
  const lay = (b: Branch): number => { const y = b.children.length === 0 ? next++ * rowH : b.children.map(lay).reduce((a, v, _, l) => a + v / l.length, 0); spot.set(b, y); return y; };
  lay(s.root);
  const end = (all - 1) * colW;
  const draw = (b: Branch, x: number, from?: At) => {
    const y = spot.get(b)!;
    const leaf = b.children.length === 0;
    const to = leaf ? end : x;
    sheet.part(() => {
      if (from !== undefined) sheet.row([from, [from[0], y], [to, y]], { size: 0.46, tone: leaf ? 'ink' : 'sea', flow: true });
      if (leaf) return void sheet.text(end + 16, y, b.label, { size: 17, weight: 620, anchor: 'start' });
      sheet.dot(x, y, 1.7, 'sea');
      if (from === undefined || b.label.length < 18) sheet.text(x - 10, y - 14, b.label, { size: 13, tone: 'soft', anchor: from === undefined ? 'start' : 'end' });
    });
    for (const c of b.children) draw(c, x + colW, [x, y]);
  };
  draw(s.root, 0);
  return sheet;
}

const PHASES = ['New moon', 'Waxing crescent', 'First quarter', 'Waxing gibbous', 'Full moon', 'Waning gibbous', 'Last quarter', 'Waning crescent'];
/** The moon on its way around, as it looks from here. What the sun lights is
 * teal: ink would read as dark on white paper and as light on black. */
export function moon(s: MoreOf<'moon'>): Sheet {
  const sheet = new Sheet();
  const [R, far] = [38, 172];
  const lit = PHASES.findIndex((p) => s.mark !== '' && p.toLowerCase().includes(s.mark.toLowerCase().replace(/ moon$/, '')));
  sheet.part(() => { sheet.disc(0, 0, 34, { strong: 0.9, soft: 6 }); sheet.text(0, 54, 'Earth', { size: 15, weight: 620 }); });
  PHASES.forEach((name, i) => sheet.part(() => {
    const a = Math.PI + (i * Math.PI) / 4;
    const [cx, cy] = [Math.cos(a) * far * 1.45, -Math.sin(a) * far * -1];
    const phase = (i / 8) * 2 * Math.PI;
    for (let y = -R; y <= R; y += 7) for (let x = -R; x <= R; x += 7) {
      if (x * x + y * y > R * R) continue;
      const edge = Math.sqrt(R * R - y * y) * Math.cos(phase);
      const light = i === 0 ? false : i === 4 ? true : i < 4 ? x > edge : x < -edge;
      sheet.dot(cx + x, cy + y, light ? 1 : 0.3, light ? 'sea' : 'soft');
    }
    if (i === lit) for (let k = 0; k < 40; k++) sheet.dot(cx + (R + 12) * Math.cos((k * Math.PI) / 20), cy + (R + 12) * Math.sin((k * Math.PI) / 20), 0.62);
    wrap(name, 110, 14, 2, i === lit ? 660 : 540).forEach((l, k) => sheet.text(cx, cy + R + 24 + k * 17, l, { size: 14, weight: i === lit ? 660 : 540, tone: i === lit ? 'ink' : 'soft' }));
  }));
  return sheet;
}

export function pulse(s: MoreOf<'pulse'>): Sheet {
  const sheet = new Sheet();
  const [W, beat] = [600, 60 / s.rate];
  /** One beat of a healthy heart: the small P, the sharp QRS, the soft T. */
  const wave = (k: number) => { const hump = (at: number, w: number, h: number) => h * Math.exp(-(((k - at) / w) ** 2)); return hump(0.18, 0.035, 10) + hump(0.275, 0.011, -12) + hump(0.31, 0.014, 92) + hump(0.348, 0.013, -24) + hump(0.56, 0.06, 20); };
  sheet.part(() => {
    sheet.field([0, -112, W, 48], (x, y) => (x % 40 === 0 || (y + 112) % 40 === 0 ? 0.16 : 0), 'soft');
    sheet.live([0, -100, W, 40], (t, pen) => {
      const [span, head] = [3, (t % 3) / 3];
      for (let x = 0; x <= W; x += 4) {
        const at = x / W;
        const old = (head - at + 1) % 1;
        if (old > 0.93) continue;
        const k = (((at <= head ? t - (t % span) : t - (t % span) - span) + at * span) / beat) % 1;
        pen(x, -wave(((k % 1) + 1) % 1), (0.95 - old * 0.5) * (old < 0.02 ? 1.8 : 1), old < 0.12 ? 'sea' : 'ink');
      }
    });
  });
  sheet.part(() => { sheet.text(W / 2, 92, `${number(s.rate)}`, { size: 46, weight: 700 }); sheet.text(W / 2, 130, 'beats a minute', { size: 16, tone: 'soft' }); });
  return sheet;
}

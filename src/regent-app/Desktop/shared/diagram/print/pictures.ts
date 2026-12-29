// Ideas as pictures: rings around a core, wheels that drive each other, a
// bridge from here to there, and the rise and fall of a story.
import type { MoreOf } from '../kinds';
import { through, wrap } from './lines';
import { shade } from './many';
import { type At, clamp, Sheet } from './press';

const TAU = 2 * Math.PI;

export function onion(s: MoreOf<'onion'>): Sheet {
  const sheet = new Sheet();
  const n = s.rings.length;
  const step = Math.min(56, 230 / n);
  // From the outside in, so the core lies on top; its name stands beside it.
  for (let i = n - 1; i >= 0; i--) sheet.part(() => {
    const [r1, r0] = [(i + 1) * step, i * step];
    const { tone, size } = i === 0 ? { tone: 'sea' as const, size: 0.95 } : shade(i % 2 === 1 ? 3 : 4);
    sheet.field([-r1, -r1, r1, r1], (x, y) => { const r = Math.hypot(x, y); return r > r1 - 3 || r < r0 + 3 ? 0 : i === 0 ? size : size * (0.7 + 0.6 * ((r - r0) / step)); }, tone);
    const y = -((i + 0.5) * step);
    const [tx, ty] = [n * step + 54, -(n * step) + ((n - 1 - i) + 0.5) * ((2 * n * step) / n)];
    sheet.row([[Math.abs(y) * 0.42, y * 0.9], [n * step + 16, ty], [tx - 10, ty]], { size: 0.34, tone: 'soft', flow: true });
    sheet.text(tx, ty - (s.rings[i].detail === '' ? 0 : 9), s.rings[i].label, { size: 18, weight: 650, anchor: 'start' });
    if (s.rings[i].detail !== '') sheet.text(tx, ty + 11, wrap(s.rings[i].detail, 260, 14, 1)[0] ?? '', { size: 14, tone: 'soft', anchor: 'start' });
  });
  return sheet;
}

/** Wheels with teeth that fit: a small one turns faster, neighbours turn against each other. */
export function gears(s: MoreOf<'gears'>): Sheet {
  const sheet = new Sheet();
  const teeth = s.gears.map((g) => Math.round(g.teeth));
  const k = Math.min(5.6, 330 / Math.max(...teeth) / 1.4, 620 / teeth.reduce((a, b) => a + b, 0));
  const r = teeth.map((n) => n * k);
  const at: At[] = [[0, 0]];
  const turn: number[] = [0];
  for (let i = 1; i < teeth.length; i++) {
    const a = i % 2 === 1 ? 0.5 : -0.5;
    const far = r[i - 1] + r[i] + 6;
    at.push([at[i - 1][0] + far * Math.cos(a), at[i - 1][1] + far * Math.sin(a)]);
    // A gap has to stand where the neighbour's tooth is.
    turn.push(a + Math.PI + Math.PI / teeth[i] + ((a - turn[i - 1]) * teeth[i - 1]) / teeth[i]);
  }
  s.gears.forEach((g, i) => sheet.part(() => {
    const [[cx, cy], n, R] = [at[i], teeth[i], r[i]];
    const tone = i === 0 ? 'sea' : 'ink';
    sheet.live([cx - R - 14, cy - R - 14, cx + R + 14, cy + R + 14], (t, pen) => {
      const spin = turn[i] + (i % 2 === 0 ? 1 : -1) * ((t * 0.5 * teeth[0]) / n);
      const c = Math.cos(spin);
      const z = Math.sin(spin);
      for (let j = 0; j < n; j++) {
        const b = spin + (j * TAU) / n;
        for (const [q, size] of [[R - 4, 0.95], [R + 3, 0.85], [R + 10, 0.62]] as const) pen(cx + q * Math.cos(b), cy + q * Math.sin(b), size, tone);
        pen(cx + (R - 5) * Math.cos(b + Math.PI / n), cy + (R - 5) * Math.sin(b + Math.PI / n), 0.7, tone);
      }
      for (let q = R - 13; q > R * 0.72; q -= 8) { const m = Math.round((TAU * q) / 9); for (let j = 0; j < m; j++) pen(cx + q * Math.cos(spin + (j * TAU) / m), cy + q * Math.sin(spin + (j * TAU) / m), 0.5, tone); }
      for (const q of [-R * 0.2, R * 0.2]) for (const [ux, uy] of [[c, z], [-z, c]] as const) { pen(cx + ux * q * 3, cy + uy * q * 3, 0.6, tone); }
    });
    const lines = wrap(g.label, R * 1.3, 17, 3, 660);
    sheet.lines(cx, cy, lines, { size: R < 50 ? 14 : 17, weight: 660 });
  }));
  return sheet;
}

export function bridge(s: MoreOf<'bridge'>): Sheet {
  const sheet = new Sheet();
  const n = s.pillars.length;
  const span = Math.max(340, n * 118);
  const bank = (left: boolean, name: string) => sheet.part(() => {
    const [a, b] = left ? [-170, 0] : [span, span + 170];
    sheet.field([a, 0, b, 128], (x, y) => { const edge = left ? -x : x - span; return y > 6 && edge > y * 0.34 ? 0.72 * Math.max(0, 1 - y / 150) : 0; }, left ? 'ink' : 'sea');
    const lines = wrap(name, 150, 18, 3, 660);
    sheet.lines((a + b) / 2, -28 - (lines.length - 1) * 11, lines, { size: 18, weight: 660 });
  });
  bank(true, s.from);
  sheet.part(() => sheet.live([0, 118, span, 140], (t, pen) => { for (let x = 26; x <= span - 26; x += 9) for (const dy of [0, 9]) pen(x, 128 + dy + 3.4 * Math.sin(x / 26 + t * 1.6 + dy), 0.36, 'soft'); }));
  s.pillars.forEach((p, i) => sheet.part(() => {
    const x = (span * (i + 0.5)) / n;
    for (const dx of [-4, 4]) sheet.row([[x + dx, 14], [x + dx, 118]], { size: 0.7, every: 7 });
    sheet.lines(x, -28 - (wrap(p, 108, 15, 3, 600).length - 1) * 9, wrap(p, 108, 15, 3, 600), { size: 15, weight: 600 });
    sheet.row([[(span * i) / n, 4], [(span * (i + 1)) / n, 4]], { size: 0.95, tone: 'sea', every: 7, flow: true });
  }));
  bank(false, s.to);
  return sheet;
}

export function story(s: MoreOf<'story'>): Sheet {
  const sheet = new Sheet();
  const n = s.points.length;
  const [colW, H] = [Math.max(92, Math.min(150, 620 / (n - 1))), 210];
  const at = s.points.map((p, i): At => [i * colW, H - (clamp(p.height, 0, 10) / 10) * H]);
  const line = through(at);
  const best = at.reduce((b, p, i) => (p[1] < at[b][1] ? i : b), 0);
  sheet.part(() => sheet.field([0, 0, (n - 1) * colW, H + 14], (x, y) => { const c = line.find((q) => q[0] >= x)?.[1] ?? H; return y < c + 8 ? 0 : 0.5 * Math.max(0, 1 - (y - c) / (H + 20 - c)) ** 1.2; }, 'sea'));
  sheet.part(() => sheet.row(line, { size: 0.72, tone: 'sea', every: 7, flow: true }));
  s.points.forEach((p, i) => sheet.part(() => {
    const [x, y] = at[i];
    sheet.dot(x, y, i === best ? 2.6 : 1.7);
    const lines = wrap(p.label, colW - 8, i === best ? 17 : 15, 3, i === best ? 670 : 600);
    sheet.lines(x, y - 24 - (lines.length - 1) * 9, lines, { size: i === best ? 17 : 15, weight: i === best ? 670 : 600 });
  }));
  return sheet;
}

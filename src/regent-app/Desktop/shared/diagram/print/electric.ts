// Electricity: a circuit with its current running, and the field of charges.
import type { MoreOf } from '../kinds';
import { circle, plate } from './lines';
import { type At, Sheet } from './press';

type Part = MoreOf<'circuit'>['parts'][number];

/** The sign of a part, lying on a wire that runs across (or down, with `down`). */
function sign(sheet: Sheet, x: number, y: number, part: Part, down: boolean): void {
  const at = (a: number, b: number): At => (down ? [x + b, y + a] : [x + a, y + b]);
  const line = (all: At[], size = 0.7) => sheet.row(all.map(([a, b]) => at(a, b)), { size, every: 6 });
  const hole = (w: number, h: number) => sheet.cover(down ? plate(x - h, y - w, 2 * h, 2 * w, 8) : plate(x - w, y - h, 2 * w, 2 * h, 8));
  if (part.kind === 'switch') {
    hole(26, 20);
    sheet.dot(...at(-26, 0), 1.3);
    sheet.dot(...at(26, 0), 1.3);
    line([[-26, 0], [22, -20]]);
  } else if (part.kind === 'resistor') {
    hole(34, 14);
    line([[-34, -13], [34, -13], [34, 13], [-34, 13], [-34, -13]]);
  } else if (part.kind === 'capacitor') {
    hole(9, 24);
    for (const a of [-8, 8]) line([[a, -22], [a, 22]], 0.95);
  } else {
    hole(26, 26);
    for (let i = 0; i < 26; i++) { const a = (2 * Math.PI * i) / 26; sheet.dot(x + 26 * Math.cos(a), y + 26 * Math.sin(a), 0.8, part.kind === 'lamp' ? 'sea' : 'ink'); }
    if (part.kind === 'lamp') {
      sheet.row([[x - 18, y - 18], [x + 18, y + 18]], { size: 0.62, every: 6, tone: 'sea' });
      sheet.row([[x - 18, y + 18], [x + 18, y - 18]], { size: 0.62, every: 6, tone: 'sea' });
      // It shines: a ring of rays that comes and goes.
      sheet.live([x - 52, y - 52, x + 52, y + 52], (t, pen) => { for (let i = 0; i < 16; i++) for (const r of [36, 44, 52]) pen(x + r * Math.cos((i * Math.PI) / 8), y + r * Math.sin((i * Math.PI) / 8), 0.5 * (1.25 - r / 60) * (0.8 + 0.4 * Math.sin(t * 2.2 + r / 6)), 'sea'); });
    } else sheet.text(x, y, part.kind === 'motor' ? 'M' : 'A', { size: 20, weight: 660, clear: false });
  }
}

export function circuit(s: MoreOf<'circuit'>): Sheet {
  const sheet = new Sheet();
  const n = s.parts.length;
  const [W, H] = [Math.max(420, (s.parallel ? n * 124 : Math.ceil(n / 2) * 150) + 70), 230];
  const wires: At[][] = s.parallel
    ? s.parts.map((_, i) => { const x = 120 + ((W - 120) * i) / Math.max(1, n - 1 || 1); return [[0, H / 2 - 18], [0, 0], [x, 0], [x, H], [0, H], [0, H / 2 + 18]]; })
    : [[[0, H / 2 - 18], [0, 0], [W, 0], [W, H], [0, H], [0, H / 2 + 18]]];
  sheet.part(() => {
    for (const w of wires) sheet.row(w, { size: 0.4, tone: 'soft' });
    // The current: large dots that run around the loop.
    const legs = wires.map((w) => w.slice(1).map((b, i) => Math.hypot(b[0] - w[i][0], b[1] - w[i][1])));
    sheet.live([-8, -8, W + 8, H + 8], (t, pen) => wires.forEach((w, j) => {
      const all = legs[j].reduce((a, b) => a + b, 0);
      for (let d = (t * 74) % 62; d < all; d += 62) {
        let [leg, gone] = [0, 0];
        while (leg < legs[j].length - 1 && gone + legs[j][leg] < d) gone += legs[j][leg++];
        const k = (d - gone) / legs[j][leg];
        pen(w[leg][0] + (w[leg + 1][0] - w[leg][0]) * k, w[leg][1] + (w[leg + 1][1] - w[leg][1]) * k, 1.25, 'sea');
      }
    }));
  });
  sheet.part(() => {
    sheet.cover(plate(-26, H / 2 - 18, 52, 36, 4));
    sheet.row([[-24, H / 2 - 9], [24, H / 2 - 9]], { size: 0.8, every: 6 });
    sheet.row([[-12, H / 2 + 9], [12, H / 2 + 9]], { size: 1.2, every: 6 });
    sheet.text(-40, H / 2, s.battery, { size: 17, weight: 650, anchor: 'end' });
  });
  const top = Math.ceil(n / 2);
  s.parts.forEach((p, i) => sheet.part(() => {
    if (s.parallel) {
      const x = wires[i][2][0];
      sign(sheet, x, H / 2, p, true);
      if (p.label !== '') sheet.text(x + 40, H / 2, p.label, { size: 16, weight: 600, anchor: 'start' });
      return;
    }
    const up = i < top;
    const x = up ? (W * (i + 1)) / (top + 1) : W - (W * (i - top + 1)) / (n - top + 1);
    sign(sheet, x, up ? 0 : H, p, false);
    if (p.label !== '') sheet.text(x, up ? -50 : H + 50, p.label, { size: 16, weight: 600 });
  }));
  return sheet;
}

export function field(s: MoreOf<'field'>): Sheet {
  const sheet = new Sheet();
  const all = s.charges.filter((c) => c.charge !== 0);
  const [xs, ys] = [all.map((c) => c.x), all.map((c) => c.y)];
  const [mx, my] = [(Math.min(...xs) + Math.max(...xs)) / 2, (Math.min(...ys) + Math.max(...ys)) / 2];
  const span = Math.max(Math.max(...xs) - Math.min(...xs), Math.max(...ys) - Math.min(...ys));
  const k = 230 / (span || 230);
  const at = all.map((c) => ({ q: c.charge, x: (c.x - mx) * k, y: -(c.y - my) * k }));
  const [W, H] = [290, 200];
  const force = (x: number, y: number): At => at.reduce<At>((a, c) => { const [dx, dy] = [x - c.x, y - c.y]; const r = Math.hypot(dx, dy) ** 3 || 1; return [a[0] + (c.q * dx) / r, a[1] + (c.q * dy) / r]; }, [0, 0]);
  // From every plus outward along the field; with no plus, from every minus against it.
  const plus = at.some((c) => c.q > 0);
  at.filter((c) => (plus ? c.q > 0 : true)).forEach((c) => {
    const many = 14;
    for (let i = 0; i < many; i++) sheet.part(() => {
      const a = (2 * Math.PI * (i + 0.5)) / many;
      let [x, y] = [c.x + 24 * Math.cos(a), c.y + 24 * Math.sin(a)];
      const line: At[] = [[x, y]];
      for (let step = 0; step < 260; step++) {
        const [fx, fy] = force(x, y);
        const l = Math.hypot(fx, fy) || 1;
        x += (fx / l) * 4 * (plus ? 1 : -1);
        y += (fy / l) * 4 * (plus ? 1 : -1);
        if (Math.abs(x) > W || Math.abs(y) > H || at.some((o) => o !== c && Math.hypot(x - o.x, y - o.y) < 24)) break;
        line.push([x, y]);
      }
      if (line.length > 4) sheet.row(plus ? line : line.reverse(), { size: 0.36, arrow: true, every: 9 });
    });
  });
  at.forEach((c) => sheet.part(() => {
    sheet.chip(c.x, c.y, 34, 34, { fill: c.q > 0 ? 'sea' : 'ink', r: 17, reach: 18 });
    sheet.mark(circle(c.x, c.y, 17), c.q > 0 ? 'sea' : 'ink');
    sheet.text(c.x, c.y - 1, c.q > 0 ? '+' : '−', { size: 27, weight: 700, tone: 'paper', clear: false });
  }));
  return sheet;
}

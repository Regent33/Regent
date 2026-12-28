// Chemistry at work: a reaction with its molecules, sour to soapy, the hill of
// energy, and how particles move when they are solid, liquid or gas.
import { atomsOf } from '../elements';
import type { MoreOf } from '../kinds';
import { bezier, number, width, wrap } from './lines';
import { clamp, Sheet, type Tone } from './press';

const TAU = 2 * Math.PI;
/** How an atom looks: size, dots and tone, so that no two common ones look alike. */
const LOOK: Record<string, readonly [r: number, size: number, tone: Tone]> = { H: [11, 0.5, 'ink'], C: [19, 0.95, 'ink'], O: [18, 0.95, 'sea'], N: [18, 0.6, 'sea'], S: [21, 0.7, 'ink'], Cl: [21, 0.42, 'sea'], Na: [21, 0.42, 'ink'], P: [20, 0.8, 'soft'], F: [15, 0.75, 'sea'] };

/** The atoms of one molecule around its rarest, heaviest one. */
function molecule(sheet: Sheet, cx: number, cy: number, formula: string): number {
  const atoms = [...atomsOf(formula)].flatMap(([sign, n]) => Array.from({ length: Math.min(n, 8) }, () => sign)).slice(0, 12);
  const count = (a: string) => atoms.filter((b) => b === a).length;
  const [first, ...rest] = atoms.sort((a, b) => Number(a === 'H') - Number(b === 'H') || count(a) - count(b));
  const look = (a: string) => LOOK[a] ?? [20, 0.62, 'soft'];
  const [r0] = look(first ?? 'C');
  const at: [string, number, number][] = [[first ?? 'C', 0, 0]];
  rest.forEach((a, i) => {
    const [r] = look(a);
    const bent = rest.length === 2 && first === 'O';
    const angle = rest.length === 1 ? 0 : bent ? (i === 0 ? 0.65 : Math.PI - 0.65) : (TAU * i) / rest.length + (rest.length % 2 === 0 ? 0 : -Math.PI / 2);
    const far = (r0 + r) * 0.86 + (rest.length > 6 ? (i % 2) * 16 : 0);
    at.push([a, far * Math.cos(angle), far * Math.sin(angle)]);
  });
  const [l, r] = [Math.min(...at.map(([a, x]) => x - look(a)[0])), Math.max(...at.map(([a, x]) => x + look(a)[0]))];
  const shift = cx - (l + r) / 2;
  for (const [a, x, y] of at.reverse()) {
    const [rad, size, tone] = look(a);
    sheet.cover(`M${x + shift - rad} ${cy + y}a${rad} ${rad} 0 1 0 ${2 * rad} 0a${rad} ${rad} 0 1 0 ${-2 * rad} 0z`);
    for (let ring = 0; ring <= rad - 3; ring += 5.4) { const n = Math.max(1, Math.round((TAU * ring) / 5.6)); for (let i = 0; i < n; i++) sheet.dot(x + shift + ring * Math.cos((TAU * i) / n), cy + y + ring * Math.sin((TAU * i) / n), size * 0.68, tone); }
    if (rad > 13) sheet.text(x + shift, cy + y, a, { size: 13, weight: 700 });
  }
  return r - l;
}
const wide = (formula: string) => { const n = [...atomsOf(formula).values()].reduce((a, b) => a + b, 0); return n <= 1 ? 44 : n === 2 ? 74 : 94; };

export function reaction(s: MoreOf<'reaction'>): Sheet {
  const sheet = new Sheet();
  let x = 0;
  const side = (all: MoreOf<'reaction'>['left']) => all.forEach((m, i) => {
    const many = Math.round(m.count);
    const shown = Math.min(many, 4);
    const cols = shown > 1 ? 2 : 1;
    const w = Math.max(cols * (wide(m.formula) + 12), width(`${many}${m.formula}`, 24, 660) + 16);
    if (i > 0) { const at = x; sheet.part(() => sheet.text(at + 22, 0, '+', { size: 28, weight: 620 })); x += 44; }
    const left = x;
    sheet.part(() => {
      for (let k = 0; k < shown; k++) molecule(sheet, left + w / 2 + (cols === 1 ? 0 : (k % 2 === 0 ? -1 : 1) * (wide(m.formula) / 2 + 6)), (Math.floor(k / 2) - (Math.ceil(shown / 2) - 1) / 2) * 92, m.formula);
      const under = Math.ceil(shown / 2) * 46 + 34;
      sheet.text(left + w / 2, Math.max(under, 84), `${many > 1 ? `${many} ` : ''}${m.formula}`, { size: 24, weight: 660, chem: true });
    });
    x += w;
  });
  side(s.left);
  const at = x + 20;
  sheet.part(() => {
    const long = Math.max(96, width(s.over, 15) + 20);
    sheet.row([[at, s.both ? -7 : 0], [at + long, s.both ? -7 : 0]], { size: 0.72, tone: 'sea', arrow: true });
    if (s.both) sheet.row([[at + long, 9], [at, 9]], { size: 0.72, tone: 'ink', arrow: true });
    if (s.over !== '') sheet.text(at + long / 2, -28, s.over, { size: 15, tone: 'soft' });
    x = at + long + 20;
  });
  side(s.right);
  // Every atom must be found again on the other side.
  const sum = (all: MoreOf<'reaction'>['left']) => { const out = new Map<string, number>(); for (const m of all) for (const [a, n] of atomsOf(m.formula)) out.set(a, (out.get(a) ?? 0) + n * Math.round(m.count)); return out; };
  const [l, r] = [sum(s.left), sum(s.right)];
  const off = [...new Set([...l.keys(), ...r.keys()])].filter((a) => (l.get(a) ?? 0) !== (r.get(a) ?? 0));
  sheet.part(() => sheet.text(x / 2, 148, off.length === 0 ? `Balanced: ${[...l].map(([a, n]) => `${n} ${a}`).join(', ')} on both sides` : `Not balanced yet: count ${off.join(' and ')}`, { size: 16, tone: 'soft' }));
  return sheet;
}

export function ph(s: MoreOf<'ph'>): Sheet {
  const sheet = new Sheet();
  const W = 640;
  const x = (v: number) => (v / 14) * W;
  sheet.part(() => {
    // Sour is dense and dark, soapy dense and teal; clean water in the middle has the smallest dots.
    sheet.field([0, -22, W, 22], (px) => { const v = (px / W) * 14; const k = Math.abs(v - 7) / 7; return [0.26 + 0.68 * k, v < 7 ? 'ink' : 'sea']; });
    for (let v = 0; v <= 14; v++) sheet.text(x(v), 44, String(v), { size: v === 7 ? 18 : 14, weight: v === 7 ? 660 : 500, tone: v === 7 ? 'ink' : 'soft' });
    sheet.text(0, 74, 'Sour', { size: 16, weight: 620, anchor: 'start' });
    sheet.text(W / 2, 74, 'Neutral', { size: 16, weight: 620 });
    sheet.text(W, 74, 'Soapy', { size: 16, weight: 620, anchor: 'end' });
  });
  const taken: number[] = [];
  [...s.marks].sort((a, b) => a.ph - b.ph).forEach((m) => sheet.part(() => {
    const at = x(m.ph);
    const half = width(m.name, 16, 630) / 2 + 8;
    let up = 0;
    while (taken[up] !== undefined && at - half < taken[up]) up++;
    taken[up] = at + half;
    sheet.row([[at, -62 - up * 34], [at, -30]], { size: 0.42, arrow: true });
    sheet.text(at, -86 - up * 34, m.name, { size: 16, weight: 630 });
    sheet.text(at, -70 - up * 34, number(m.ph), { size: 13, tone: 'soft' });
  }));
  return sheet;
}

export function energy(s: MoreOf<'energy'>): Sheet {
  const sheet = new Sheet();
  const [lo, hi] = [Math.min(s.start, s.end, s.peak), Math.max(s.start, s.end, s.peak)];
  const y = (v: number) => 236 - ((v - lo) / (hi - lo || 1)) * 200;
  const [a, p, b] = [y(s.start), y(s.peak), y(s.end)];
  const curve = [...bezier([0, a], [110, a], [170, p], [270, p]), ...bezier([270, p], [370, p], [420, b], [560, b]).slice(1)];
  sheet.part(() => {
    sheet.row([[-20, 264], [586, 264]], { size: 0.24, tone: 'soft', arrow: true, flow: false });
    sheet.row([[-20, 264], [-20, -6]], { size: 0.24, tone: 'soft', arrow: true, flow: false });
    sheet.text(-8, -16, `Energy in ${s.unit}`, { size: 14, tone: 'soft', anchor: 'start' });
  });
  sheet.part(() => sheet.field([0, 0, 560, 256], (x, py) => { const c = curve.find((q) => q[0] >= x)?.[1] ?? b; return py < c + 8 ? 0 : 0.42 * (1 - (py - c) / 260); }, 'sea'));
  sheet.part(() => {
    sheet.row(curve, { size: 0.8, every: 7, flow: true });
    // A ball that is pushed over the hill.
    sheet.live([-10, p - 24, 570, 256], (t, pen) => { const k = (t % 5) / 5; const q = curve[Math.min(curve.length - 1, Math.floor(clamp(k * 1.2) * (curve.length - 1)))]; for (let i = 0; i < 6; i++) pen(q[0] + 7 * Math.cos((TAU * i) / 6), q[1] - 14 + 7 * Math.sin((TAU * i) / 6), 0.95); pen(q[0], q[1] - 14, 0.95); });
  });
  sheet.part(() => { sheet.text(40, a - 34, s.names[0] ?? 'Before', { size: 17, weight: 640 }); sheet.text(520, b - 24, s.names[2] ?? s.names[1] ?? 'After', { size: 17, weight: 640 }); });
  sheet.part(() => { sheet.row([[270, a], [270, p + 14]], { size: 0.4, arrow: true }); sheet.text(288, (a + p) / 2 + 8, `${number(s.peak - s.start)} to get over`, { size: 15, weight: 600, anchor: 'start' }); });
  const gain = s.start - s.end;
  sheet.part(() => sheet.text(280, 292, gain === 0 ? 'It ends where it began' : `${number(Math.abs(gain))} ${s.unit} ${gain > 0 ? 'are set free' : 'are taken in'}`, { size: 18, weight: 630 }));
  return sheet;
}

export function particles(s: MoreOf<'particles'>): Sheet {
  const sheet = new Sheet();
  const [W, H] = [176, 168];
  s.states.forEach((state, i) => sheet.part(() => {
    const l = i * (W + 44);
    sheet.row([[l, -H], [l, 0], [l + W, 0], [l + W, -H]], { size: 0.62, every: 7 });
    if (state === 'gas') sheet.row([[l, -H], [l + W, -H]], { size: 0.62, every: 7 });
    const n = state === 'solid' ? 48 : state === 'liquid' ? 42 : 13;
    const disc = (pen: (x: number, y: number, r: number, t?: Tone) => void, x: number, y: number) => { pen(x, y, 0.95, 'sea'); for (let k = 0; k < 6; k++) pen(x + 6 * Math.cos((TAU * k) / 6), y + 6 * Math.sin((TAU * k) / 6), 0.72, 'sea'); };
    sheet.live([l, -H, l + W, 0], (t, pen) => {
      for (let k = 0; k < n; k++) {
        const [a, b] = [(k * 0.7548) % 1, (k * 0.5698) % 1];
        if (state === 'solid') disc(pen, l + 18 + (k % 8) * 20 + 1.6 * Math.sin(t * 9 + k * 2.1), -14 - Math.floor(k / 8) * 20 + 1.6 * Math.cos(t * 8 + k * 1.7));
        else if (state === 'liquid') disc(pen, l + 14 + (W - 28) * (0.5 + 0.5 * Math.sin(t * (0.25 + a * 0.3) + k * 2.4)), -13 - Math.floor(k / 9) * 19 - 5 * Math.sin(t * 1.3 + k));
        else {
          // Straight on until a wall sends it back.
          const fold = (v: number) => { const m = ((v % 2) + 2) % 2; return m < 1 ? m : 2 - m; };
          disc(pen, l + 14 + (W - 28) * fold(a * 2 + t * (0.35 + b * 0.5)), -14 - (H - 28) * fold(b * 2 + t * (0.3 + a * 0.6)));
        }
      }
    });
    wrap(s.names[i] ?? { solid: 'Solid', liquid: 'Liquid', gas: 'Gas' }[state], W, 18, 2, 640).forEach((line, k) => sheet.text(l + W / 2, 30 + k * 22, line, { size: 18, weight: 640 }));
  }));
  return sheet;
}

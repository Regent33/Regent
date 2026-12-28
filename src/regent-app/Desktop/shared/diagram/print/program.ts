// Programs on the paper: code that runs line by line, what changed in it, who
// imports whom, where the time goes, and how a repo is doing.
import type { MoreOf } from '../kinds';
import type { Branch } from '../read';
import { bezier, number, width, wrap } from './lines';
import { type Edge, place } from './place';
import { type At, clamp, Sheet, type Tone } from './press';

const SIZE = 15;
const letter = SIZE * 0.6;
/** A line of code in letters of one width; words of the language stand a little stronger. */
function codeLine(sheet: Sheet, x: number, y: number, line: string, tone: Tone = 'ink'): void {
  const indent = line.length - line.trimStart().length;
  const comment = /^\s*(?:\/\/|#|--|\/\*|\*)/.test(line);
  if (line.trim() !== '') sheet.text(x + indent * letter, y, line.trimStart(), { size: SIZE, mono: true, anchor: 'start', weight: /^\s*(?:function|def|class|fn|pub|export|const|let|return|if|else|for|while|import|from|async|struct|impl)\b/.test(line) ? 640 : 460, tone: comment ? 'soft' : tone, clear: false });
}

export function code(s: MoreOf<'code'>): Sheet {
  const sheet = new Sheet();
  const rowH = 25;
  const wide = Math.max(...s.lines.map((l) => l.length)) * letter;
  const run = s.run.filter((r) => r.line <= s.lines.length);
  const noted = new Map(s.notes.filter((n) => n.line <= s.lines.length).map((n) => [Math.round(n.line), n.text]));
  sheet.part(() => { sheet.row([[-16, -14], [-16, (s.lines.length - 1) * rowH + 14]], { size: 0.24, tone: 'soft' }); });
  s.lines.forEach((l, i) => sheet.part(() => {
    const y = i * rowH;
    sheet.text(-28, y, String(i + 1), { size: 12, tone: 'soft', anchor: 'end', mono: true });
    codeLine(sheet, 0, y, l);
    const note = noted.get(i + 1);
    if (note === undefined) return;
    const from = l.length * letter + 14;
    sheet.row([[from, y], [Math.max(wide + 30, from + 16), y]], { size: 0.3, tone: 'sea', flow: true });
    sheet.lines(Math.max(wide + 30, from + 16) + 12, y, wrap(note, 230, 14, 2), { size: 14, anchor: 'start' }, 1.15);
  }));
  if (run.length === 0) return sheet;
  const BEAT = 1;
  const now = (t: number) => Math.min(run.length - 1, Math.floor((t % (run.length * BEAT + 1.4)) / BEAT));
  sheet.part(() => sheet.live([-16, -14, 0, s.lines.length * rowH], (t, pen) => {
    const i = now(t);
    const q = clamp((((t % (run.length * BEAT + 1.4)) / BEAT) - i) * 4);
    const y = ((run[Math.max(0, i - 1)].line - 1) * (1 - q) + (run[i].line - 1) * q) * rowH;
    for (const [a, b, z] of [[0, 0, 1.2], [-7, -5, 0.95], [-7, 5, 0.95], [-7, 0, 0.7]]) pen(-10 + a, y + b, z, 'sea');
    for (let x = 0; x <= Math.min(wide, s.lines[run[i].line - 1].length * letter); x += 8) pen(x, y + 11, 0.5 * q, 'sea');
  }));
  // Every value over the whole run, step by step.
  const names = [...new Set(run.flatMap((r) => Object.keys(r.values)))].slice(0, 5);
  if (names.length === 0) return sheet;
  const top = s.lines.length * rowH + 24;
  const cell = Math.max(34, ...run.flatMap((r) => Object.values(r.values).map((v) => width(v, 14, 620) + 18)));
  const shown = run.slice(0, Math.max(1, Math.floor(720 / cell)));
  names.forEach((name, k) => sheet.part(() => {
    const y = top + k * 30;
    sheet.text(-28, y, name, { size: 14, weight: 660, anchor: 'end', mono: true });
    let last = '';
    shown.forEach((r, i) => { last = r.values[name] ?? last; const fresh = r.values[name] !== undefined && r.values[name] !== shown[i - 1]?.values[name]; sheet.text(i * cell + cell / 2, y, last, { size: 14, weight: fresh ? 680 : 460, tone: fresh ? 'ink' : 'soft' }); });
  }));
  sheet.part(() => sheet.live([0, top - 14, shown.length * cell, top + names.length * 30], (t, pen) => { const i = now(t); if (i < shown.length) for (let x = 5; x <= cell - 5; x += 7) pen(i * cell + x, top + names.length * 30 - 13, 0.85, 'sea'); }));
  return sheet;
}

export function diff(s: MoreOf<'diff'>): Sheet {
  const sheet = new Sheet();
  const rowH = 27;
  const wide = Math.max(...s.lines.map((l) => l.length), 24) * letter + 24;
  if (s.file !== '') sheet.part(() => sheet.text(-4, -34, s.file, { size: 16, weight: 650, anchor: 'start' }));
  let [plus, minus] = [0, 0];
  s.lines.forEach((l, i) => sheet.part(() => {
    const sign = l[0] === '+' ? '+' : l[0] === '-' ? '−' : '';
    const y = i * rowH;
    if (sign === '+') plus++;
    if (sign === '−') minus++;
    // Taken out: light and thin. Put in: teal and strong.
    if (sign !== '') { for (let b = -8; b <= 8; b += 8) for (let a = 0; a < 3; a++) sheet.dot(-22 - a * 8, y + b, sign === '+' ? 0.95 - a * 0.26 : 0.55 - a * 0.16, sign === '+' ? 'sea' : 'ink'); sheet.text(4, y, sign, { size: 17, weight: 700, tone: sign === '+' ? 'sea' : 'soft' }); }
    codeLine(sheet, 20, y, /^[+\- ]/.test(l) ? l.slice(1) : l, sign === '−' ? 'soft' : 'ink');
    if (sign === '−') sheet.row([[20, y], [20 + (l.length - 1) * letter, y]], { size: 0.22, tone: 'soft', every: 6 });
    if (sign === '+') sheet.row([[20, y + 13], [wide, y + 13]], { size: 0.26, tone: 'sea', flow: true });
  }));
  sheet.part(() => sheet.text(-4, s.lines.length * rowH + 16, `${plus} ${plus === 1 ? 'line' : 'lines'} added, ${minus} taken out`, { size: 15, tone: 'soft', anchor: 'start' }));
  return sheet;
}

/** Who needs whom, from the entry on the left to what everybody uses on the right; ways in a circle are marked. */
export function imports(s: MoreOf<'imports'>): Sheet {
  const sheet = new Sheet();
  const names = [...new Set([...s.files, ...s.links.flatMap((l) => [l.from, l.to])])].slice(0, 20);
  const nodes = names.map((n) => ({ id: n, label: n }));
  const edges: Edge[] = s.links.filter((l) => names.includes(l.from) && names.includes(l.to) && l.from !== l.to);
  const uses = new Map(names.map((n) => [n, edges.filter((e) => e.to === n).length]));
  const top = Math.max(...uses.values(), 1);
  const size = new Map(names.map((n) => [n, { w: width(n, 15, 620) + 30, h: 34 }]));
  const { at, back } = place(nodes, edges, size, false, [96, 26]);
  /** Ways back run below everything else. */
  const under = Math.max(...[...at.values()].map((b) => b.y));
  names.forEach((n) => sheet.part(() => {
    const b = at.get(n)!;
    const k = uses.get(n)! / top;
    sheet.chip(b.x, b.y, b.w, b.h, { r: 10, reach: 12 + 22 * k, strong: 0.45 + 0.45 * k, tone: k === 1 ? 'sea' : 'ink' });
    sheet.text(b.x, b.y, n, { size: 15, weight: 560 + 100 * k, clear: false });
    for (const e of edges.filter((x) => x.from === n)) {
      const c = at.get(e.to)!;
      if (back.has(e)) {
        const low = under + 34;
        // Up between the columns and in from the side: others may stand below it.
        const side = c.x - c.w / 2 - 34;
        sheet.row([...bezier([b.x, b.y + 26], [b.x, low + 40], [side, low + 40], [side, c.y + 46], 50), ...bezier([side, c.y + 46], [side, c.y + 20], [side + 6, c.y + 9], [side + 22, c.y + 9], 12)], { size: 0.62, tone: 'ink', arrow: true });
        sheet.text((b.x + c.x) / 2, low + 22, 'a circle', { size: 14, weight: 640 });
        continue;
      }
      const [p, q]: [At, At] = [[b.x + b.w / 2 + 10, b.y], [c.x - c.w / 2 - 14, c.y]];
      sheet.row(bezier(p, [p[0] + 40, p[1]], [q[0] - 40, q[1]], q, 40), { size: 0.36, tone: 'sea', arrow: true });
    }
  }));
  const [most] = [...uses].sort((a, b) => b[1] - a[1]);
  const low = under + (back.size > 0 ? 104 : 62);
  const mid = Math.max(...[...at.values()].map((b) => b.x)) / 2;
  sheet.part(() => sheet.text(mid, low, `${most[0]} is needed by ${most[1]}${back.size > 0 ? `; ${back.size === 1 ? 'one way leads' : `${back.size} ways lead`} back in a circle` : '; nothing goes in a circle'}`, { size: 16, weight: 620 }));
  return sheet;
}

export function flame({ root, unit }: MoreOf<'flame'>): Sheet {
  const sheet = new Sheet();
  const [W, H] = [720, 34];
  const worth = (b: Branch): number => Math.max(b.value ?? 0, b.children.reduce((a, c) => a + worth(c), 0)) || 1;
  const all = worth(root);
  // The hottest: what takes longest by itself, without what it calls.
  let hot: Branch = root;
  let most = -1;
  const own = (b: Branch): void => { const self = worth(b) - b.children.reduce((a, c) => a + worth(c), 0); if (self > most && b !== root) [most, hot] = [self, b]; b.children.forEach(own); };
  own(root);
  const draw = (b: Branch, deep: number, l: number, w: number): void => {
    if (w < 8) return;
    sheet.part(() => {
      const y = -deep * H;
      const on = b === hot;
      sheet.field([l + 2, y - 12, l + w - 4, y + 12], (_, py) => (on ? 0.92 : 0.26 + 0.09 * Math.min(deep, 5)) * (Math.abs(py - y) > 10 ? 0.8 : 1), on ? 'sea' : 'ink');
      const name = `${b.label} ${number((worth(b) / all) * 100)}%`;
      const short = width(name, 14, 620) < w - 18 ? name : width(b.label, 14, 620) < w - 18 ? b.label : '';
      if (short !== '') sheet.text(l + w / 2, y, short, { size: 14, weight: 620 });
    });
    let at = l;
    for (const c of b.children) { const part = (w * worth(c)) / worth(b); draw(c, deep + 1, at, part); at += part; }
  };
  draw(root, 0, 0, W);
  sheet.part(() => sheet.text(0, 42, `${hot.label} takes the most time by itself: ${number(unit === '%' ? (most / all) * 100 : most)}${unit === '%' ? '%' : ` ${unit}`}`, { size: 17, weight: 630, anchor: 'start' }));
  return sheet;
}

export function activity(s: MoreOf<'activity'>): Sheet {
  const sheet = new Sheet();
  const weeks = Math.ceil((s.days.length + s.start) / 7);
  const C = clamp(760 / weeks, 13, 30);
  const top = Math.max(...s.days, 1);
  const best = s.days.indexOf(Math.max(...s.days));
  ['Mon', 'Wed', 'Fri'].forEach((d, i) => sheet.part(() => sheet.text(-14, (i * 2) * C, d, { size: Math.min(14, C), tone: 'soft', anchor: 'end' })));
  for (let w = 0; w < weeks; w++) sheet.part(() => {
    for (let d = 0; d < 7; d++) {
      const i = w * 7 + d - s.start;
      if (i < 0 || i >= s.days.length) continue;
      const k = Math.sqrt(s.days[i] / top);
      sheet.dot(w * C, d * C, s.days[i] === 0 ? 0.24 : clamp((C / 8) * (0.3 + 0.44 * k), 0.4, 3), i === best ? 'sea' : s.days[i] === 0 ? 'soft' : 'ink');
    }
  });
  const all = s.days.reduce((a, b) => a + b, 0);
  let [streak, run] = [0, 0];
  for (const d of s.days) streak = Math.max(streak, (run = d > 0 ? run + 1 : 0));
  sheet.part(() => sheet.text(0, 7 * C + 22, `${number(all)} ${s.what} in ${weeks} ${weeks === 1 ? 'week' : 'weeks'}, ${number(top)} on the best day, ${streak} days in a row`, { size: 15, anchor: 'start', weight: 600 }));
  return sheet;
}

export function tests(s: MoreOf<'tests'>): Sheet {
  const sheet = new Sheet();
  const [p, f, k] = [Math.round(s.passed), Math.round(s.failed), Math.round(s.skipped)];
  const all = p + f + k || 1;
  const worth = Math.max(1, Math.ceil(all / 900));
  const dots = Math.ceil(all / worth);
  const cols = Math.min(48, Math.max(12, Math.ceil(Math.sqrt(dots * 3))));
  const bad = Math.min(dots, Math.max(f > 0 ? 1 : 0, Math.round(f / worth)));
  const off = Math.round(k / worth);
  for (let r = 0; r * cols < dots; r++) sheet.part(() => { for (let c = 0; c < cols && r * cols + c < dots; c++) { const i = r * cols + c; const kind = i < bad ? 'bad' : i >= dots - off ? 'off' : 'ok'; sheet.dot(c * 13, r * 13, kind === 'bad' ? 1.6 : kind === 'ok' ? 0.86 : 0.3, kind === 'ok' ? 'sea' : kind === 'bad' ? 'ink' : 'soft'); } });
  const y = Math.ceil(dots / cols) * 13 + 24;
  sheet.part(() => {
    sheet.text(0, y, f === 0 ? `All ${number(p)} pass` : `${number(f)} of ${number(all)} fail`, { size: 22, weight: 680, anchor: 'start' });
    sheet.text(0, y + 26, [k > 0 ? `${number(k)} left out` : '', s.seconds > 0 ? `${number(s.seconds)} seconds` : '', worth > 1 ? `a dot is ${worth} tests` : ''].filter(Boolean).join(', ') || 'a dot is a test', { size: 15, tone: 'soft', anchor: 'start' });
  });
  s.names.forEach((n, i) => sheet.part(() => { sheet.dot(4, y + 58 + i * 24, 1.5); sheet.text(18, y + 58 + i * 24, n, { size: 15, weight: 580, anchor: 'start' }); }));
  return sheet;
}

export function pipeline(s: MoreOf<'pipeline'>): Sheet {
  const sheet = new Sheet();
  const W = Math.max(...s.stages.flatMap((g) => [width(g.name, 16, 660), ...g.jobs.map((j) => width(j.name, 15, 600) + width(j.time, 13) + 62)]));
  const step = W + 62;
  s.stages.forEach((g, i) => {
    const x = i * step;
    sheet.part(() => {
      sheet.text(x, -44, g.name, { size: 16, weight: 660, anchor: 'start' });
      const ok = g.jobs.every((j) => j.state === 'ok');
      if (i < s.stages.length - 1) sheet.row([[x + W + 10, 0], [x + W + 48, 0]], { size: 0.5, tone: ok ? 'sea' : 'soft', arrow: ok });
    });
    g.jobs.forEach((j, k) => sheet.part(() => {
      const y = k * 48;
      sheet.chip(x + W / 2, y, W, 34, { r: 11, reach: 13, strong: j.state === 'waiting' ? 0.3 : 0.66, tone: j.state === 'ok' ? 'sea' : j.state === 'waiting' ? 'soft' : 'ink' });
      const cx = x + 18;
      if (j.state === 'ok') sheet.row([[cx - 6, y], [cx - 2, y + 5], [cx + 7, y - 6]], { size: 0.62, tone: 'sea', every: 4 });
      else if (j.state === 'failed') for (const d of [-5, 0, 5]) { sheet.dot(cx + d, y + d, 0.85); if (d !== 0) sheet.dot(cx + d, y - d, 0.85); }
      else if (j.state === 'running') sheet.live([cx - 9, y - 9, cx + 9, y + 9], (t, pen) => { for (let a = 0; a < 8; a++) pen(cx + 7 * Math.cos((a * Math.PI) / 4), y + 7 * Math.sin((a * Math.PI) / 4), 0.3 + 0.6 * (1 - ((((t * 8 - a) % 8) + 8) % 8) / 8)); });
      else sheet.dot(cx, y, 0.6, 'soft');
      sheet.text(x + 34, y, j.name, { size: 15, weight: 600, anchor: 'start', clear: false, tone: j.state === 'waiting' ? 'soft' : 'ink' });
      if (j.time !== '') sheet.text(x + W - 12, y, j.time, { size: 13, tone: 'soft', anchor: 'end', clear: false });
    }));
  });
  return sheet;
}

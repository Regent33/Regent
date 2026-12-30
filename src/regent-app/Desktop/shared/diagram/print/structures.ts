// How a computer keeps things: in a queue or on a stack, in a chain, in a hash
// table, and in memory with arrows from names to what they mean.
import { placeOf } from '../algorithms';
import type { MoreOf } from '../kinds';
import { bezier, width, wrap } from './lines';
import { type At, Sheet, type Tone } from './press';

const cell = (sheet: Sheet, x: number, y: number, w: number, h: number, text: string, fill?: Tone) => {
  sheet.chip(x, y, w, h, { r: 11, reach: 16, strong: 0.66, ...(fill === undefined ? {} : { fill }) });
  sheet.lines(x, y, wrap(text, w - 14, 16, 2, 600), { size: 16, weight: 600, clear: false, tone: fill === undefined ? 'ink' : 'paper' }, 1.12);
};

export function queue(s: MoreOf<'queue'>): Sheet {
  const sheet = new Sheet();
  const n = s.items.length;
  const w = Math.min(150, Math.max(74, ...s.items.map((i) => width(i, 16, 600) + 30)));
  if (s.kind === 'stack') {
    const step = 60;
    const top = -(n - 1) * step;
    s.items.forEach((item, i) => sheet.part(() => cell(sheet, 0, -i * step, w, 42, item, i === n - 1 ? 'sea' : undefined)));
    sheet.part(() => {
      sheet.row(bezier([-w / 2 - 120, top - 40], [-w / 2 - 60, top - 92], [-40, top - 96], [-26, top - 40]), { size: 0.5, tone: 'sea', arrow: true });
      sheet.text(-w / 2 - 124, top - 18, 'In', { size: 16, weight: 650 });
    });
    sheet.part(() => {
      sheet.row(bezier([26, top - 40], [40, top - 96], [w / 2 + 60, top - 92], [w / 2 + 120, top - 40]), { size: 0.5, arrow: true });
      sheet.text(w / 2 + 124, top - 16, 'Out', { size: 16, weight: 650 });
    });
    sheet.part(() => sheet.text(0, 56, 'The last one in is the first one out', { size: 17, weight: 620 }));
    return sheet;
  }
  const step = w + 30;
  // The front stands on the right, where the arrows lead.
  s.items.forEach((item, i) => sheet.part(() => {
    const x = (n - 1 - i) * step;
    cell(sheet, x, 0, w, 44, item, i === 0 ? 'sea' : undefined);
    if (i < n - 1) sheet.row([[x - w / 2 - 25, 0], [x - w / 2 - 5, 0]], { size: 0.4, tone: 'soft', flow: true, every: 6 });
  }));
  const [l, r] = [-w / 2, (n - 1) * step + w / 2];
  sheet.part(() => { sheet.row([[l - 96, 0], [l - 20, 0]], { size: 0.52, tone: 'sea', arrow: true }); sheet.text(l - 100, -26, 'In', { size: 16, weight: 650, anchor: 'start' }); });
  sheet.part(() => { sheet.row([[r + 18, 0], [r + 94, 0]], { size: 0.52, arrow: true }); sheet.text(r + 98, -26, 'Out', { size: 16, weight: 650, anchor: 'end' }); });
  sheet.part(() => sheet.text((l + r) / 2, 68, 'The first one in is the first one out', { size: 17, weight: 620 }));
  return sheet;
}

export function linked(s: MoreOf<'linked'>): Sheet {
  const sheet = new Sheet();
  const w = Math.min(130, Math.max(66, ...s.items.map((i) => width(i, 17, 600) + 30)));
  const [step, per, rowH] = [w + 64, Math.max(3, Math.min(5, Math.floor(860 / (w + 64)))), 104];
  // Rows run to the right and back, so no arrow has to cross the whole width.
  const at = (i: number): At => { const row = Math.floor(i / per); const k = i % per; return [(row % 2 === 0 ? k : per - 1 - k) * step, row * rowH]; };
  s.items.forEach((item, i) => sheet.part(() => {
    const [x, y] = at(i);
    cell(sheet, x, y, w, 44, item, i === 0 ? 'ink' : undefined);
    const last = i === s.items.length - 1;
    if (last && s.loop) return;
    const [nx, ny] = at(i + 1);
    if (last) {
      const side = Math.floor(i / per) % 2 === 0 ? 1 : -1;
      sheet.row([[x + side * (w / 2 + 12), y], [x + side * (w / 2 + 46), y]], { size: 0.5, tone: 'soft', arrow: true });
      return void sheet.text(x + side * (w / 2 + 72), y, 'End', { size: 15, tone: 'soft', weight: 620 });
    }
    const down = ny !== y;
    const side = nx > x ? 1 : -1;
    const lane = s.double ? 8 : 0;
    const go = (a: At, b: At, tone: Tone) => sheet.row([a, b], { size: 0.52, tone, arrow: true });
    if (down) { go([x - lane * 2, y + 32], [x - lane * 2, ny - 32], 'sea'); if (s.double) go([x + lane * 2, ny - 32], [x + lane * 2, y + 32], 'soft'); }
    else { go([x + side * (w / 2 + 12), y - lane], [nx - side * (w / 2 + 12), y - lane], 'sea'); if (s.double) go([nx - side * (w / 2 + 12), y + lane], [x + side * (w / 2 + 12), y + lane], 'soft'); }
  }));
  if (s.loop && s.items.length > 2) sheet.part(() => {
    const [[ax, ay], [bx, by]] = [at(s.items.length - 1), at(0)];
    const low = ay === by ? ay + 92 : ay;
    sheet.row(ay === by ? bezier([ax, ay + 34], [ax - 20, low], [bx + 20, low], [bx, by + 34], 60) : [[ax - w / 2 - 14, ay], [bx - w / 2 - 34, ay], [bx - w / 2 - 34, by], [bx - w / 2 - 14, by]], { size: 0.5, tone: 'sea', arrow: true });
  });
  return sheet;
}

export function hash(s: MoreOf<'hash'>): Sheet {
  const sheet = new Sheet();
  const places = Math.round(s.places);
  const keys = [...new Set(s.keys)];
  const w = Math.max(64, ...keys.map((k) => width(k, 16, 600) + 26));
  const H = Math.max(keys.length * 46, places * 54);
  const ky = (i: number) => ((i + 0.5) * H) / keys.length;
  const py = (i: number) => ((i + 0.5) * H) / places;
  const [mid, far] = [170, 340];
  const held = Array.from({ length: places }, (_, p) => keys.filter((k) => placeOf(k, places) === p));
  sheet.part(() => {
    sheet.disc(mid, H / 2, 50, { strong: 0.5, soft: 40 });
    sheet.lines(mid, H / 2, ['Add up', 'the letters'], { size: 15, weight: 640 });
  });
  keys.forEach((k, i) => sheet.part(() => {
    const y = ky(i);
    const p = placeOf(k, places);
    sheet.text(0, y, k, { size: 17, weight: 620, anchor: 'end' });
    const more = held[p].length > 1;
    sheet.row(bezier([14, y], [70, y], [90, H / 2 + (y - H / 2) * 0.12], [mid - 48, H / 2 + (y - H / 2) * 0.16], 30), { size: 0.36, tone: more ? 'sea' : 'soft', flow: true });
  }));
  held.forEach((list, p) => sheet.part(() => {
    const y = py(p);
    if (list.length > 0) sheet.row(bezier([mid + 50, H / 2 + (y - H / 2) * 0.16], [mid + 90, H / 2 + (y - H / 2) * 0.3], [far - 80, y], [far - 32, y], 40), { size: 0.4, tone: list.length > 1 ? 'sea' : 'ink', arrow: true });
    cell(sheet, far, y, 38, 38, String(p), list.length > 1 ? 'sea' : 'ink');
    list.forEach((k, i) => {
      const x = far + 62 + w / 2 + i * (w + 42);
      sheet.row([[x - w / 2 - 34, y], [x - w / 2 - 10, y]], { size: 0.4, tone: 'soft', every: 6, flow: true });
      cell(sheet, x, y, w, 36, k);
    });
  }));
  const shared = held.filter((l) => l.length > 1).length;
  sheet.part(() => sheet.text(far / 2 + 60, H + 30, shared > 0 ? `The rest after dividing by ${places} is the place. Two at one place stand in a chain.` : `The rest after dividing by ${places} is the place, so one look finds each.`, { size: 15, tone: 'soft' }));
  return sheet;
}

export function memory(s: MoreOf<'memory'>): Sheet {
  const sheet = new Sheet();
  const rowH = 48;
  const known = new Set(s.heap.map((h) => h.name));
  const w = Math.max(150, ...s.stack.map((v) => width(v.name, 16, 620) + width(v.value, 15) + 74));
  const hw = Math.max(130, ...s.heap.map((h) => Math.min(230, width(h.value || h.name, 15) + 36)));
  const gapH = Math.max(76, (s.stack.length * rowH) / Math.max(1, s.heap.length));
  const spot = new Map(s.heap.map((h, i): [string, At] => [h.name, [w / 2 + 150 + hw / 2, i * gapH + gapH / 2 - rowH / 2]]));
  sheet.part(() => sheet.text(-w / 2, -48, 'Stack', { size: 17, weight: 660, anchor: 'start' }));
  s.stack.forEach((v, i) => sheet.part(() => {
    const y = i * rowH;
    sheet.row([[-w / 2, y + 23], [w / 2, y + 23]], { size: 0.28, tone: 'soft' });
    sheet.text(-w / 2 + 6, y, v.name, { size: 16, weight: 620, anchor: 'start' });
    const to = known.has(v.to) ? spot.get(v.to)! : undefined;
    if (to === undefined) return void sheet.text(w / 2 - 6, y, v.value || v.to, { size: 15, anchor: 'end', tone: 'soft' });
    sheet.disc(w / 2 - 14, y, 9, { soft: 3, tone: 'sea' });
    sheet.row(bezier([w / 2 + 4, y], [w / 2 + 70, y], [to[0] - hw / 2 - 76, to[1]], [to[0] - hw / 2 - 16, to[1]], 50), { size: 0.5, tone: 'sea', arrow: true });
  }));
  if (s.heap.length > 0) sheet.part(() => sheet.text(w / 2 + 150, -48, 'Heap', { size: 17, weight: 660, anchor: 'start' }));
  s.heap.forEach((h) => sheet.part(() => {
    const [x, y] = spot.get(h.name)!;
    const lines = wrap(h.value || h.name, hw - 24, 15, 2);
    sheet.chip(x, y, hw, lines.length * 19 + 24, { r: 12, reach: 24 });
    sheet.lines(x, y, lines, { size: 15, clear: false });
  }));
  return sheet;
}

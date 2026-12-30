// What genes do: copy themselves, become proteins, and change. The letters are
// worked out, never taken over from the model.
import type { MoreOf } from '../../kinds';
import { amino, AMINO, asDna, asRna, change, codons, partner } from '../../living';
import { plate } from '../lines';
import { clamp, Sheet, type Tone } from '../press';
import { beads, during, onto, ring, smooth, stamp, TAU } from './shapes';
import { note } from './tags';

/** A and G are the long letters, T and C the short ones: a rung is always one of each. */
const LONG = /[AG]/;
const LOOP = 11;
export function replication(s: MoreOf<'replication'>): Sheet {
  const sheet = new Sheet();
  const dna = asDna(s.dna);
  const [L, R, step] = [-352, 352, 27];
  const fork = (t: number) => L + 262 + 300 * smooth(((t + 3.2) % LOOP) / (LOOP - 1.4));
  const show = (t: number) => { const q = (t + 3.2) % LOOP; return during(q, 0, 0.5) * (1 - during(q, LOOP - 0.5, LOOP)); };
  /** How far a strand lies from the middle: wound up ahead of the fork, wide open behind it. */
  const off = (x: number, xf: number) => (x > xf ? 19 * Math.cos((x - xf) / 27) : 19 + 49 * smooth((xf - x) / 120));
  /** Below, a piece starts at the fork and grows away from it. */
  const low = (x: number, end: number, xf: number) => during(xf, end + 60 + (end - x) * 0.6, end + 82 + (end - x) * 0.6);
  sheet.part(() => {
    sheet.live([L, -92, R, 92], (t, put) => {
      const [xf, on] = [fork(t), show(t)];
      for (let x = L; x <= R; x += 7.4) for (const side of [-1, 1]) put(x, side * off(x, xf), 0.86 * on, 'ink');
      for (let i = 0, x = L + 12; x <= R; x += step, i++) {
        const letter = dna[i % dna.length];
        const y = off(x, xf);
        const reach = Math.min(Math.abs(y), 19);
        for (const side of [-1, 1] as const) {
          const far = (side < 0 ? LONG.test(letter) : !LONG.test(letter)) ? 1.24 : 0.7;
          for (let j = 1; j <= 3; j++) put(x, side * (Math.abs(y) - (reach * far * j) / 3.5), 0.5 * on * clamp(reach / 8), 'soft');
          // New letters come only where the fork has passed.
          const made = side < 0 ? during(xf - x, 74, 96) : low(x, L + 6 + (Math.floor(i / 5) + 1) * 5 * step, xf);
          if (made > 0.03) for (let j = 1; j <= 3; j++) put(x, side * (Math.abs(y) - 38 + (reach * (1.94 - far) * j) / 3.5), 0.5 * made * on, 'soft');
        }
      }
      // Above in one go; below piece by piece, against the way of the fork.
      for (let x = L; x < xf - 74; x += 7.4) put(x, -off(x, xf) + 38, 0.95 * on, 'sea');
      for (let end = L + 6 + 5 * step; end < xf; end += 5 * step) for (let x = end - 14; x >= end - 5 * step; x -= 7.4) { const made = low(x, end, xf); if (made > 0.03) put(x, off(x, xf) - 38, 0.95 * made * on, 'sea'); }
      stamp(put, beads(ring(0, 0, 17, 31), 0.8, 7), xf + 4, 0, 'ink', 0.12 * Math.sin(t * 6), 1, on);
      stamp(put, beads(ring(0, 0, 24, 18), 0.62, 6.6), xf - 78, -49, 'ink', 0, 1, on);
    });
  });
  sheet.part(() => { sheet.text(L, -118, 'Two copies', { size: 16, weight: 640, anchor: 'start' }); sheet.text(L, -98, 'each half old, half new', { size: 13, tone: 'soft', anchor: 'start' }); });
  sheet.part(() => { sheet.text(R, -118, 'One double strand', { size: 16, weight: 640, anchor: 'end' }); sheet.text(R, -98, 'is unwound and opened', { size: 13, tone: 'soft', anchor: 'end' }); });
  sheet.part(() => { sheet.lines(0, 118, ['Helicase opens the strand, polymerase adds the letters that fit:', 'above in one go, below piece by piece'], { size: 14, tone: 'soft' }, 1.36); });
  // The same for the letters of the model.
  const other = partner(dna);
  const w = Math.min(28, 300 / dna.length);
  [[dna, other, -190], [dna, other, 190]].forEach(([, , x], k) => sheet.part(() => {
    const left = (x as number) - ((dna.length - 1) * w) / 2;
    [...dna].forEach((_, i) => {
      const [up, low] = [dna[i], other[i]];
      const at = left + i * w;
      for (const y of [196, 206]) sheet.dot(at, y, 0.42, 'soft');
      sheet.text(at, 180, up, { size: 17, weight: 680, tone: k === 0 ? 'ink' : 'sea' });
      sheet.text(at, 222, low, { size: 17, weight: 680, tone: k === 0 ? 'sea' : 'ink' });
    });
    sheet.row([[left - 10, 164], [left + (dna.length - 1) * w + 10, 164]], { size: 0.7, tone: k === 0 ? 'ink' : 'sea' });
    sheet.row([[left - 10, 238], [left + (dna.length - 1) * w + 10, 238]], { size: 0.7, tone: k === 0 ? 'sea' : 'ink' });
  }));
  return sheet;
}

/** One amino acid: a round bead with its short name. */
function bead(sheet: Sheet, x: number, y: number, a: string, tone: Tone, r = 25): void {
  stamp(onto(sheet), beads(ring(0, 0, r), 0.82, 7), x, y, tone);
  stamp(onto(sheet), beads(ring(0, 0, r - 8), 0.3, 7), x, y, tone);
  sheet.text(x, y, AMINO[a][0], { size: 15, weight: 660, tone: tone === 'sea' ? 'sea' : 'ink' });
}
export function translation(s: MoreOf<'translation'>): Sheet {
  const sheet = new Sheet();
  const all = asRna(s.sequence);
  // It begins at the start sign AUG, if there is one.
  const from = Math.max(0, all.indexOf('AUG'));
  const triples = codons(all.slice(from)).slice(0, 9);
  const stop = triples.findIndex((c) => amino(c) === '*');
  const shown = stop < 0 ? triples : triples.slice(0, stop + 1);
  const [W, n] = [78, shown.length];
  const x = (i: number) => (i - (n - 1) / 2) * W;
  const left = x(0) - W / 2 - 14;
  const names = (y: number, name: string, what: string) => { sheet.text(left, y - 8, name, { size: 16, weight: 650, anchor: 'end' }); sheet.text(left, y + 11, what, { size: 13, tone: 'soft', anchor: 'end' }); };
  const letters = (i: number, y: number, code: string, tone: Tone) => [...code].forEach((c, j) => sheet.text(x(i) + (j - 1) * 21, y, c, { size: 18, weight: 660, tone }));
  sheet.part(() => names(0, 'DNA', 'template strand'));
  shown.forEach((c, i) => sheet.part(() => { letters(i, 0, partner(asDna(c)), 'ink'); sheet.row([[x(i) - 34, 18], [x(i) + 34, 18]], { size: 0.8, every: 7 }); for (const d of [-21, 0, 21]) for (const y of [34, 44, 54]) sheet.dot(x(i) + d, y, 0.4, 'soft'); }));
  sheet.part(() => names(78, 'mRNA', 'the copy'));
  shown.forEach((c, i) => sheet.part(() => { sheet.row([[x(i) - 34, 70 - 10], [x(i) + 34, 60]], { size: 0.66, tone: 'sea', every: 7, flow: true }); letters(i, 80, c, 'sea'); for (const d of [-28, 28]) for (const y of [96, 103]) sheet.dot(x(i) + d, y, 0.42, 'soft'); sheet.row([[x(i) - 28, 109], [x(i) + 28, 109]], { size: 0.42, tone: 'soft', every: 7 }); }));
  sheet.part(() => names(196, 'Protein', 'bead by bead'));
  shown.forEach((c, i) => sheet.part(() => {
    const a = amino(c);
    for (const y of [120, 129, 138, 147, 156]) sheet.dot(x(i), y, 0.46, 'soft');
    if (a === '*') return void sheet.text(x(i), 196, 'Stop', { size: 16, weight: 660, tone: 'soft' });
    bead(sheet, x(i), 196, a, 'ink');
    if (i + 1 < n && amino(shown[i + 1]) !== '*') sheet.row([[x(i) + 32, 196], [x(i + 1) - 32, 196]], { size: 0.8, every: 7 });
  }));
  // The ribosome steps from one triple to the next.
  const many = Math.max(1, stop < 0 ? n : n - 1);
  sheet.part(() => {
    const [big, small] = [ring(0, 0, 46, 40, 0, Math.PI, TAU), ring(0, 0, 46, 26, 0, 0, Math.PI)];
    sheet.live([x(0) - 50, 40, x(n - 1) + 50, 232], (t, put) => {
      const q = ((t + 0.5) / 1.5) % (many + 0.6);
      const i = Math.min(many - 1, Math.floor(q) + (q % 1 > 0.7 ? smooth((q % 1 - 0.7) / 0.3) : 0));
      const at = x(Math.max(0, i));
      stamp(put, beads(big, 0.92, 7), at, 84, 'sea');
      stamp(put, beads(small, 0.92, 7), at, 90, 'sea');
      const now = Math.round(i);
      for (let j = 0; j <= now; j++) stamp(put, beads(ring(0, 0, 33), j === now ? 0.8 * clamp((q % 1) * 3) : 0.34, 7), x(j), 196, 'sea');
    });
  });
  const chain = shown.filter((c) => amino(c) !== '*').map((c) => AMINO[amino(c)][1]).join(', ');
  sheet.part(() => { note(sheet, 0, 254, chain.charAt(0).toUpperCase() + chain.slice(1), Math.max(300, n * W), { size: 14 }); });
  return sheet;
}

const SAYS: Record<ReturnType<typeof change>['kind'], string> = {
  none: 'Nothing changed', silent: 'A silent change: the protein stays the same', missense: 'One bead is another now', nonsense: 'A stop comes too early: the protein is cut short', shift: 'Every triple after it is read wrong', insert: 'Letters were added: the protein gets longer', delete: 'Letters are missing: the protein gets shorter',
};
export function mutation(s: MoreOf<'mutation'>): Sheet {
  const sheet = new Sheet();
  const rna = /U/.test(s.before.toUpperCase());
  const show = rna ? asRna : asDna;
  const [a, b] = [show(s.before).slice(0, 27), show(s.after).slice(0, 27)];
  const what = change(a, b);
  const step = Math.min(27, 640 / Math.max(a.length, b.length));
  const wide = Math.max(a.length, b.length) * step;
  const gap = Math.max(0, what.more);
  const lost = Math.max(0, -what.more);
  const line = (code: string, y: number, name: string, fresh: boolean) => {
    const at = (i: number) => (i + 0.5) * step - wide / 2;
    sheet.part(() => sheet.text(-wide / 2, y - 34, name, { size: 16, weight: 650, anchor: 'start' }));
    const trip = codons(code);
    const others = codons(fresh ? a : b).map(amino);
    let ended = false;
    [...code].forEach((_, i) => { if (i % 3 === 0) sheet.part(() => {
      for (let j = i; j < Math.min(i + 3, code.length); j++) {
        const hit = what.at >= 0 && (fresh ? j >= what.at && j < what.at + Math.max(gap, what.more === 0 ? 1 : 0) || (what.more === 0 && a[j] !== b[j]) : (what.more === 0 && a[j] !== b[j]) || (j >= what.at && j < what.at + lost));
        if (hit) { sheet.mark(plate(at(j) - step * 0.45, y - 15, step * 0.9, 30, 8), fresh ? 'sea' : 'ink'); sheet.text(at(j), y, code[j], { size: 18, weight: 700, tone: 'paper', clear: false }); }
        else sheet.text(at(j), y, code[j], { size: 18, weight: 620 });
      }
      const t = trip[i / 3];
      if (t === undefined || ended) return;
      const m = amino(t);
      const mid = at(i + 1);
      sheet.row([[mid - step * 1.15, y + 22], [mid + step * 1.15, y + 22]], { size: 0.5, tone: 'soft', every: 7 });
      for (const d of [32, 40]) sheet.dot(mid, y + d, 0.42, 'soft');
      if (m === '*') { ended = true; sheet.text(mid, y + 68, 'Stop', { size: 16, weight: 680, tone: fresh && others[i / 3] !== '*' ? 'sea' : 'ink' }); } else bead(sheet, mid, y + 70, m, fresh && others[i / 3] !== m ? 'sea' : 'ink', Math.min(24, step));
    }); });
  };
  line(a, 0, s.names[0] ?? 'Before', false);
  sheet.part(() => { sheet.row([[0, 112], [0, 142]], { size: 0.6, tone: 'sea', arrow: true }); });
  line(b, 208, s.names[1] ?? 'After', true);
  if (what.at >= 0) sheet.part(() => {
    // A ring around the change, that beats.
    const at = (what.at + Math.max(1, gap) / 2) * step - wide / 2;
    const half = ((gap || 1) - 1) * step * 0.5;
    sheet.live([at - 36 - half, 170, at + 36 + half, 246], (t, put) => { const k = (t * 0.7) % 1; stamp(put, beads(ring(0, 0, 18 + 13 * k + half, 20 + 13 * k), 0.8 * (1 - k), 7), at, 208, 'sea'); });
  });
  const [x, y] = [codons(a).map(amino), codons(b).map(amino)];
  const says = what.kind === 'missense' ? `${AMINO[x[what.codon]][1]} became ${AMINO[y[what.codon]][1]}` : SAYS[what.kind];
  sheet.part(() => { const words = s.effect === '' ? says.charAt(0).toUpperCase() + says.slice(1) : `${says.charAt(0).toUpperCase() + says.slice(1)}: ${s.effect}`; note(sheet, 0, 332, words, Math.max(420, wide), { size: 17, weight: 640, tone: 'ink' }); });
  return sheet;
}

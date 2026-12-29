// A formula that opens downward like a folder: every part set in type, how it
// hangs on the one above, what it means, and what it is worth.
import type { MoreOf } from '../kinds';
import { type Given, type Part, splitFormula } from '../splitFormula';
import { plainSign } from '../texSigns';
import { width, wrap } from './lines';
import { about } from './mechanics';
import { type At, Sheet } from './press';
import { type Box, setFormula } from './tex';

/** So many rows can be taken in at once; what would be more stays folded. */
const MOST = 26;
interface Row { part: Part; deep: number; up?: Row; box: Box; y: number; says: string[] }

/** Opens the tree level by level until the rows are used up. */
function opened(root: Part): Set<Part> {
  const open = new Set<Part>();
  let [left, level] = [MOST - 1, [root]];
  while (level.length > 0) {
    const below: Part[] = [];
    for (const p of level) if (p.kids.length > 0 && p.kids.length <= left) { open.add(p); left -= p.kids.length; below.push(...p.kids); }
    level = below;
  }
  return open;
}

export function breakdown(s: MoreOf<'breakdown'>): Sheet {
  const sheet = new Sheet();
  const root = splitFormula(s.formula);
  const given: Given = new Map(Object.entries(s.values).map(([k, v]) => [plainSign(k), v]));
  const means = new Map(s.parts.map((p) => [plainSign(p.symbol), p.means]));
  const named = new Set([...means.keys(), ...given.keys()]);
  const open = opened(root);
  const rows: Row[] = [];
  const walk = (part: Part, deep: number, up?: Row): void => {
    const key = plainSign(part.tex).replace(/^−/, '');
    const said = means.get(key) ?? part.what;
    const row: Row = { part, deep, up, box: setFormula(part.tex, deep === 0 ? 40 : deep === 1 ? 27 : 22, named), y: 0, says: wrap([part.role, said].filter((x) => x !== '').join(', '), 260, 15, 2) };
    rows.push(row);
    if (open.has(part)) for (const kid of part.kids) walk(kid, deep + 1, row);
  };
  walk(root, 0);

  const step = 40;
  let y = 0;
  rows.forEach((r, i) => { y += r.box.up + (i === 0 ? 0 : i === 1 ? 44 : 12); r.y = y; y += r.box.down; });
  const says = Math.max(0, ...rows.slice(1).map((r) => r.deep * step + r.box.w)) + 56;
  const worth = says + Math.max(0, ...rows.slice(1).flatMap((r) => r.says.map((l) => width(l, 15, 560)))) + 40;
  const values = rows.map((r) => r.part.worth(given).map(about).join(' or '));
  const top = rows[0].box;
  sheet.part(() => {
    const mid = (top.down - top.up) / 2;
    sheet.chip(top.w / 2, mid + rows[0].y, top.w + 48, top.up + top.down + 30, { tone: 'sea', strong: 0.6, reach: 34 });
    top.draw(sheet, 0, rows[0].y);
    // An expression by itself has its answer right at the top.
    if (values[0] !== '') sheet.text(top.w + 44, rows[0].y, `= ${values[0]}`, { size: 28, weight: 680, anchor: 'start', tone: 'sea' });
  });
  rows.slice(1).forEach((r, k) => sheet.part(() => {
    const x = r.deep * step;
    const from: At = [x - step + 10, r.up!.y + (r.deep === 1 ? r.up!.box.down + 14 : r.up!.box.down + 2)];
    sheet.row([from, [from[0], r.y], [x - 8, r.y]], { size: 0.32, tone: open.has(r.part) ? 'sea' : 'soft', flow: true, every: 7 });
    r.box.draw(sheet, x, r.y);
    sheet.row([[x + r.box.w + 12, r.y], [says - 12, r.y]], { size: 0.16, tone: 'soft' });
    sheet.lines(says, r.y, r.says, { size: 15, anchor: 'start', tone: r.part.kids.length > 0 ? 'soft' : 'ink' });
    const value = values[k + 1];
    // A number is its own value; saying it twice helps nobody.
    if (value !== '' && !/^−?[\d.,]+$/.test(plainSign(r.part.tex))) sheet.text(worth, r.y, `= ${value}`, { size: 16, weight: 660, anchor: 'start', tone: r.part.kids.length > 0 ? 'ink' : 'sea' });
  }));
  return sheet;
}

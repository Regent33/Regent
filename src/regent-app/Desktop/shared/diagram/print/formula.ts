// Formulas on the paper: what they say, and what each letter in them means.
import { plainSign } from '../texSigns';
import { width, wrap } from './lines';
import { Sheet } from './press';
import { setFormula } from './tex';

/** One line under the other, the last one with a glow; and what its letters mean. */
export function formulaSheet({ lines, parts }: { lines: string[]; parts: { symbol: string; means: string }[] }): Sheet {
  const sheet = new Sheet();
  const named = new Set(parts.map((p) => plainSign(p.symbol)));
  const size = lines.length > 2 ? 34 : 46;
  const boxes = lines.map((l) => setFormula(l, size, named));
  const most = Math.max(...boxes.map((b) => b.w));
  let y = 0;
  boxes.forEach((b, i) => {
    const last = i === boxes.length - 1;
    // The last one stands in a glow, which needs room of its own.
    y += b.up + (i === 0 ? 0 : last ? 62 : 26);
    const at = y;
    sheet.part(() => {
      if (last) sheet.chip(0, at + (b.down - b.up) / 2, b.w + 52, b.up + b.down + 34, { tone: 'sea', strong: 0.62, reach: 40 });
      b.draw(sheet, -b.w / 2, at);
    });
    y += b.down;
  });
  const long = Math.max(...parts.map((p) => width(plainSign(p.symbol), 20, 650)), 0);
  const left = -Math.min(most / 2, 170);
  y += 76;
  for (const p of parts) {
    const means = wrap(p.means, 330, 16, 2);
    sheet.part(() => {
      const mid = y + (means.length - 1) * 10;
      sheet.text(left + long, mid, plainSign(p.symbol), { size: 20, weight: 650, anchor: 'end', tone: 'sea', italic: /^[A-Za-z]$/.test(p.symbol) });
      sheet.row([[left + long + 14, mid], [left + long + 58, mid]], { size: 0.3, tone: 'soft', flow: true });
      sheet.lines(left + long + 72, mid, means, { size: 16, anchor: 'start' });
    });
    y += means.length * 20 + 14;
  }
  return sheet;
}

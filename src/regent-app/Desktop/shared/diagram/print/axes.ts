// The two axes of a graph with round numbers on them, and the way from values
// to places on the sheet.
import { niceStep } from '../figureLayout';
import { number } from './lines';
import type { Sheet } from './press';

export interface Frame { x: (v: number) => number; y: (v: number) => number; w: number; h: number }
interface Look { w?: number; h?: number; xName?: string; yName?: string; /** Numbers along x; false: the caller writes its own. */ ticks?: boolean; yTicks?: boolean }

export function frame(sheet: Sheet, [x0, x1]: readonly [number, number], [y0, y1]: readonly [number, number], { w = 600, h = 340, xName = '', yName = '', ticks = true, yTicks = true }: Look = {}): Frame {
  const x = (v: number) => ((v - x0) / (x1 - x0 || 1)) * w;
  const y = (v: number) => h - ((v - y0) / (y1 - y0 || 1)) * h;
  // The axes cross at zero when it is in sight, else they stand at the edges.
  const [ax, ay] = [x0 <= 0 && x1 >= 0 ? x(0) : 0, y0 <= 0 && y1 >= 0 ? y(0) : h];
  sheet.part(() => {
    sheet.row([[-10, ay], [w + 26, ay]], { size: 0.26, tone: 'soft', arrow: true, flow: false });
    if (yTicks) sheet.row([[ax, h + 10], [ax, -26]], { size: 0.26, tone: 'soft', arrow: true, flow: false });
    const along = (from: number, to: number, put: (v: number) => void) => {
      const step = niceStep(to - from, 7);
      for (let v = Math.ceil(from / step - 1e-9) * step; v <= to + step * 1e-6; v += step) if (Math.abs(v) > step / 2 || (from >= 0 && from > 0)) put(Math.round(v / step) * step);
    };
    if (ticks) along(x0, x1, (v) => { sheet.dot(x(v), ay, 0.62, 'soft'); sheet.text(x(v), ay + 20, number(v), { size: 14, tone: 'soft' }); });
    if (yTicks) along(y0, y1, (v) => { sheet.dot(ax, y(v), 0.62, 'soft'); sheet.text(ax - 14, y(v), number(v), { size: 14, tone: 'soft', anchor: 'end' }); });
    if (xName !== '') sheet.text(w, ay + 42, xName, { size: 15, tone: 'soft', anchor: 'end' });
    if (yName !== '') sheet.text(ax + 16, -22, yName, { size: 15, tone: 'soft', anchor: 'start' });
  });
  return { x, y, w, h };
}
/** A little more than the values need, never less; from zero when they are near it. */
export function room(values: readonly number[], zero = false): [number, number] {
  let [a, b] = [Math.min(...values), Math.max(...values)];
  if (zero || (a > 0 && a < b * 0.4)) a = Math.min(a, 0);
  const span = b - a || Math.abs(b) || 1;
  return [a === 0 ? 0 : a - span * 0.08, b + span * 0.1];
}

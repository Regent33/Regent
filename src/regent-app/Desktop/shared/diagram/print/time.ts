// Over time: a timeline, a plan of tasks, and how a day felt.
import { bezier, through, wrap } from './lines';
import { type At, clamp, Sheet } from './press';

export interface Moment {
  label: string;
  detail?: string;
}

/** Moments on a line of dots. More than six go on in a second line, back again. */
export function timeline(steps: readonly Moment[]): Sheet {
  const sheet = new Sheet();
  const n = steps.length;
  const per = n > 6 ? Math.ceil(n / 2) : n;
  const colW = per > 5 ? 168 : 196;
  const spots = steps.map((_, i): At => {
    const row = Math.floor(i / per);
    const k = row === 0 ? i : per - 1 - (i - per);
    return [k * colW, row * 236 + Math.sin(k * 1.35) * 16];
  });
  steps.forEach((s, i) => {
    sheet.part(() => {
      const [x, y] = spots[i];
      const next = spots[i + 1];
      const last = i === n - 1;
      if (next !== undefined) {
        const turn = next[1] - y > 100;
        const way = turn
          ? bezier([x, y], [x + 120, y + 20], [next[0] + 120, next[1] - 20], next, 60)
          : bezier([x, y], [(x + next[0]) / 2, y], [(x + next[0]) / 2, next[1]], next);
        for (const side of [0, 8]) sheet.row(way.map(([a, b]): At => [a, b + side - 4]).slice(4, -4), { size: side === 0 ? 0.5 : 0.3 });
      } else if (n > 1) {
        const dir = Math.floor(i / per) === 0 ? 1 : -1;
        for (let k = 0; k < 9; k++) sheet.dot(x + dir * (34 + k * 8), y - 4, 0.42 * (1 - k / 9));
      }
      sheet.disc(x, y, last ? 24 : 18, { tone: last ? 'sea' : 'ink', soft: 7 });
      const lines = wrap(s.label, colW - 26, 19, 2, 650);
      const more = s.detail === undefined ? [] : wrap(s.detail, colW - 26, 15, 4);
      lines.forEach((l, k) => sheet.text(x, y - 44 - (lines.length - 1 - k) * 22, l, { size: 19, weight: 650 }));
      more.forEach((l, k) => sheet.text(x, y + 46 + k * 19, l, { size: 15, tone: 'soft' }));
    });
  });
  return sheet;
}

/** What happens when: every task a band of dots over its days or weeks. */
export function plan({
  tasks,
  from,
  to,
  ticks,
}: {
  tasks: { name: string; from: number; to: number; done?: number }[];
  from: number;
  to: number;
  ticks?: string[];
}): Sheet {
  const sheet = new Sheet();
  const W = 640;
  const x = (v: number) => ((v - from) / (to - from || 1)) * W;
  const names = ticks ?? Array.from({ length: Math.min(12, to - from) }, (_, i) => String(from + i + 1));
  const step = W / names.length;
  const rows = tasks.length * 54;
  sheet.part(() =>
    names.forEach((t, i) => {
      sheet.text(i * step + step / 2, -26, t, { size: 14, tone: 'soft' });
      if (i > 0) for (let y = -8; y < rows; y += 16) sheet.dot(Math.round((i * step) / 8) * 8, y, 0.16, 'soft');
    }),
  );
  tasks.forEach((t, i) =>
    sheet.part(() => {
      const y = Math.round((i * 54 + 22) / 8) * 8;
      const [a, b] = [x(t.from), x(t.to)];
      const till = a + (b - a) * clamp(t.done ?? 0);
      sheet.lines(-22, y, wrap(t.name, 190, 16, 2), { size: 16, anchor: 'end' }, 1.15);
      sheet.field([a + 3, y - 12, b - 3, y + 12], (px, py) => {
        const end = clamp(Math.min(px - a, b - px) / 10 + 0.25);
        const s = (Math.abs(py - y) < 3 ? 1 : Math.abs(py - y) < 11 ? 0.86 : 0.4) * end;
        return px <= till ? [s, 'sea'] : [s * 0.62, 'ink'];
      });
    }),
  );
  return sheet;
}

/** Regent's glasses, for the best moment. */
function glasses(sheet: Sheet, x: number, y: number, k = 3): void {
  const rows = ['11111111111111111', '.1111111.1111111.', '.1111111.1111111.', '..11111...11111..'];
  const box = (cx: number, cy: number) => `M${x + (cx - 8.5) * k} ${y + cy * k}h${k + 0.2}v${k + 0.2}h${-k - 0.2}z`;
  let [frame, shine] = ['', ''];
  rows.forEach((r, j) =>
    [...r].forEach((c, i) => {
      if (c === '1') frame += box(i, j);
    }),
  );
  for (const [i, j] of [
    [3, 2],
    [4, 1],
    [11, 2],
    [12, 1],
  ] as const)
    shine += box(i, j);
  sheet.mark(frame, 'ink', [x - 9 * k, y, x + 9 * k, y + 5 * k]);
  sheet.mark(shine, 'paper');
}

/** How it feels, step by step: a hill of dots, his glasses on the best moment. */
export function journey(sections: readonly { name: string; steps: { label: string; score: number }[] }[]): Sheet {
  const sheet = new Sheet();
  const all = sections.flatMap((s) => s.steps.map((t) => ({ ...t, section: s.name })));
  const colW = all.length > 7 ? 116 : 142;
  const H = 210;
  const at = all.map((s, i): At => [i * colW, H - ((clamp(s.score, 1, 5) - 1) / 4) * 170 - 20]);
  const best = all.reduce((b, s, i) => (s.score > all[b].score ? i : b), 0);
  const curve = through([[-colW / 2, at[0][1] + 14], ...at, [(all.length - 0.5) * colW, at[at.length - 1][1] + 14]]);
  const height = (x: number) => {
    const j = curve.findIndex((p) => p[0] >= x);
    if (j <= 0) return curve[0][1];
    const [a, b] = [curve[j - 1], curve[j]];
    return a[1] + ((b[1] - a[1]) * (x - a[0])) / (b[0] - a[0] || 1);
  };
  let col = 0;
  for (const s of sections) {
    const [from, to] = [(col - 0.5) * colW, (col + s.steps.length - 0.5) * colW];
    const first = col;
    sheet.part(() => {
      sheet.field(
        [from + 3, 0, to - 3, H],
        (x, y) => {
          const top = height(x);
          return y < top + 6 ? 0 : 0.62 * (1 - (y - top) / (H + 26 - top)) ** 1.3;
        },
        'sea',
      );
      sheet.row(
        curve.filter((p) => p[0] >= from + 2 && p[0] <= to - 2),
        { size: 0.62, tone: 'sea', every: 7 },
      );
      s.steps.forEach((t, k) => {
        const [x, y] = at[first + k];
        sheet.dot(x, y, 1.6, 'ink');
        if (first + k === best) glasses(sheet, x, y - 30);
        sheet.lines(x, H + 26 + (wrap(t.label, colW - 14, 15, 3).length - 1) * 9, wrap(t.label, colW - 14, 15, 3), { size: 15 });
      });
      sheet.text((from + to) / 2, H + 108, s.name, { size: 16, weight: 650 });
      if (sections.length > 1)
        sheet.row(
          [
            [from + 18, H + 90],
            [to - 18, H + 90],
          ],
          { size: 0.24, tone: 'soft' },
        );
    });
    col += s.steps.length;
  }
  return sheet;
}

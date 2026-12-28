// Classes of a program: parents above, what they hold, and how they use each other.
import { bezier, width } from './lines';
import { between, place } from './place';
import { Sheet } from './press';

/** A method shows its brackets, whether they were written or not. */
const called = (m: string) => (m.includes('(') ? m : `${m}()`);

export interface ClassBox {
  name: string;
  fields: string[];
  methods: string[];
}

export function classes(
  all: readonly ClassBox[],
  links: readonly { from: string; to: string; kind: 'inherits' | 'has' | 'uses'; label?: string }[],
): Sheet {
  const sheet = new Sheet();
  const nodes = all.map((c) => ({ id: c.name, label: c.name }));
  // A parent stands above its children.
  const edges = links.map((l) => ({ from: l.to, to: l.from, link: l }));
  const size = new Map(
    all.map((c) => {
      const rows = [...c.fields, ...c.methods.map(called)];
      return [
        c.name,
        {
          w: Math.max(118, width(c.name, 17, 640) + 44, ...rows.map((r) => width(r, 14) + 40)),
          h: 40 + rows.length * 21 + (rows.length > 0 ? 18 : 0),
        },
      ] as const;
    }),
  );
  const { at } = place(nodes, edges, size, true, [96, 72]);
  for (const c of all) {
    sheet.part(() => {
      const b = { ...at.get(c.name)!, r: 16 };
      sheet.chip(b.x, b.y, b.w, b.h, { r: 16, strong: 0.7 });
      const top = b.y - b.h / 2;
      const only = c.fields.length + c.methods.length === 0;
      const x0 = b.x - b.w / 2;
      sheet.mark(
        `M${x0} ${top + 40}v-24a16 16 0 0 1 16 -16h${b.w - 32}a16 16 0 0 1 16 16v24${only ? `a16 16 0 0 1 -16 0h${-(b.w - 32)}a16 16 0 0 1 -16 0` : ''}z`,
        'ink',
      );
      sheet.text(b.x, top + 20, c.name, { weight: 640, tone: 'paper', clear: false });
      [...c.fields, ...c.methods.map(called)].forEach((r, i) => {
        const y = top + 60 + i * 21;
        sheet.dot(x0 + 18, y, i < c.fields.length ? 0.5 : 0.75, i < c.fields.length ? 'soft' : 'sea');
        sheet.text(x0 + 30, y, r, { size: 14, anchor: 'start', clear: false });
      });
      for (const e of edges) {
        if (e.to !== c.name || e.from === c.name) continue;
        const a = { ...at.get(e.from)!, r: 16 };
        const line = bezier([b.x, b.y], [b.x, (a.y + b.y) / 2], [a.x, (a.y + b.y) / 2], [a.x, a.y], 80);
        const seen = between(line, b, a, 10, 20);
        if (seen.length < 2) continue;
        sheet.row(seen, {
          arrow: e.link.kind !== 'has',
          tone: e.link.kind === 'inherits' ? 'sea' : 'ink',
          size: e.link.kind === 'uses' ? 0.26 : 0.44,
        });
        const tip = seen[seen.length - 1];
        if (e.link.kind === 'has') sheet.dot(tip[0], tip[1], 1.6);
        const mid = seen[Math.floor(seen.length / 2)];
        sheet.text(mid[0], mid[1], e.link.label ?? { inherits: 'is a', has: 'has', uses: 'uses' }[e.link.kind], { size: 13, tone: 'soft' });
      }
    });
  }
  return sheet;
}

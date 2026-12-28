// A chart of an Office file: its kind, its rows of numbers and their colours.
import { type Theme, colorIn } from './color';
import { type XmlNode, at, deep, every, isOn, num } from './xml';

export type ChartKind = 'column' | 'bar' | 'line' | 'area' | 'pie';
export interface Series {
  readonly name: string;
  readonly color: string;
  readonly values: readonly (number | undefined)[];
  /** Of each slice of a pie. */ readonly colors: readonly (string | undefined)[];
}
export interface Chart {
  readonly kind: ChartKind;
  readonly title: string;
  readonly labels: readonly string[];
  readonly series: readonly Series[];
  readonly stacked: boolean;
  /** The hole of a doughnut, 0 to 1. */ readonly hole: number;
  readonly legend: boolean;
  /** Of the words, and how big they are in px. */
  readonly ink?: string;
  readonly size: number;
  /** Draws the numbers beside or on the shapes, the lines across, the two axes. */
  readonly numbers: boolean;
  readonly grid: boolean;
  readonly labelled: boolean;
  readonly measured: boolean;
}
/** The cells a chart draws, for a workbook that knows them better than the chart's own copy. */
export type Cells = (ref: string) => (string | number | undefined)[] | undefined;

const KINDS: Record<string, ChartKind> = {
  barChart: 'column',
  bar3DChart: 'column',
  lineChart: 'line',
  line3DChart: 'line',
  areaChart: 'area',
  area3DChart: 'area',
  pieChart: 'pie',
  pie3DChart: 'pie',
  doughnutChart: 'pie',
};
const MOST = 500;

/** The words or numbers of a series: a copy in the chart, or the cells it names. */
function points(node: XmlNode | undefined, cells?: Cells): (string | number | undefined)[] {
  const source = node?.kids[0];
  if (source === undefined) return [];
  const ref = at(source, 'f')?.text;
  const known = ref === undefined ? undefined : cells?.(ref);
  if (known !== undefined) return known.slice(0, MOST);
  const cache = source.kids.find((kid) => /Cache$/.test(kid.name)) ?? source;
  const out: (string | undefined)[] = Array.from({ length: Math.min(MOST, num(at(cache, 'ptCount')?.attrs.val)) });
  for (const pt of deep(cache, 'pt')) if (num(pt.attrs.idx) < MOST) out[num(pt.attrs.idx)] = at(pt, 'v')?.text;
  return out;
}

export function chartOf(root: XmlNode | undefined, theme: Theme, cells?: Cells): Chart | undefined {
  const chart = at(root, 'chartSpace/chart');
  const plots = at(chart, 'plotArea')?.kids.filter((kid) => KINDS[kid.name] !== undefined) ?? [];
  const plot = plots[0];
  if (plot === undefined) return undefined;
  const kind = KINDS[plot.name]!;
  const grouping = at(plot, 'grouping')?.attrs.val ?? '';
  const all = plots.flatMap((one) => every(one, 'ser'));
  const color = (node: XmlNode | undefined) => colorIn(at(node, 'spPr/solidFill'), theme) ?? colorIn(at(node, 'spPr/ln/solidFill'), theme);
  const accent = (i: number) => `#${theme[`accent${(i % 6) + 1}`]}`;
  const series = all.map((one, i): Series => {
    const own = new Map(every(one, 'dPt').map((dot) => [num(at(dot, 'idx')?.attrs.val), color(dot)]));
    const values = points(at(one, 'val'), cells).map((v) =>
      v === undefined || v === '' || Number.isNaN(Number(v)) ? undefined : Number(v),
    );
    return {
      name: String(points(at(one, 'tx'), cells)[0] ?? at(one, 'tx/v')?.text ?? ''),
      color: color(one) ?? accent(i),
      values,
      colors: values.map((_, n) => own.get(n) ?? (kind === 'pie' ? accent(n) : undefined)),
    };
  });
  const labels =
    all.map((one) => points(at(one, 'cat'), cells)).find((list) => list.length > 0) ?? series[0]?.values.map((_, i) => i + 1) ?? [];
  const title = at(chart, 'title');
  const area = at(chart, 'plotArea');
  const [across, up] = [at(area, 'catAx') ?? at(area, 'dateAx'), at(area, 'valAx')];
  const words = [across, up, at(root, 'chartSpace'), at(chart, 'legend')].flatMap((one) => deep(at(one, 'txPr'), 'defRPr'));
  const ink = words.map((one) => colorIn(at(one, 'solidFill'), theme)).find(Boolean);
  const shown = [plot, ...all].map((one) => at(one, 'dLbls')).filter((one) => one !== undefined);
  return {
    kind: kind === 'column' && at(plot, 'barDir')?.attrs.val === 'bar' ? 'bar' : kind,
    title: isOn(at(chart, 'autoTitleDeleted'))
      ? ''
      : deep(title, 't')
          .map((t) => t.text)
          .join('') ||
        String(points(at(title, 'tx'), cells)[0] ?? '') ||
        (title !== undefined && series.length === 1 ? series[0]!.name : ''),
    labels: labels.map((label) => String(label ?? '')),
    series,
    stacked: /stacked/i.test(grouping),
    hole: plot.name === 'doughnutChart' ? num(at(plot, 'holeSize')?.attrs.val, 50) / 100 : 0,
    legend: at(chart, 'legend') !== undefined && (series.length > 1 || kind === 'pie'),
    size: num(words.map((one) => one.attrs.sz).find(Boolean), 1000) / 75,
    ...(ink === undefined ? {} : { ink }),
    numbers: shown.some((one) => at(one, 'showVal')?.attrs.val === '1' || at(one, 'showPercent')?.attrs.val === '1'),
    grid: at(up, 'majorGridlines') !== undefined,
    labelled: at(across, 'delete')?.attrs.val !== '1',
    measured: at(up, 'delete')?.attrs.val !== '1',
  };
}

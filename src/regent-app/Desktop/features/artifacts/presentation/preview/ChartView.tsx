'use client';
// A chart of a document, drawn again from its numbers in its own colours. The
// numbers can be read by a screen reader as a table.
import { t } from '@/shared/i18n/t';
import type { Chart } from '../../domain/office/chart';
import { scaleFor, short } from '../../domain/office/chartScale';

interface Box {
  readonly x: number;
  readonly y: number;
  readonly w: number;
  readonly h: number;
}

function Pie({ chart, box }: { chart: Chart; box: Box }) {
  const [series] = chart.series;
  const values = (series?.values ?? []).map((v) => Math.max(0, v ?? 0));
  const all = values.reduce((a, b) => a + b, 0) || 1;
  const [r, cx, cy] = [Math.min(box.w, box.h) / 2, box.x + box.w / 2, box.y + box.h / 2];
  let from = 0;
  return values.map((value, i) => {
    const [a, b] = [from, from + (value / all) * 2 * Math.PI];
    from = b;
    if (value === 0) return null;
    const spot = (turn: number, reach: number) => `${cx + reach * Math.sin(turn)} ${cy - reach * Math.cos(turn)}`;
    const [far, end, inner] = [b - a > Math.PI ? 1 : 0, Math.min(b, a + 2 * Math.PI - 0.0001), r * chart.hole];
    const middle = (a + b) / 2;
    return (
      <g key={i}>
        <path
          fill={series!.colors[i]}
          stroke="var(--leaf)"
          strokeWidth={1.5}
          d={`M${spot(a, r)}A${r} ${r} 0 ${far} 1 ${spot(end, r)}${inner > 0 ? `L${spot(end, inner)}A${inner} ${inner} 0 ${far} 0 ${spot(a, inner)}Z` : `L${cx} ${cy}Z`}`}
        />
        {chart.numbers && value / all > 0.04 && (
          <text
            x={spot(middle, r * 0.65).split(' ')[0]}
            y={spot(middle, r * 0.65).split(' ')[1]}
            textAnchor="middle"
            dominantBaseline="central"
            fill="var(--leaf)"
          >
            {Math.round((value / all) * 100)}%
          </text>
        )}
      </g>
    );
  });
}

function Axes({ chart, box }: { chart: Chart; box: Box }) {
  const { series, labels, stacked, kind, size } = chart;
  const flat = kind === 'bar';
  const count = Math.max(labels.length, ...series.map((one) => one.values.length), 1);
  const sums = Array.from({ length: count }, (_, i) => series.reduce((n, one) => n + (one.values[i] ?? 0), 0));
  const scale = scaleFor(stacked ? sums : series.flatMap((one) => one.values.filter((v) => v !== undefined)));
  const longest = flat
    ? Math.min(box.w * 0.32, Math.max(...labels.map((l) => l.length), 1) * size * 0.56)
    : Math.max(...scale.steps.map((n) => short(n).length)) * size * 0.6;
  const [left, foot] = [
    (flat ? chart.labelled : chart.measured) ? longest + 8 : 0,
    (flat ? chart.measured : chart.labelled) ? size * 1.7 : 0,
  ];
  const plot: Box = { x: box.x + left, y: box.y + size * 0.6, w: box.w - left, h: box.h - foot - size * 0.6 };
  const at = (v: number) => (v - scale.low) / (scale.high - scale.low);
  const along = (v: number) => (flat ? plot.x + at(v) * plot.w : plot.y + (1 - at(v)) * plot.h);
  const room = (flat ? plot.h : plot.w) / count;
  const middle = (i: number) => (flat ? plot.y : plot.x) + room * (i + 0.5);
  // Names that would run into each other: every second, third, ... only.
  const every = flat
    ? Math.ceil((size * 1.2) / room)
    : Math.ceil((Math.max(...labels.map((l) => Math.min(l.length, 14)), 1) * size * 0.58) / room);
  const bars = kind === 'column' || flat;
  const thick = (room * 0.72) / (stacked ? 1 : series.length);
  const under = Array.from({ length: count }, () => 0);
  return (
    <>
      {scale.steps.map((n) => (
        <g key={n}>
          {(chart.grid || n === 0) && (
            <path
              stroke="currentColor"
              strokeOpacity={n === 0 ? 0.45 : 0.16}
              d={flat ? `M${along(n)} ${plot.y}V${plot.y + plot.h}` : `M${plot.x} ${along(n)}H${plot.x + plot.w}`}
            />
          )}
          {chart.measured && (
            <text
              x={flat ? along(n) : plot.x - 8}
              y={flat ? plot.y + plot.h + size * 1.3 : along(n)}
              textAnchor={flat ? 'middle' : 'end'}
              dominantBaseline={flat ? undefined : 'central'}
            >
              {short(n)}
            </text>
          )}
        </g>
      ))}
      {chart.labelled &&
        labels.map((label, i) =>
          i % every !== 0 ? null : (
            <text
              key={i}
              x={flat ? plot.x - 8 : middle(i)}
              y={flat ? middle(i) : plot.y + plot.h + size * 1.4}
              textAnchor={flat ? 'end' : 'middle'}
              dominantBaseline={flat ? 'central' : undefined}
            >
              {label.length > 24 ? `${label.slice(0, 23)}…` : label}
            </text>
          ),
        )}
      {series.map((one, s) => {
        const spots = one.values.map((v, i) => {
          const low = stacked ? under[i]! : 0;
          if (stacked) under[i] = low + (v ?? 0);
          return v === undefined ? undefined : { i, v, from: along(low), to: along(low + v) };
        });
        if (bars) {
          return spots.map((spot) => {
            if (spot === undefined) return null;
            const side = middle(spot.i) - (thick * (stacked ? 1 : series.length)) / 2 + (stacked ? 0 : thick * s);
            const [start, long] = [Math.min(spot.from, spot.to), Math.abs(spot.to - spot.from)];
            return (
              <g key={`${s}-${spot.i}`}>
                <rect
                  fill={one.colors[spot.i] ?? one.color}
                  {...(flat
                    ? { x: start, y: side, width: long, height: thick * 0.94 }
                    : { x: side, y: start, width: thick * 0.94, height: long })}
                />
                {chart.numbers && (
                  <text
                    x={flat ? spot.to + 5 : side + thick * 0.47}
                    y={flat ? side + thick / 2 : spot.to - 5}
                    textAnchor={flat ? 'start' : 'middle'}
                    dominantBaseline={flat ? 'central' : undefined}
                  >
                    {short(spot.v)}
                  </text>
                )}
              </g>
            );
          });
        }
        const seen = spots.filter((spot) => spot !== undefined);
        const line = seen.map((spot) => `${middle(spot.i)} ${spot.to}`).join('L');
        return (
          <g key={s}>
            {kind === 'area' && seen.length > 0 && (
              <path
                fill={one.color}
                fillOpacity={0.65}
                d={`M${line}${[...seen]
                  .reverse()
                  .map((spot) => `L${middle(spot.i)} ${spot.from}`)
                  .join('')}Z`}
              />
            )}
            {seen.length > 0 && (
              <path fill="none" stroke={one.color} strokeWidth={2.5} strokeLinejoin="round" strokeLinecap="round" d={`M${line}`} />
            )}
            {kind === 'line' &&
              count <= 40 &&
              seen.map((spot) => <circle key={spot.i} cx={middle(spot.i)} cy={spot.to} r={3.5} fill={one.color} />)}
          </g>
        );
      })}
    </>
  );
}

export function ChartView({ chart, width, height }: { chart: Chart; width: number; height: number }) {
  const { series, labels, title, size, kind } = chart;
  const pie = kind === 'pie';
  const legend = chart.legend
    ? pie
      ? labels.map((name, i) => [name, series[0]?.colors[i]] as const)
      : series.map((one) => [one.name, one.color] as const)
    : [];
  const head = title === '' ? 0 : size * 2;
  const rows = Math.ceil((legend.reduce((n, [name]) => n + name.length * size * 0.55 + size * 2.4, 0) || 0) / Math.max(1, width - 20));
  const box = { x: 12, y: head + 8, w: width - 24, h: Math.max(20, height - head - 16 - rows * size * 1.7) };
  return (
    <figure className="relative m-0 size-full overflow-hidden" style={{ color: chart.ink ?? 'var(--leaf-soft)', fontSize: size }}>
      <svg aria-hidden viewBox={`0 0 ${width} ${height}`} className="block size-full" fill="currentColor">
        {title !== '' && (
          <text x={width / 2} y={size * 1.7} textAnchor="middle" fontSize={size * 1.25} fontWeight={600}>
            {title}
          </text>
        )}
        {pie ? <Pie chart={chart} box={box} /> : <Axes chart={chart} box={box} />}
      </svg>
      {legend.length > 0 && (
        <div aria-hidden className="absolute inset-x-2 bottom-1 flex flex-wrap justify-center gap-x-3 leading-[1.5]">
          {legend.map(([name, color], i) => (
            <span key={i} className="flex items-center gap-1.5">
              <i className="size-[0.7em] rounded-[2px]" style={{ background: color }} />
              {name}
            </span>
          ))}
        </div>
      )}
      <table className="sr-only">
        <caption>{`${t().artifacts.chart}: ${title}`}</caption>
        <tbody>
          {series.map((one, s) => (
            <tr key={s}>
              <th>{one.name}</th>
              {one.values.map((v, i) => (
                <td key={i}>{`${labels[i] ?? ''} ${v ?? ''}`}</td>
              ))}
            </tr>
          ))}
        </tbody>
      </table>
    </figure>
  );
}

'use client';
// A sheet as a table with letters above and numbers beside it. The head and the
// frozen rows and columns stay in sight, and what floats over the cells (charts,
// pictures) stands where its cell is.
import { type CSSProperties, memo, useLayoutEffect, useMemo, useRef, useState } from 'react';
import { t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';
import type { Cell, Sheet } from '../../domain/office/sheetGrid';
import type { CellStyle } from '../../domain/office/sheetLook';
import { ChartView } from './ChartView';

const [HEAD, SIDE] = [24, 46];
/** Rows at once, and how many come with "Show more". */
const [FIRST, MORE] = [200, 800];
/** An almost empty sheet still looks like one. */
const [LEAST_ROWS, LEAST_COLUMNS] = [32, 14];
const USUAL = 64;

const letters = (i: number): string => (i >= 26 ? letters(Math.floor(i / 26) - 1) : '') + String.fromCharCode(65 + (i % 26));
const sums = (all: readonly number[]) => all.reduce<number[]>((out, n) => [...out, out.at(-1)! + n], [0]);
const thick = (line: unknown) => Number.parseInt(String(line ?? 0), 10);
// What lies over what, from 1 up: frozen columns, charts, frozen rows, where the
// two meet, the numbers at the side, the frozen ones, the letters, the frozen
// ones, the corner.
const LINE = 'inset -1px -1px 0 var(--leaf-line)';

function cellCss(cell: Cell | undefined, look: CellStyle | undefined, free: boolean, lines: boolean): CSSProperties {
  const css = (look?.css ?? {}) as CSSProperties;
  return {
    ...css,
    // A cell with a frame or a colour of its own hides the sheet's thin lines, as in Excel.
    ...(lines && !Object.keys(css).some((name) => /^b(order|ackground)/.test(name)) ? { boxShadow: LINE } : {}),
    ...(cell === undefined ? {} : { textAlign: css.textAlign ?? cell.side, ...(cell.color === undefined ? {} : { color: cell.color }) }),
    whiteSpace: look?.wraps ? 'pre-wrap' : 'pre',
    // Words run on over empty cells beside them, numbers never do.
    overflow: free && !look?.wraps ? 'visible' : 'hidden',
    lineHeight: 1.2,
  };
}

export const Grid = memo(function Grid({ sheet, looks }: { sheet: Omit<Sheet, 'name' | 'cut'>; looks: readonly CellStyle[] }) {
  const s = t().artifacts;
  const [most, setMost] = useState(FIRST);
  const [real, setReal] = useState<{ tops: readonly number[]; frozen: readonly number[] }>({ tops: [], frozen: [] });
  const body = useRef<HTMLTableSectionElement>(null);
  const { floating, frozen, merged } = sheet;
  const widths = useMemo(
    () => [...sheet.widths, ...Array.from({ length: Math.max(0, LEAST_COLUMNS - sheet.widths.length) }, () => USUAL)],
    [sheet],
  );
  const needed = Math.max(LEAST_ROWS, sheet.rows.length, ...floating.map((one) => one.row + Math.ceil((one.dy + one.height) / 20) + 1));
  const count = Math.min(needed, most);
  const rows = Array.from({ length: count }, (_, i) => sheet.rows[i] ?? { index: i, height: 20, cells: [] });
  const lefts = sums(widths);
  const cells = useMemo(() => sheet.rows.map((row) => new Map(row.cells.map((cell) => [cell.column, cell]))), [sheet]);
  const lookAt = (r: number, c: number): CSSProperties => looks[cells[r]?.get(c)?.look ?? -1]?.css ?? {};
  // Of two lines between cells the thicker is drawn, by one of them. (Joined
  // borders would do that too, but leave a gap around cells that are pinned.)
  const once = (r: number, c: number): CSSProperties => {
    const own = lookAt(r, c);
    return {
      ...(thick(lookAt(r, c - 1).borderRight) >= thick(own.borderLeft) ? { borderLeft: 0 } : {}),
      ...(thick(lookAt(r - 1, c).borderBottom) >= thick(own.borderTop) ? { borderTop: 0 } : {}),
      ...(thick(lookAt(r, c + 1).borderLeft) > thick(own.borderRight) ? { borderRight: 0 } : {}),
      ...(thick(lookAt(r + 1, c).borderTop) > thick(own.borderBottom) ? { borderBottom: 0 } : {}),
    };
  };
  // Cells under a merged one are not drawn.
  const covered = useMemo(() => {
    const under = new Set<string>();
    for (const [place, { down, across }] of merged) {
      const [r, c] = place.split(',').map(Number) as [number, number];
      for (let i = r; i < Math.min(r + down, count); i++)
        for (let j = c; j < Math.min(c + across, widths.length); j++) if (i !== r || j !== c) under.add(`${i},${j}`);
    }
    return under;
  }, [merged, count, widths]);

  // Rows can be taller than the file says, so their places are taken from the page.
  useLayoutEffect(() => {
    const drawn = [...(body.current?.rows ?? [])];
    const last = drawn.at(-1);
    const end = last === undefined ? 0 : last.offsetTop + last.offsetHeight;
    setReal({
      tops: floating.map((one) => (drawn[one.row]?.offsetTop ?? end) + one.dy),
      // Half a pixel up: no gap between two of them that something could shine through.
      frozen: drawn.slice(0, frozen.rows).map((row, i) => row.offsetTop - i * 0.5),
    });
  }, [floating, frozen, count]);

  const pin = (r: number, c: number): CSSProperties => {
    const [down, across] = [r < frozen.rows, c < frozen.columns];
    return down || across
      ? {
          position: 'sticky',
          zIndex: !down ? 1 : across ? 4 : 3,
          backgroundColor: 'var(--leaf)',
          ...(down ? { top: real.frozen[r] ?? HEAD } : {}),
          ...(across ? { left: SIDE + lefts[c]! } : {}),
        }
      : {};
  };
  const head = 'sticky bg-(--leaf-head) text-[11px] font-normal text-(--leaf-soft) shadow-[inset_-1px_-1px_0_var(--leaf-line)]';
  return (
    <div className="relative w-max bg-(--leaf) pb-3 text-[13px] text-(--leaf-ink) select-text">
      <table className="table-fixed border-separate border-spacing-0" style={{ width: SIDE + lefts.at(-1)! }}>
        <colgroup>
          <col style={{ width: SIDE }} />
          {widths.map((width, i) => (
            <col key={i} style={{ width }} />
          ))}
        </colgroup>
        <thead>
          <tr style={{ height: HEAD }}>
            <td className={`${head} top-0 left-0 z-9`} />
            {widths.map((width, i) => (
              <th
                key={i}
                scope="col"
                className={`${head} top-0 z-7 overflow-hidden`}
                style={i < frozen.columns ? { left: SIDE + lefts[i]!, zIndex: 8 } : undefined}
              >
                {width > 0 && letters(i)}
              </th>
            ))}
          </tr>
        </thead>
        <tbody ref={body}>
          {rows.map((row, r) =>
            row.height === 0 ? (
              <tr key={r} hidden />
            ) : (
              <tr key={r} style={{ height: row.height }}>
                <th
                  scope="row"
                  className={`${head} left-0 z-5 text-center tabular-nums`}
                  style={r < frozen.rows ? { top: real.frozen[r] ?? HEAD, zIndex: 6 } : undefined}
                >
                  {r + 1}
                </th>
                {widths.map((_, c) => {
                  if (covered.has(`${r},${c}`)) return null;
                  const [cell, area] = [cells[r]?.get(c), merged.get(`${r},${c}`)];
                  const look = looks[cell?.look ?? 0];
                  const free = cell?.side === 'left' && area === undefined && (cells[r]?.get(c + 1)?.text ?? '') === '';
                  return (
                    <td
                      key={c}
                      className="px-0.75 py-0"
                      {...(area === undefined
                        ? {}
                        : { colSpan: Math.min(area.across, widths.length - c), rowSpan: Math.min(area.down, count - r) })}
                      title={cell?.open ? s.excelWorksOut : undefined}
                      style={{
                        ...pin(r, c),
                        ...cellCss(cell, cell === undefined ? undefined : look, free, sheet.lines),
                        ...once(r, c),
                        ...(cell?.open ? { color: 'var(--leaf-soft)', fontStyle: 'italic' } : {}),
                      }}
                    >
                      {cell?.text}
                    </td>
                  );
                })}
              </tr>
            ),
          )}
        </tbody>
      </table>
      {floating.map((one, i) => (
        <div
          key={i}
          className="absolute z-2 border border-(--leaf-line) bg-(--leaf)"
          style={{
            left: SIDE + (lefts[one.column] ?? lefts.at(-1)!) + one.dx,
            top: real.tops[i] ?? 0,
            width: one.width,
            height: one.height,
          }}
        >
          {one.chart !== undefined ? (
            <ChartView chart={one.chart} width={one.width} height={one.height} />
          ) : (
            <img src={one.picture} alt={one.alt} className="size-full" />
          )}
        </div>
      ))}
      {needed > most && (
        <Button variant="secondary" size="sm" className="sticky left-4 mt-3 bg-paper" onClick={() => setMost(most + MORE)}>
          {s.more}
        </Button>
      )}
    </div>
  );
});

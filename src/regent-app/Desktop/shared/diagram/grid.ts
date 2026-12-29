// A grid of short cells with headed rows and columns, checked: a Punnett
// square, a truth table, a times table (print/boards draws it).
import { capStr } from './presentCoerce';

export type GridRow = { label: string; cells: string[] };
export type GridSpec = { type: 'grid'; title: string; columns: string[]; rows: GridRow[] };

const CAP = { columns: 6, rows: 8, cell: 24 } as const;

export function validateGrid(o: Record<string, unknown>, title: string): GridSpec | null {
  const columns = (Array.isArray(o.columns ?? o.headers) ? ((o.columns ?? o.headers) as unknown[]) : [])
    .slice(0, CAP.columns)
    .map((c) => capStr(String(c ?? ''), CAP.cell) ?? '');
  if (columns.length === 0) return null;
  const cell = (c: unknown) => capStr(typeof c === 'number' ? String(c) : c, CAP.cell) ?? '';
  const rows: GridRow[] = [];
  for (const r of (Array.isArray(o.rows) ? o.rows : []).slice(0, CAP.rows)) {
    const row: Record<string, unknown> = Array.isArray(r) ? { cells: r } : ((r ?? {}) as Record<string, unknown>);
    const raw = Array.isArray(row.cells) ? row.cells : [];
    const cells = columns.map((_, i) => cell(raw[i]));
    rows.push({ label: cell(row.label), cells });
  }
  return rows.length > 0 ? { type: 'grid', title, columns, rows } : null;
}

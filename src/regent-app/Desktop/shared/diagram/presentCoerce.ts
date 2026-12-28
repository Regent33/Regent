// The shared intake helpers of the diagram trust gate: caps, and nodes and
// edges written as strings or objects. Split from presentValidate (file-size
// rule) so the newer types (presentMore) use the same gate.
import type { PresentEdge, PresentNode } from './presentSpec';

export const CAP = {
  nodes: 16, edges: 24, steps: 12, items: 4, branches: 8, children: 8,
  slices: 8, messages: 16, sections: 6, points: 12, label: 160, title: 100,
} as const;

export const capStr = (v: unknown, max: number): string | null =>
  typeof v === 'string' && v.trim().length >= 1 && v.length <= max ? v.trim() : null;

// A node may be a bare string ("Sunlight") or an object ({id?, label}). id
// defaults to the label when absent.
export function coerceNodes(v: unknown): PresentNode[] | null {
  if (!Array.isArray(v) || v.length < 1 || v.length > CAP.nodes) return null;
  const out: PresentNode[] = [];
  for (const raw of v) {
    if (typeof raw === 'string') {
      const s = capStr(raw, CAP.label);
      if (!s) return null;
      out.push({ id: s, label: s });
    } else if (raw && typeof raw === 'object') {
      const o = raw as Record<string, unknown>;
      const label = capStr(o.label, CAP.label) ?? capStr(o.name, CAP.label) ?? capStr(o.id, CAP.label);
      if (!label) return null;
      out.push({ id: capStr(o.id, CAP.label) ?? label, label });
    } else return null;
  }
  return out;
}

// Dangling edges are dropped (not fatal); a missing edges array ⇒ none.
export function coerceEdges(v: unknown, ids: Set<string>): PresentEdge[] {
  if (!Array.isArray(v)) return [];
  const out: PresentEdge[] = [];
  for (const raw of v.slice(0, CAP.edges)) {
    if (!raw || typeof raw !== 'object') continue;
    const o = raw as Record<string, unknown>;
    const from = capStr(o.from ?? o.source, CAP.label);
    const to = capStr(o.to ?? o.target, CAP.label);
    if (!from || !to || !ids.has(from) || !ids.has(to)) continue;
    const label = capStr(o.label, CAP.label);
    out.push({ from, to, ...(label ? { label } : {}) });
  }
  return out;
}

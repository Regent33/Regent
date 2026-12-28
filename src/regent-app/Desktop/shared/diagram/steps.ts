// Worked maths, checked: one line per step, with its move beside it ("subtract
// 3 from both sides"). For equations, simplifying, expanding, fractions.
import { capStr } from './presentCoerce';

export type Step = { expr: string; note?: string };
export type StepsSpec = { type: 'steps'; title: string; steps: Step[] };

const CAP = { steps: 8, expr: 60, note: 50 } as const;

export function validateSteps(o: Record<string, unknown>, title: string): StepsSpec | null {
  const raw = Array.isArray(o.steps ?? o.lines) ? ((o.steps ?? o.lines) as unknown[]) : [];
  const steps: Step[] = [];
  for (const s of raw.slice(0, CAP.steps)) {
    const r = (s ?? {}) as Record<string, unknown>;
    const expr = capStr(typeof s === 'string' ? s : (r.expr ?? r.math ?? r.line), CAP.expr);
    if (!expr) return null;
    const note = capStr(r.note ?? r.why ?? r.action, CAP.note);
    steps.push({ expr, ...(note ? { note } : {}) });
  }
  return steps.length > 0 ? { type: 'steps', title, steps } : null;
}

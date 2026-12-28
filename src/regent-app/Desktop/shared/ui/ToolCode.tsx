// The code disclosures under a tool row: one unified diff for a replace, or
// labelled before/code/patch blocks. Split out of MessageRow verbatim.
import { useMemo } from 'react';
import { diffLines } from '@/shared/ui/diffLines';

/** Single unified diff: removed lines (red) directly above their replacement
 * (teal), unchanged lines plain — instead of two separate scrollable
 * Before/After panels. Text keeps the theme's own text-secondary color (never
 * a tinted one) so contrast stays whatever that token already guarantees in
 * both light and dark mode; only a light background tint carries the color. */
export function DiffView({ before, after }: { before: string; after: string }) {
  const lines = useMemo(() => diffLines(before, after), [before, after]);
  return (
    <div className="max-h-80 overflow-auto py-1 font-mono text-[11px] leading-5">
      {/* `w-max min-w-full` is what makes each row's tint span the WHOLE line.
          These rows are block children of a horizontally scrolling box, so they
          size to its VISIBLE width, not its scroll width — a long line painted
          its highlight only as far as the viewport, so the color visibly cut
          off mid-row once scrolled. w-max grows this track to the widest line;
          min-w-full keeps short lines full-bleed. */}
      <div className="w-max min-w-full">
      {lines.map((line, index) => (
        <div
          key={index}
          className={`whitespace-pre px-3 text-text-secondary ${
            line.kind === 'removed'
              ? 'bg-(--line-removed)'
              : line.kind === 'added'
                ? 'bg-(--line-added)'
                : ''
          }`}
        >
          {line.text === '' ? ' ' : line.text}
        </div>
      ))}
      </div>
    </div>
  );
}

export function CodeDisclosure({ label, text }: { label: string; text: string }) {
  return (
    <div className="border-b border-border-subtle last:border-b-0">
      <p className="px-3 py-1 text-xs font-[550] text-text-tertiary">
        {label}
      </p>
      <pre className="max-h-80 overflow-auto whitespace-pre p-3 pt-1 font-mono text-[11px] leading-5 text-text-secondary">
        <code>{text}</code>
      </pre>
    </div>
  );
}

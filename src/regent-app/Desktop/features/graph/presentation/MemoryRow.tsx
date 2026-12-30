// How a memory looks in a list, and the mark its kind wears there and on the
// graph: a ball of coloured dots with a glyph, so colour is never the only sign.
import { t } from '@/shared/i18n/t';
import { kindColor, kindGlyph } from '@/features/graph/domain/kinds';
import type { GraphNode } from '@/features/graph/domain/memory';
import { MARK } from './dotted';

/** `from_session` → "From session", for a kind or link this App has no words for. */
export const plainName = (words: Record<string, string>, raw: string): string => {
  const spaced = raw.replace(/_/g, ' ').trim();
  return words[raw] ?? spaced.charAt(0).toUpperCase() + spaced.slice(1);
};
export const kindName = (kind: string): string => plainName(t().graph.kinds, kind);

export function KindMark({ kind, dark }: { kind: string; dark: boolean }) {
  return (
    <span
      aria-hidden
      className="relative flex size-4 shrink-0 items-center justify-center text-[9px] font-semibold leading-none text-surface"
    >
      <svg viewBox="-8 -8 16 16" className="absolute inset-0 size-full overflow-visible" fill={kindColor(kind, dark)}>
        <path d={MARK} />
      </svg>
      <span className="relative translate-x-px translate-y-px">{kindGlyph(kind)}</span>
    </span>
  );
}

export function MemoryRow({ node, dark }: { node: GraphNode; dark: boolean }) {
  return (
    <>
      <span className="mt-0.5">
        <KindMark kind={node.kind} dark={dark} />
      </span>
      <span className="line-clamp-2 min-w-0 flex-1 break-words text-[13px] leading-5">
        <span className="sr-only">{kindName(node.kind)}: </span>
        {node.name}
      </span>
    </>
  );
}

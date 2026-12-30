// The letter git's state has beside a file; a folder only has a dot.
import { t } from '@/shared/i18n/t';
import { LETTER, type Mark } from '@/features/workspace/domain/gitMarks';

export const INK: Record<Mark, string> = {
  new: 'text-accent-hover', changed: 'text-warning', deleted: 'text-danger', renamed: 'text-accent-hover', conflict: 'text-danger',
};

export function GitMark({ mark, dot = false }: { mark: Mark; dot?: boolean }) {
  const words = t().workspace.marks[mark];
  return (
    <span role="img" aria-label={words} title={words} className={`w-3 shrink-0 text-center font-mono text-[11px] ${INK[mark]}`}>
      {dot ? <span className="mx-auto block size-1.5 rounded-full bg-current" /> : LETTER[mark]}
    </span>
  );
}

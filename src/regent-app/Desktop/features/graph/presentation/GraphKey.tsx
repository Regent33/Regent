'use client';
// The graph's key: what each colour stands for, and how many there are. A
// click on a kind fades back all the others; a second click brings them back.
import { language, t } from '@/shared/i18n/t';
import { KindMark, kindName } from './MemoryRow';

interface Props {
  kinds: readonly { kind: string; count: number }[];
  picked?: string;
  onPick: (kind: string | undefined) => void;
  dark: boolean;
}

export function GraphKey({ kinds, picked, onPick, dark }: Props) {
  const s = t().graph;
  return (
    <div role="group" aria-label={s.kindsLabel} className="flex flex-col items-start gap-px">
      {kinds.map(({ kind, count }) => {
        const on = picked === kind;
        const name = kindName(kind);
        return (
          <button
            key={kind}
            type="button"
            aria-pressed={on}
            title={s.onlyKind(name)}
            onClick={() => onPick(on ? undefined : kind)}
            className={`flex min-h-7 cursor-pointer items-center gap-2 rounded-md py-1 pl-1.5 pr-3 text-xs transition-colors duration-150 ${
              on ? 'bg-sel text-text-primary' : 'text-text-secondary hover:bg-hover hover:text-text-primary'
            }`}
          >
            {/* Only the mark fades: the words must stay readable to be picked. */}
            <span className={`transition-opacity duration-150 ${picked === undefined || on ? '' : 'opacity-40'}`}>
              <KindMark kind={kind} dark={dark} />
            </span>
            {name}
            <span className="tabular-nums text-text-tertiary">{count.toLocaleString(language())}</span>
          </button>
        );
      })}
    </div>
  );
}

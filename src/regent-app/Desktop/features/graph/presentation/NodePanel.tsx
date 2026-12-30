'use client';
// The opened memory or page: its kind, what it says, and what it is linked to,
// grouped by how. A linked memory lights up on the graph while it is pointed
// at, and opens on a click, so the graph can be walked from here.
import { useEffect, useRef } from 'react';
import { t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';
import { CloseIcon } from '@/shared/ui/icons';
import { useRouter } from '@/shared/infrastructure/router/adapter';
import { isAboutYou, type GraphNode, type LinkGroup, YOU } from '@/features/graph/domain/memory';
import { Claims } from './Claims';
import { KindMark, kindName, MemoryRow, plainName } from './MemoryRow';

interface Props {
  node: GraphNode;
  links: readonly LinkGroup[];
  onOpen: (id: string) => void;
  onPoint: (id: string | undefined) => void;
  onClose: () => void;
  dark: boolean;
  words: { readonly label: string; readonly noLinks: string };
}

export function NodePanel({ node, links, onOpen, onPoint, onClose, dark, words }: Props) {
  const s = t().graph.panel;
  const router = useRouter();
  const top = useRef<HTMLDivElement>(null);
  const content = node.content.trim();

  // Each newly opened memory is read from its top, by eye or screen reader;
  // the row that opened it is gone, so focus would otherwise fall off the page.
  useEffect(() => {
    top.current?.focus({ preventScroll: true });
    top.current?.scrollTo(0, 0);
    onPoint(undefined);
  }, [node.id, onPoint]);

  return (
    <div
      ref={top}
      tabIndex={-1}
      role="region"
      aria-label={words.label}
      className="min-h-0 overflow-y-auto border-t border-stroke-tertiary pb-2 focus-visible:outline-none!"
    >
      <div className="flex items-center gap-2 pb-1 pl-4 pr-2 pt-2 text-xs text-text-tertiary">
        <KindMark kind={node.kind} dark={dark} />
        <span className="flex-1">{kindName(node.kind)}</span>
        <Button variant="ghost" size="iconSm" aria-label={s.close} title={s.close} onClick={onClose}>
          <CloseIcon className="size-3.5" />
        </Button>
      </div>
      <div className="select-text space-y-1.5 px-4 pb-4">
        {node.named && <h2 className="break-words text-base font-semibold text-text-primary">{node.name}</h2>}
        {node.claims !== undefined && content !== '' ? (
          <Claims claims={node.claims} />
        ) : (content === node.name && node.named) || node.id === YOU ? null : (
          <p className={`whitespace-pre-wrap break-words text-sm leading-relaxed ${node.named ? 'text-text-secondary' : 'text-text-primary'}`}>
            {content === '' ? s.noContent : content}
          </p>
        )}
        {isAboutYou(node.id) && (
          <Button variant="secondary" size="sm" onClick={() => router.push('/profiles')}>
            {s.changeAbout}
          </Button>
        )}
      </div>
      {links.length === 0 && <p className="px-4 pb-2 text-xs text-text-tertiary">{words.noLinks}</p>}
      {links.map(({ relation, nodes }) => (
        <section key={relation} className="border-t border-stroke-tertiary px-1.5 pb-1.5 pt-2.5">
          <h3 className="flex justify-between px-2.5 pb-1 text-xs font-medium text-text-tertiary">
            {plainName(s.relations, relation)}
            <span className="font-normal tabular-nums">{nodes.length}</span>
          </h3>
          {nodes.map((other) => (
            <button
              key={other.id}
              type="button"
              className="flex w-full cursor-pointer items-start gap-2.5 rounded-sm px-2.5 py-1.5 text-left text-text-secondary transition-colors duration-100 hover:bg-hover hover:text-text-primary focus-visible:-outline-offset-2!"
              onClick={() => onOpen(other.id)}
              onPointerEnter={() => onPoint(other.id)}
              onPointerLeave={() => onPoint(undefined)}
              onFocus={() => onPoint(other.id)}
              onBlur={() => onPoint(undefined)}
            >
              <MemoryRow node={other} dark={dark} />
            </button>
          ))}
        </section>
      ))}
    </div>
  );
}

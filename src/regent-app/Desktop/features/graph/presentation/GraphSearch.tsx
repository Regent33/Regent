'use client';
// Search over every memory or page: the matches light up on the graph as you type, and
// the list under the field takes the arrow keys and Enter, so any memory can
// be opened without the mouse.
import { useEffect, useId, useRef, useState, type KeyboardEvent, type Ref } from 'react';
import { t } from '@/shared/i18n/t';
import { SearchField } from '@/shared/ui/SearchField';
import type { GraphNode } from '@/features/graph/domain/memory';
import { MemoryRow } from './MemoryRow';

/** More than anyone reads; the graph itself still lights every match. */
const SHOWN = 40;

interface Props {
  query: string;
  onQuery: (query: string) => void;
  hits: readonly GraphNode[];
  onOpen: (id: string) => void;
  /** The row being pointed at, so the graph can show where it is. */
  onPoint: (id: string | undefined) => void;
  dark: boolean;
  words: { readonly label: string; readonly none: string };
  ref?: Ref<HTMLDivElement>;
}

export function GraphSearch({ query, onQuery, hits, onOpen, onPoint, dark, words, ref }: Props) {
  const s = t().graph.search;
  const listId = useId();
  const list = useRef<HTMLUListElement>(null);
  const [active, setActive] = useState(0);
  const open = query.trim() !== '';
  const shown = open ? hits.slice(0, SHOWN) : [];
  const current = shown[Math.min(active, shown.length - 1)];

  const point = (next: number) => {
    setActive(next);
    onPoint(shown[next]?.id);
    list.current?.children[next]?.scrollIntoView({ block: 'nearest' });
  };
  useEffect(() => {
    setActive(0);
    onPoint(undefined);
  }, [query, onPoint]);

  const onKeyDown = (e: KeyboardEvent) => {
    const { key } = e;
    if (key === 'Escape' && query !== '') {
      e.stopPropagation(); // the first Escape clears the search, not the page
      onQuery('');
    } else if (key === 'Enter' && current !== undefined) onOpen(current.id);
    else if ((key === 'ArrowDown' || key === 'ArrowUp') && shown.length > 0) {
      e.preventDefault();
      point((active + (key === 'ArrowDown' ? 1 : shown.length - 1)) % shown.length);
    }
  };

  return (
    <div ref={ref} className={open ? 'flex min-h-0 flex-col' : 'shrink-0'}>
      <SearchField
        label={words.label}
        placeholder={words.label}
        value={query}
        onChange={(e) => onQuery(e.target.value)}
        onKeyDown={onKeyDown}
        role="combobox"
        aria-expanded={open}
        aria-controls={listId}
        aria-autocomplete="list"
        aria-activedescendant={current === undefined ? undefined : `${listId}-${current.id}`}
        // The browser draws the clear button blue; here it is grey like the rest.
        // The card is its field: it gets the teal line, not a well inside it.
        className="m-1 shrink-0 bg-transparent! shadow-none! [&_input::-webkit-search-cancel-button]:cursor-pointer [&_input::-webkit-search-cancel-button]:grayscale"
      />
      {open && (
        <div className="flex min-h-0 flex-col">
          <p role="status" className="px-4 pb-1.5 pt-1 text-xs text-text-tertiary">
            {hits.length === 0 ? words.none : s.found(hits.length, SHOWN)}
          </p>
          <ul
            ref={list}
            id={listId}
            role="listbox"
            aria-label={s.results}
            className="min-h-0 overflow-y-auto px-1.5 pb-1.5"
            onPointerLeave={() => onPoint(undefined)}
          >
            {shown.map((node, i) => (
              <li
                key={node.id}
                id={`${listId}-${node.id}`}
                role="option"
                aria-selected={node === current}
                className={`flex cursor-pointer items-start gap-2.5 rounded-sm px-2.5 py-1.5 text-text-secondary ${
                  node === current ? 'bg-sel text-text-primary' : ''
                }`}
                onPointerMove={() => i !== active && (setActive(i), onPoint(node.id))}
                onClick={() => onOpen(node.id)}
              >
                <MemoryRow node={node} dark={dark} />
              </li>
            ))}
          </ul>
        </div>
      )}
    </div>
  );
}

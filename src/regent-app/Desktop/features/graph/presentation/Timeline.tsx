'use client';
// What Regent learned, day by day. A memory opens on the map; a skill says what
// it is for.
import { useMemo } from 'react';
import { t } from '@/shared/i18n/t';
import { byDay, type Learned } from '@/features/graph/domain/timeline';
import { KindMark, kindName } from './MemoryRow';

const ROW = 'flex w-full items-start gap-2.5 rounded-sm px-2.5 py-2 text-left text-sm text-text-secondary';

export function Timeline({ items, dark, onOpen }: { items: readonly Learned[]; dark: boolean; onOpen: (id: string) => void }) {
  const s = t().graph.timeline;
  const days = useMemo(() => byDay(items, s), [items, s]);
  return (
    // Under the page's title, so nothing scrolls behind it.
    <div role="region" aria-label={s.label} tabIndex={0} className="days absolute inset-x-0 bottom-0 top-28 overflow-y-auto px-3 pb-10 focus-visible:-outline-offset-2!">
      <div className="mx-auto max-w-xl">
        {days.map(({ day, items: learned }) => (
          <section key={day} className="pb-4 [contain-intrinsic-size:auto_200px] [content-visibility:auto]">
            <h2 className="px-2.5 pb-1 pt-2 text-xs font-medium text-text-tertiary">{day}</h2>
            <ul>
              {learned.map((item) => (
                <li key={item.id}>
                  {item.kind === 'skill' ? (
                    <div className={ROW}><Entry item={item} dark={dark} /></div>
                  ) : (
                    <button
                      type="button"
                      className={`${ROW} cursor-pointer transition-colors duration-100 hover:bg-hover hover:text-text-primary focus-visible:-outline-offset-2!`}
                      onClick={() => onOpen(item.id)}
                    >
                      <Entry item={item} dark={dark} />
                    </button>
                  )}
                </li>
              ))}
            </ul>
          </section>
        ))}
      </div>
    </div>
  );
}

function Entry({ item, dark }: { item: Learned; dark: boolean }) {
  const when = new Date(item.at * 1000);
  return (
    <>
      <span className="day-mark mt-0.5"><KindMark kind={item.kind} dark={dark} /></span>
      <span className="min-w-0 flex-1 break-words">
        <span className="line-clamp-2 text-text-primary">{item.name}</span>
        <span className="text-xs text-text-tertiary">{kindName(item.kind)}{item.detail !== undefined && `: ${item.detail}`}</span>
      </span>
      <time dateTime={when.toISOString()} className="shrink-0 pt-0.5 text-xs tabular-nums text-text-tertiary">
        {when.toLocaleTimeString([], { hour: 'numeric', minute: '2-digit' })}
      </time>
    </>
  );
}

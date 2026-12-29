'use client';
// The Library's tidy-up: what is wrong with the pages, each page a click away.
// It only shows; what to do about it is up to the reader.
import { t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';
import { ErrorState } from '@/shared/ui/ErrorState';
import { Loader } from '@/shared/ui/Loader';
import { CheckIcon } from '@/shared/ui/icons';
import type { LibraryCheck } from '@/features/graph/viewmodels/useLibraryCheck';

export function CheckLibrary({ check, onOpen }: { check: LibraryCheck; onOpen: (page: string) => void }) {
  const { add, check: s } = t().graph.library;
  const { open, findings, conflicts, cost, busy, error } = check;
  const all = [...(conflicts ?? []), ...(findings ?? [])];
  return (
    <div className="flex min-h-0 flex-col px-2 pb-2">
      <Button
        variant="ghost"
        size="sm"
        className="w-full shrink-0 justify-start rounded-sm"
        aria-expanded={open}
        disabled={busy === 'comparing'} // paid for: closing would lose the answer
        onClick={check.toggle}
      >
        <CheckIcon className="size-3.5" /> {s.open}
      </Button>
      {open && (
        <section aria-label={s.title} className="flex min-h-0 flex-col gap-2 px-3 pb-2 pt-1 text-left text-xs text-text-secondary">
          {findings !== undefined && <p role="status">{all.length === 0 ? s.none : s.found(all.length)}</p>}
          {conflicts?.length === 0 && <p role="status">{s.noConflicts}</p>}
          {all.length > 0 && (
            <ul className="max-h-64 min-h-16 select-text space-y-2 overflow-y-auto">
              {all.map(({ pages, text }, i) => (
                <li key={i} className="break-words leading-relaxed">
                  {pages.map((page) => (
                    <button
                      key={page}
                      type="button"
                      className="mr-3 cursor-pointer py-1 text-left text-[13px] font-medium text-text-primary underline decoration-text-tertiary underline-offset-2 hover:decoration-current focus-visible:-outline-offset-2!"
                      onClick={() => onOpen(page)}
                    >
                      {page}
                    </button>
                  ))}
                  <p>{text}</p>
                </li>
              ))}
            </ul>
          )}
          {error !== undefined && <ErrorState compact description={error} />}
          {busy !== undefined && (
            <p role="status" className="flex items-center gap-2 py-1">
              <Loader />
              <span className="min-w-0 break-words">{busy === 'checking' ? s.checking : s.comparing}</span>
            </p>
          )}
          {cost !== undefined && (
            <>
              <p role="status" className="break-words leading-relaxed">{add.cost(cost.model, cost.reads, cost.writes)}</p>
              <div className="flex gap-2">
                <Button size="sm" autoFocus onClick={check.compare}>{s.yes}</Button>
                <Button variant="ghost" size="sm" onClick={check.cancel}>{add.cancel}</Button>
              </div>
            </>
          )}
          {findings !== undefined && conflicts === undefined && cost === undefined && busy === undefined && (
            <Button variant="secondary" size="sm" className="self-start" onClick={check.price}>{s.deep}</Button>
          )}
        </section>
      )}
    </div>
  );
}

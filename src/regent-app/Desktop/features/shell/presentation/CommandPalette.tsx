'use client';
// ⌘K: a field and what it finds: pages, settings, and chats with what was said
// in them. On a sheet of paper in the pop-up. Esc closes;
// focus returns to the trigger (handled in the viewmodel).
import { Fragment, useEffect, useRef } from 'react';
import { t } from '@/shared/i18n/t';
import { usePopOrigin } from '@/shared/ui/popOrigin';
import type { PaletteState } from '@/features/shell/viewmodels/usePalette';

export function CommandPalette({ palette }: { palette: PaletteState }) {
  const s = t().shell.palette;
  const card = useRef<HTMLDivElement>(null);
  usePopOrigin(card, palette.open);
  // The arrows can leave the visible part of a long list.
  useEffect(() => {
    card.current?.querySelector('[aria-selected="true"]')?.scrollIntoView({ block: 'nearest' });
  }, [palette.selected]);
  if (!palette.open) return null;

  return (
    <div className="fixed inset-0 z-50">
      {/* Scrim — clicking it dismisses, same as Esc. */}
      <div className="pop-scrim absolute inset-0 bg-scrim" onClick={palette.close} aria-hidden />
      <div
        ref={card}
        role="dialog"
        aria-modal="true"
        aria-label={s.label}
        className="relative mx-auto mt-[12vh] w-[580px] max-w-[90vw] pop-sheet rounded-2xl p-1.75 pop-dialog"
        onKeyDown={palette.onKeyDown}
      >
        <input
          autoFocus
          value={palette.query}
          onChange={(e) => palette.setQuery(e.target.value)}
          placeholder={s.placeholder}
          aria-label={s.label}
          className="h-11.5 w-full bg-transparent px-3 text-[15px] text-text-primary outline-none placeholder:text-text-tertiary focus-visible:outline-none"
        />
        <ul className="max-h-[min(440px,60vh)] overflow-y-auto rounded-[10px] bg-paper p-1.5 shadow-[0_0_0_1px_var(--stroke-tertiary)]" role="listbox" aria-label={s.label}>
          {palette.filtered.length === 0 && (
            <li className="px-3 py-2.5 text-[13.5px] text-text-secondary">{s.empty}</li>
          )}
          {palette.filtered.map((action, i) => (
            <Fragment key={action.id}>
              {i === palette.chatsFrom && (
                <li role="presentation" className="px-2.75 pt-2.5 pb-1 text-xs font-[550] text-text-tertiary">
                  {t().shell.chats.title}
                </li>
              )}
              <li role="option" aria-selected={i === palette.selected}>
                <button
                  type="button"
                  className={`flex min-h-9.5 w-full cursor-pointer flex-col justify-center rounded-[7px] px-2.75 py-1.5 text-left text-[13.5px] font-medium ${
                    i === palette.selected ? 'bg-hover text-text-primary' : 'text-text-secondary hover:bg-hover'
                  }`}
                  onClick={() => {
                    // Closed first: opening Settings from here must not be undone.
                    palette.close();
                    action.run();
                  }}
                >
                  <span className="w-full truncate">{action.label}</span>
                  {action.said !== undefined && (
                    <span className="mt-0.5 w-full truncate text-xs font-normal text-text-tertiary">
                      {action.said.map((part, n) =>
                        part.hit ? (
                          <mark key={n} className="bg-transparent font-semibold text-text-primary">{part.text}</mark>
                        ) : (
                          <Fragment key={n}>{part.text}</Fragment>
                        ),
                      )}
                    </span>
                  )}
                </button>
              </li>
            </Fragment>
          ))}
        </ul>
      </div>
    </div>
  );
}

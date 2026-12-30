'use client';
// Status-bar model item: click-to-open panel of `model.list` rows; picking
// one calls `model.set` and shows its (backend-authored) note transiently.
// Opens upward — it anchors off the bottom status bar.
import { useEffect, useRef } from 'react';
import { t } from '@/shared/i18n/t';
import { ErrorState } from '@/shared/ui/ErrorState';
import { Loader } from '@/shared/ui/Loader';
import { NeedsModel } from '@/shared/ui/NeedsModel';
import type { ModelMenuState } from '@/features/shell/viewmodels/useModelMenu';

export function StatusBarModelMenu({ menu, label, id }: { menu: ModelMenuState; label: string; id?: string }) {
  const s = t().shell.status;
  const rootRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (!menu.open) return;
    const onDocClick = (e: MouseEvent) => {
      if (rootRef.current && !rootRef.current.contains(e.target as Node)) menu.close();
    };
    document.addEventListener('mousedown', onDocClick);
    return () => document.removeEventListener('mousedown', onDocClick);
  }, [menu]);

  return (
    <div ref={rootRef} className="relative">
      <button
        type="button"
        aria-label={s.modelMenuLabel}
        title={id}
        className="cursor-pointer hover:text-text-primary"
        onClick={menu.toggle}
      >
        {label}
      </button>
      {menu.note !== undefined && <span className="ml-1.5 text-accent-hover">{menu.note}</span>}

      {menu.open && (
        <div
          role="menu"
          aria-label={s.modelMenuLabel}
          className="absolute bottom-full right-0 z-10 mb-1.5 max-h-80 w-84 overflow-y-auto pop-sheet rounded-2xl p-1.5 pop-menu origin-bottom-right"
        >
          {menu.loading && (
            <div className="flex justify-center py-2">
              <Loader />
            </div>
          )}
          {menu.error !== undefined && <ErrorState compact description={menu.error} />}
          {menu.empty && <NeedsModel className="px-2.5 py-3" />}
          {!menu.loading &&
            menu.error === undefined &&
            menu.items.map((item) => (
              <button
                key={item.id}
                type="button"
                role="menuitemradio"
                aria-checked={item.current}
                title={item.id}
                className={`block w-full cursor-pointer truncate rounded-md px-2.5 py-1.5 text-left text-[13px] hover:bg-hover ${
                  item.current ? 'text-text-primary' : 'text-text-secondary hover:text-text-primary'
                }`}
                onClick={() => menu.select(item.id)}
              >
                {item.label}
                {item.from !== undefined && <span className="ml-1.5 text-xs text-text-tertiary">{item.from}</span>}
              </button>
            ))}
        </div>
      )}
    </div>
  );
}

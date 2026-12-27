'use client';
// Recent chats on Ctrl+Tab, in the command palette's place and look. A key
// opened it and it is gone in a moment, so nothing about it moves.
import { t } from '@/shared/i18n/t';
import { type SessionSwitcherState, useSessionSwitcher } from '@/features/shell/viewmodels/useSessionSwitcher';

export function SessionSwitcher() {
  const switcher = useSessionSwitcher();
  return switcher === undefined ? null : <SwitcherCard switcher={switcher} />;
}

export function SwitcherCard({ switcher }: { switcher: SessionSwitcherState }) {
  const s = t().shell.switcher;
  const { rows, query, at } = switcher;
  return (
    <div className="fixed inset-0 z-50">
      <div className="absolute inset-0 bg-scrim" onClick={switcher.cancel} aria-hidden />
      <div
        role="dialog"
        aria-modal="true"
        aria-label={s.label}
        className="relative mx-auto mt-[12vh] w-[460px] max-w-[90vw] pop-sheet rounded-2xl p-1.75"
      >
        <input
          autoFocus
          role="combobox"
          aria-expanded
          aria-controls="switcher-chats"
          aria-activedescendant={rows.length > 0 ? `switcher-${at}` : undefined}
          aria-label={s.label}
          placeholder={s.placeholder}
          value={query}
          onChange={(e) => switcher.setQuery(e.target.value)}
          className="h-11.5 w-full bg-transparent px-3 text-[15px] text-text-primary outline-none placeholder:text-text-tertiary"
        />
        <ul id="switcher-chats" role="listbox" aria-label={s.label} className="rounded-[10px] bg-paper p-1.5 shadow-[0_0_0_1px_var(--stroke-tertiary)]">
          {rows.length === 0 && <li className="px-2.5 py-2 text-sm text-text-tertiary">{s.empty}</li>}
          {rows.map((row, i) => (
            <li
              key={row.id}
              id={`switcher-${i}`}
              role="option"
              aria-selected={i === at}
              onClick={() => switcher.pick(row.id)}
              className={`flex cursor-pointer items-baseline gap-3 rounded-[7px] px-2.75 py-2 text-[13.5px] ${
                i === at ? 'bg-hover font-medium text-text-primary' : 'text-text-secondary hover:text-text-primary'
              }`}
            >
              <span className="min-w-0 flex-1 truncate">{row.label}</span>
              <span className="shrink-0 text-xs tabular-nums text-text-tertiary">
                {row.here ? s.here : row.messages === undefined ? '' : s.messages(row.messages)}
              </span>
            </li>
          ))}
        </ul>
      </div>
    </div>
  );
}

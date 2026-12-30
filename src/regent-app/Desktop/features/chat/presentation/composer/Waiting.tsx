'use client';
// A tray that grows out of the box while Regent works: what waits for him, each
// to be taken back, and what Enter does with the message being written
// (owner's choice, 2026-12-30).
import { t } from '@/shared/i18n/t';
import type { WaitingPrompt } from '@/features/chat/domain/promptQueue';
import { attachmentLabel } from '@/shared/kernel/attachmentName';
import { IS_MAC } from '@/shared/kernel/pathLinks';
import { setWhileBusy, useWhileBusy } from '@/shared/state/whileBusy';
import { Button } from '@/shared/ui/Button';
import { ClockIcon, PutBackIcon } from '@/shared/ui/iconsPages';
import { BoltIcon } from '@/shared/ui/iconsShell';
import { Segmented } from '@/shared/ui/Segmented';

const Key = ({ children }: { children: string }) => (
  <kbd className="rounded-[5px] border border-stroke-secondary px-1.5 py-px font-body text-[11px] font-medium text-text-secondary">{children}</kbd>
);

export function Waiting({ items, writing, onTakeBack, onChosen }: {
  items: readonly WaitingPrompt[];
  /** Something is in the box, and Regent is at work. */
  writing: boolean;
  onTakeBack: (id: number) => void;
  /** Chosen: the cursor belongs in the box again, or Enter sends nothing. */
  onChosen: () => void;
}) {
  const s = t().chat.waiting;
  const mode = useWhileBusy();
  if (items.length === 0 && !writing) return null;
  return (
    <section
      aria-label={s.title(items.length)}
      className="mx-3 -mb-px rounded-t-2xl bg-(--solid-pane) px-1.5 pt-1.5 pb-2 text-[13px] text-text-secondary shadow-[inset_0_0_0_1px_var(--stroke-tertiary)] motion-safe:animate-[message-in_220ms_var(--ease-pop)]"
    >
      {items.length > 0 && (
        <ul>
          {items.map(({ id, text, attachments = [] }) => (
            <li key={id} className="flex h-7 items-center gap-2 pl-2">
              <ClockIcon className="size-3.75 shrink-0 text-text-tertiary" />
              <span className="min-w-0 flex-1 truncate">{[text, ...attachments.map((file) => attachmentLabel(file.name))].filter((part) => part !== '').join(' · ')}</span>
              <Button size="iconSm" variant="ghost" aria-label={`${s.takeBack}: ${text}`} title={s.takeBack} onClick={() => onTakeBack(id)}>
                <PutBackIcon className="size-3.5" />
              </Button>
            </li>
          ))}
        </ul>
      )}
      {writing && (
        // After a click, also on the one that is on already; the arrow keys stay here.
        <div
          className={`flex flex-wrap items-center justify-between gap-x-3 gap-y-1 ${items.length > 0 ? 'mt-1 border-t border-border-subtle pt-1' : ''}`}
          onPointerUp={() => requestAnimationFrame(onChosen)}
        >
          <Segmented
            label={s.enter}
            className="bg-transparent!"
            options={[
              { id: 'queue', label: s.queue, icon: <ClockIcon className="size-3.75" /> },
              { id: 'interrupt', label: s.interrupt, icon: <BoltIcon className="size-3.75" /> },
            ]}
            value={mode}
            onChange={setWhileBusy}
          />
          <span className="flex items-center gap-1 pr-2 text-xs text-text-tertiary">
            <Key>{IS_MAC ? '⌘' : 'Ctrl'}</Key>
            <Key>Enter</Key>
            <span className="pl-0.5">{s.other}</span>
          </span>
        </div>
      )}
    </section>
  );
}

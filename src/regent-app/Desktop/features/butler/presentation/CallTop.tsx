'use client';
// The top line of a call: the panels you can open at the left, what Regent is
// doing in the middle, and at the right, like an on-air light, that he can see
// your screen. It stays in view over a map or a diagram, on glass.
import { t } from '@/shared/i18n/t';
import { Chip } from '@/shared/ui/Chip';
import type { ButlerWindow } from '@/features/butler/viewmodels/useWindows';

export function CallTop({ windows, titleOf, onToggle, status, busy, detail, sharing, seen, glass }: {
  windows: readonly ButlerWindow[];
  titleOf: (id: string) => string;
  onToggle: (id: string) => void;
  /** What Regent is doing. */
  status: string;
  /** A wait: the light runs through the word. */
  busy: boolean;
  /** Where the sound goes and which model hears it, with a live voice model. */
  detail?: string;
  sharing: boolean;
  seen: boolean;
  /** Something covers the paper. */
  glass: boolean;
}) {
  const on = glass ? 'glass-bar rounded-[11px]' : '';
  return (
    <div className="call-top">
      <div data-words className={`flex w-fit gap-0.5 ${glass ? `${on} p-0.75` : ''}`}>
        {windows.map((w) => (
          <Chip key={w.id} on={w.open} onClick={() => onToggle(w.id)}>
            {titleOf(w.id)}
          </Chip>
        ))}
      </div>
      <p data-words className={`flex h-8 items-center gap-2 px-3 whitespace-nowrap text-text-secondary ${on}`}>
        <span className={busy ? 'shimmer-text' : ''}>{status}</span>
        {detail !== undefined && <span className="text-text-tertiary">{detail}</span>}
      </p>
      {sharing ? (
        <p data-words role="status" className={`flex h-8 items-center gap-2 justify-self-end px-3 whitespace-nowrap text-text-secondary ${on}`}>
          <span aria-hidden className={`size-1.75 rounded-full ${seen ? 'bg-danger' : 'bg-text-tertiary'}`} />
          {seen ? t().butler.sharing : t().butler.sharingWait}
        </p>
      ) : (
        <span />
      )}
    </div>
  );
}

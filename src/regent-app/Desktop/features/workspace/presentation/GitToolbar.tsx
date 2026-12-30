'use client';
// Commit / Commit+Push / Push. Commit is local and reversible, so it just
// runs; anything that reaches the REMOTE confirms first (shared-state action).
// All of it works while Regent does: it was locked then, without a word about
// why, and looked broken (owner, 2026-12-30).
import { useState } from 'react';
import { t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';
import { ConfirmDialog } from '@/shared/ui/ConfirmDialog';
import { ErrorState } from '@/shared/ui/ErrorState';
import type { GitStatus } from '@/features/workspace/domain/workspaceModel';

interface GitToolbarProps {
  readonly status?: GitStatus;
  /** One of these runs. */
  readonly busy: boolean;
  /** Regent is at work in this folder. */
  readonly working: boolean;
  /** The open file, while it has edits that aren't saved. */
  readonly unsaved?: string;
  readonly error?: string;
  /** Why git can't be read right now. Nothing to dismiss: it goes when git answers. */
  readonly unread?: string;
  readonly onClearError: () => void;
  readonly onCommit: (message: string) => Promise<boolean>;
  readonly onPush: () => Promise<boolean>;
  /** Open the full per-file diff — the change count is the affordance. */
  readonly onShowChanges: () => void;
}

export function GitToolbar({
  status,
  busy,
  working,
  unsaved,
  error,
  unread,
  onClearError,
  onCommit,
  onPush,
  onShowChanges,
}: GitToolbarProps) {
  const s = t().workspace;
  const [message, setMessage] = useState('');
  const [pending, setPending] = useState<'push' | 'commitPush'>();

  // The first look at a big folder takes a while, and it can fail.
  if (status === undefined) {
    return unread === undefined ? (
      <p role="status" className="wait-in px-3.5 pt-2.5 pb-3 text-xs text-text-tertiary">{s.readingGit}</p>
    ) : (
      <div className="px-3 pt-2.5 pb-3">
        <ErrorState compact description={unread} />
      </div>
    );
  }
  if (!status.isRepo) {
    return <p className="px-3.5 pt-2.5 pb-3 text-xs text-text-tertiary">{s.notARepo}</p>;
  }

  const canCommit = status.dirty && message.trim() !== '' && !busy;
  // Push needs an upstream: without one git fails, and we deliberately don't
  // invent a remote/branch pairing on the user's behalf.
  const canPush = status.upstream !== undefined && !busy;

  const runCommit = async () => {
    if (await onCommit(message.trim())) setMessage('');
  };

  return (
    <div className="px-3 pt-2.5 pb-3">
      <div className="mb-2 flex items-center gap-2 px-0.5 text-xs text-text-tertiary">
        <span className="truncate font-[550] text-text-secondary">{status.branch ?? s.detached}</span>
        {status.ahead > 0 && <span>↑{status.ahead}</span>}
        {status.behind > 0 && <span>↓{status.behind}</span>}
        {status.dirty && (
          <button
            type="button"
            className="ml-auto shrink-0 cursor-pointer text-accent-hover underline-offset-2 hover:underline"
            title={s.changesTitle}
            onClick={onShowChanges}
          >
            {s.changes(status.entries.length)}
          </button>
        )}
      </div>

      <input
        value={message}
        placeholder={s.commitPlaceholder}
        aria-label={s.commitPlaceholder}
        readOnly={busy}
        onChange={(e) => setMessage(e.target.value)}
        onKeyDown={(e) => {
          if (e.key === 'Enter' && canCommit && !e.nativeEvent.isComposing) void runCommit();
        }}
        className="mb-2 w-full rounded-md bg-well px-2.5 py-1.5 text-[13px] text-text-primary shadow-[inset_0_0_0_1px_var(--stroke-secondary)] outline-none transition-shadow duration-150 placeholder:text-text-tertiary focus:shadow-[inset_0_0_0_1px_var(--accent)]"
      />

      <div className="flex flex-wrap gap-1.5">
        <Button size="sm" disabled={!canCommit} onClick={runCommit}>
          {s.commit}
        </Button>
        <Button
          size="sm"
          variant="ghost"
          disabled={!canCommit || !canPush}
          onClick={() => setPending('commitPush')}
        >
          {s.commitAndPush}
        </Button>
        <Button size="sm" variant="ghost" disabled={!canPush} onClick={() => setPending('push')}>
          {s.push}
        </Button>
      </div>

      {working && status.dirty && <p role="status" className="mt-2 text-xs text-pretty text-text-tertiary">{s.commitWorking}</p>}
      {unsaved !== undefined && <p role="status" className="mt-2 text-xs text-pretty text-text-tertiary">{s.commitUnsaved(unsaved)}</p>}
      {unread !== undefined && <ErrorState compact description={unread} />}
      {error !== undefined && (
        <div className="mt-1.5">
          <ErrorState compact description={error} />
          <button type="button" className="mt-1 cursor-pointer text-xs text-text-tertiary hover:text-text-primary" onClick={onClearError}>
            {s.dismiss}
          </button>
        </div>
      )}

      {pending !== undefined && (
        <ConfirmDialog
          title={pending === 'push' ? s.pushConfirmTitle : s.commitPushConfirmTitle}
          description={s.pushConfirmBody(status.upstream ?? '')}
          confirmLabel={s.push}
          cancelLabel={s.cancel}
          onCancel={() => setPending(undefined)}
          onConfirm={async () => {
            const step = pending;
            setPending(undefined);
            // Commit+Push composes the two calls client-side rather than
            // adding a combined RPC; a failed commit stops before pushing.
            if (step === 'commitPush' && !(await onCommit(message.trim()))) return;
            if (step === 'commitPush') setMessage('');
            await onPush();
          }}
        />
      )}
    </div>
  );
}

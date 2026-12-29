'use client';
// Every uncommitted change, file by file, so "25 changes" can be read before it
// is committed. It follows along while Regent writes.
import { useEffect, useMemo, useState } from 'react';
import { t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';
import { ErrorState } from '@/shared/ui/ErrorState';
import { CloseIcon } from '@/shared/ui/icons';
import { deaconRequest } from '@/shared/infrastructure/rpc/client';
import { changesOf } from '@/features/workspace/domain/gitMarks';
import { parseUnifiedDiff } from '@/features/workspace/domain/parseDiff';
import type { GitStatus } from '@/features/workspace/domain/workspaceModel';
import { ChangeRow } from '@/features/workspace/presentation/ChangeRow';

/** With more files than this the list comes folded: first what changed, then how. */
const FEW = 3;
const AGAIN_MS = 3000;

interface ChangesViewProps {
  readonly sessionId: string | undefined;
  /** The same answer the number under the panel is from. */
  readonly status: GitStatus | undefined;
  readonly onClose: () => void;
  /** Opens a file in the editor, by its path in the folder that is open. */
  readonly onOpenFile: (path: string) => void;
}

export function ChangesView({ sessionId, status, onClose, onOpenFile }: ChangesViewProps) {
  const s = t().workspace;
  const [diff, setDiff] = useState<string>();
  const [error, setError] = useState<string>();
  /** Files the person opened or folded themselves. */
  const [touched, setTouched] = useState<Record<string, boolean>>({});
  const [all, setAll] = useState<boolean>();

  useEffect(() => {
    if (sessionId === undefined) return;
    let alive = true;
    let asking = false;
    const ask = async () => {
      if (asking || document.hidden) return;
      asking = true;
      const result = await deaconRequest('git.diff', { session_id: sessionId });
      asking = false;
      if (!alive) return;
      setError(result.ok ? undefined : result.error.message);
      if (result.ok) setDiff((result.value as { diff?: string })?.diff ?? '');
    };
    void ask();
    const timer = setInterval(() => void ask(), AGAIN_MS);
    return () => {
      alive = false;
      clearInterval(timer);
    };
  }, [sessionId, status?.entries]);

  const files = useMemo(() => (diff === undefined ? undefined : parseUnifiedDiff(diff)), [diff]);
  const changes = useMemo(() => changesOf(status?.entries ?? [], files), [status, files]);
  const isOpen = (path: string) => touched[path] ?? all ?? changes.length <= FEW;
  const anyOpen = changes.some(({ path }) => isOpen(path));
  const prefix = status?.prefix ?? '';

  return (
    <div className="flex min-h-0 flex-1 flex-col">
      <div className="flex items-center gap-1.5 py-1.5 pr-1.5 pl-3">
        <span className="flex-1 truncate text-xs text-text-secondary">
          {s.changesTitle}
          {changes.length > 0 && ` · ${s.changes(changes.length)}`}
        </span>
        {changes.length > 1 && (
          <Button size="sm" variant="ghost" onClick={() => {
            setAll(!anyOpen);
            setTouched({});
          }}>
            {anyOpen ? s.foldAll : s.openAll}
          </Button>
        )}
        <Button size="iconSm" variant="ghost" aria-label={s.close} title={s.close} onClick={onClose}>
          <CloseIcon />
        </Button>
      </div>
      <div className="min-h-0 flex-1 overflow-auto">
        {error !== undefined && (
          <div className="p-2">
            <ErrorState compact description={error} />
          </div>
        )}
        {changes.length === 0 && <p className="p-3 text-xs text-text-tertiary">{s.noChanges}</p>}
        {changes.map((change) => {
          const { path, mark } = change;
          return (
            <ChangeRow
              key={path}
              change={change}
              open={isOpen(path)}
              onToggle={() => setTouched({ ...touched, [path]: !isOpen(path) })}
              onOpenFile={mark === 'deleted' || !path.startsWith(prefix) ? undefined : () => onOpenFile(path.slice(prefix.length))}
            />
          );
        })}
      </div>
    </div>
  );
}

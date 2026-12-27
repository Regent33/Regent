'use client';
// The line under a creation's name: what it is, and, under the pointer, the
// buttons that put it away or delete it. Deleting asks first, in place.
import { type ReactNode, useState } from 'react';
import { t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';
import { ArchiveIcon, BinIcon, PutBackIcon } from '@/shared/ui/iconsPages';
import type { ManageProject, ProjectSummary } from '../domain/project';

export function ProjectActions({ project, manage, children }: {
  project: ProjectSummary;
  manage: ManageProject | undefined;
  children: ReactNode;
}) {
  const s = t().create;
  const [confirm, setConfirm] = useState(false);
  const [pending, setPending] = useState(false);
  const [problem, setProblem] = useState('');
  async function change(action: 'archive' | 'restore' | 'delete') {
    if (pending || manage === undefined) return;
    setPending(true);
    try {
      setProblem((await manage(project.slug, action)) ?? '');
      setConfirm(false);
    } finally {
      setPending(false);
    }
  }
  const away = project.archived ? s.putBack(project.title) : s.archive(project.title);
  return (
    <div className="on-paper text-[12.5px]" aria-busy={pending}>
      <div className="flex min-h-7 items-center text-text-tertiary">
        <span className="min-w-0 flex-1 truncate">{children}</span>
        {manage !== undefined && !confirm && (
          <span className="flex shrink-0 opacity-0 transition-opacity duration-100 group-focus-within:opacity-100 group-hover:opacity-100 [@media(hover:none)]:opacity-100">
            <Button variant="ghost" size="iconSm" aria-label={away} title={away} disabled={pending}
              onClick={() => void change(project.archived ? 'restore' : 'archive')}>
              {project.archived ? <PutBackIcon className="size-4" /> : <ArchiveIcon className="size-4" />}
            </Button>
            <Button variant="ghost" size="iconSm" aria-label={s.remove(project.title)} title={s.remove(project.title)}
              disabled={pending} onClick={() => setConfirm(true)}>
              <BinIcon className="size-4" />
            </Button>
          </span>
        )}
      </div>
      {confirm && (
        <div className="mt-1">
          <p className="wrap-break-word text-text-secondary">{s.removeAsk}</p>
          <div className="mt-2 flex gap-2">
            <Button variant="danger" size="sm" autoFocus disabled={pending} onClick={() => void change('delete')}>
              {s.removeYes}
            </Button>
            <Button variant="secondary" size="sm" disabled={pending} onClick={() => setConfirm(false)}>
              {s.keep}
            </Button>
          </div>
        </div>
      )}
      {problem !== '' && <p role="alert" className="mt-1 text-danger">{problem}</p>}
    </div>
  );
}

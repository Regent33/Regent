'use client';
// One folder of what Regent made: its files at the left, the picked one beside
// them. A file or the whole folder can be deleted, after a question.
import { useState } from 'react';
import { t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';
import { ConfirmDialog } from '@/shared/ui/ConfirmDialog';
import { ErrorState } from '@/shared/ui/ErrorState';
import { BinIcon } from '@/shared/ui/iconsPages';
import { ListRow } from '@/shared/ui/ListRow';
import { Overlay, Pane } from '@/shared/ui/Overlay';
import { useEscape } from '@/shared/ui/useEscape';
import { ArtifactDetail } from '@/features/artifacts/presentation/ArtifactDetail';
import type { ArtifactGroup } from '@/features/artifacts/viewmodels/useArtifactsList';
import { canDeleteAll, plainTitle } from '../domain/things';
import { sizeText } from '../domain/views';

export function ArtifactSheet({ group, first, error, onDelete, onClose, closing }: {
  group: ArtifactGroup;
  /** The file to show first. */
  first: string;
  error?: string | undefined;
  /** A file by its path, or the whole folder by its name. */
  onDelete: (path: string) => void;
  onClose: () => void;
  closing: boolean;
}) {
  const s = t().artifacts;
  const [picked, setPicked] = useState(first);
  const [asking, setAsking] = useState<string>();
  const file = group.files.find((f) => f.rel === picked) ?? group.files[0];
  useEscape(onClose, asking === undefined);
  const folder = asking === group.slug;
  return (
    <>
      <Overlay label={plainTitle(group.slug)} closeLabel={s.close} onClose={onClose} closing={closing} wide>
        <div className="grid min-h-0 grid-cols-[230px_minmax(0,1fr)]">
          <nav aria-label={s.files} className="flex min-h-0 flex-col px-2 pt-4.25 pb-2">
            <h2 className="line-clamp-2 px-2.25 text-[17px] leading-snug font-[620] tracking-[-0.01em] text-text-primary">{plainTitle(group.slug)}</h2>
            {error !== undefined && <ErrorState compact description={error} />}
            <ul className="mt-3 min-h-0 flex-1 overflow-y-auto">
              {group.files.map((row) => (
                <li key={row.rel} className="group/file relative">
                  <ListRow label={row.name} description={sizeText(row.bytes)} active={row === file} className="pr-9" onClick={() => setPicked(row.rel)} />
                  <Button
                    variant="ghost"
                    size="iconSm"
                    title={s.delete}
                    aria-label={`${s.delete}: ${row.name}`}
                    className="absolute top-1/2 right-1.5 -translate-y-1/2 opacity-0 group-hover/file:opacity-100 focus-visible:opacity-100"
                    onClick={() => setAsking(row.rel)}
                  >
                    <BinIcon className="size-3.75" />
                  </Button>
                </li>
              ))}
            </ul>
            {canDeleteAll(group) && (
              <Button variant="ghost" size="sm" className="mt-2 self-start" onClick={() => setAsking(group.slug)}>
                <BinIcon className="size-3.75" />
                {s.deleteFolder}
              </Button>
            )}
          </nav>
          <Pane className="my-2 mr-2 flex flex-col">
            <ArtifactDetail file={file} />
          </Pane>
        </div>
      </Overlay>
      {asking !== undefined && (
        <ConfirmDialog
          title={folder ? s.deleteFolderConfirmTitle : s.deleteConfirmTitle}
          description={folder ? s.deleteFolderNote(group.files.length) : s.deleteNote(asking.slice(asking.lastIndexOf('/') + 1))}
          confirmLabel={s.delete}
          cancelLabel={s.cancel}
          onCancel={() => setAsking(undefined)}
          onConfirm={() => {
            onDelete(asking);
            setAsking(undefined);
          }}
        />
      )}
    </>
  );
}

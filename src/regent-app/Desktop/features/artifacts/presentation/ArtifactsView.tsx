'use client';
// Artifacts: everything Regent made (artifacts.list), as a wall of pictures. The
// newest is at the top left and they read across. One opens in a pop-up with the
// files of its folder.
import { useState } from 'react';
import { t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';
import { EmptyState } from '@/shared/ui/EmptyState';
import { ErrorState } from '@/shared/ui/ErrorState';
import { CodeFileIcon, MovieIcon } from '@/shared/ui/iconsPages';
import { PictureIcon } from '@/shared/ui/iconsSettings';
import { PageIcon } from '@/shared/ui/iconsShell';
import { PageFrame, Skeleton } from '@/shared/ui/PageFrame';
import { SearchField } from '@/shared/ui/SearchField';
import { Segmented } from '@/shared/ui/Segmented';
import { usePresence } from '@/shared/ui/usePresence';
import { ArtifactSheet } from '@/features/artifacts/presentation/ArtifactSheet';
import { ThingTile } from '@/features/artifacts/presentation/ThingTile';
import { useArtifactsList } from '@/features/artifacts/viewmodels/useArtifactsList';
import { type Shelf, type Thing, SHELVES, findThings, things } from '../domain/things';

const SIGNS = { documents: PageIcon, pictures: PictureIcon, clips: MovieIcon, code: CodeFileIcon };
const COLUMNS = [0, 1, 2];
const SHOWN = 60;

export function ArtifactsView() {
  const s = t().artifacts;
  const { groups, loading, error, deleteArtifact } = useArtifactsList();
  const [shelf, setShelf] = useState<Shelf>();
  const [query, setQuery] = useState('');
  const [count, setCount] = useState(SHOWN);
  const [open, setOpen] = useState<Thing>();
  const [deleteError, setDeleteError] = useState<string>();
  const found = findThings(things(groups), shelf, query);
  // The folder as it is now: a deleted file is gone from it, and an empty one closes.
  const sheet = usePresence(open !== undefined && groups.some((g) => g.slug === open.group.slug) ? open : undefined);
  const folder = groups.find((g) => g.slug === sheet.shown?.group.slug) ?? sheet.shown?.group;

  const show = (thing: Thing | undefined) => {
    setDeleteError(undefined);
    setOpen(thing);
  };
  const remove = (path: string) => {
    setDeleteError(undefined);
    void deleteArtifact(path).then((result) => {
      if (!result.ok) setDeleteError(`${s.deleteFailed} (${result.error})`);
    });
  };

  return (
    <PageFrame title={s.title} about={s.about}>
      {error !== undefined && <ErrorState compact description={error} />}
      {groups.length > 0 && (
        <div className="on-paper flex flex-wrap items-center gap-x-4 gap-y-2">
          <Segmented
            label={s.shelfLabel}
            look="chips"
            wraps
            className="-m-0.5"
            value={shelf ?? 'all'}
            onChange={(id) => setShelf(id === 'all' ? undefined : id)}
            options={[
              { id: 'all' as const, label: s.all },
              ...SHELVES.map((id) => {
                const Sign = SIGNS[id];
                return { id, label: s.shelves[id], icon: <Sign className="size-3.75" /> };
              }),
            ]}
          />
          <SearchField
            label={s.searchLabel}
            placeholder={s.searchPlaceholder}
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            className="ml-auto w-60"
          />
        </div>
      )}
      {loading ? (
        <div className="mt-5.5 grid grid-cols-3 gap-4">
          <Skeleton className="h-52" />
          <Skeleton className="h-40" />
          <Skeleton className="h-60" />
        </div>
      ) : found.length === 0 ? (
        error === undefined && (
          <div className="on-paper alone mx-auto mt-12 w-max max-w-full">
            <EmptyState title={groups.length === 0 ? s.empty : s.noMatches} hint={groups.length === 0 ? s.emptyHint : undefined} />
          </div>
        )
      ) : (
        <div className="mt-5.5 grid grid-cols-3 gap-4">
          {COLUMNS.map((column) => (
            <ul key={column} className="flex min-w-0 flex-col gap-5.5">
              {found.slice(0, count).map((thing, i) =>
                i % COLUMNS.length === column ? (
                  <li key={thing.id}>
                    <ThingTile thing={thing} onOpen={() => show(thing)} />
                  </li>
                ) : null,
              )}
            </ul>
          ))}
        </div>
      )}
      {found.length > count && (
        <Button variant="secondary" className="mx-auto mt-8 flex! bg-paper" onClick={() => setCount(count + SHOWN)}>
          {s.more}
        </Button>
      )}
      {sheet.shown !== undefined && folder !== undefined && (
        <ArtifactSheet
          key={sheet.shown.id}
          group={folder}
          first={sheet.shown.file.rel}
          error={deleteError}
          onDelete={remove}
          onClose={() => show(undefined)}
          closing={sheet.closing}
        />
      )}
    </PageFrame>
  );
}

'use client';
// What was made lately, as pictures over their names: the newest is the widest.
// A picture fills its tile from the top; a tall one and a see-through one stand
// whole on a checkerboard. Nothing at all when nothing was made.
import { useState } from 'react';
import { t } from '@/shared/i18n/t';
import type { ProjectSummary } from '@/features/regent-create/domain/project';
import { timeAgo } from '@/features/regent-create/domain/time';
import { PageHead } from '@/shared/ui/PageFrame';
import { ProjectActions } from './ProjectActions';
import { checker } from './checker';

const SHOWN = 12;

function Picture({ project, poster }: { project: ProjectSummary; poster: string | undefined }) {
  // A project with no poster yet answers 404: the picture is dropped, not drawn broken.
  const [broken, setBroken] = useState(false);
  const shown = poster !== undefined && !broken;
  return (
    <span
      className={`grid h-44.5 w-full place-items-center overflow-hidden rounded-xl shadow-[0_0_0_1px_var(--stroke-tertiary)] transition-[scale] duration-200 ease-[var(--ease-pop)] group-hover:scale-[1.012] motion-reduce:transition-none ${shown ? 'bg-paper' : 'card-paper'}`}
      style={shown ? checker(8) : undefined}
    >
      {shown ? (
        <img
          src={poster}
          alt=""
          loading="lazy"
          className={`size-full ${project.height > project.width ? 'object-contain' : 'object-cover object-top'}`}
          onError={() => setBroken(true)}
        />
      ) : (
        // The title's first letter, not a lone glyph, which read as a broken picture.
        <span aria-hidden className="text-3xl font-semibold text-text-tertiary">
          {[...project.title][0]?.toUpperCase()}
        </span>
      )}
    </span>
  );
}

export function RecentGrid({
  recent,
  manage,
  posterOf,
  now,
  onOpen,
}: {
  recent: readonly ProjectSummary[];
  manage?: import('../domain/project').ManageProject | undefined;
  posterOf: (project: ProjectSummary) => string | undefined;
  now: number;
  onOpen: (slug: string) => void;
}) {
  const s = t().create;
  const [archived, showArchived] = useState(false);
  const [count, setCount] = useState(SHOWN);
  const visible = recent.filter((row) => Boolean(row.archived) === archived);
  if (recent.length === 0) return null;
  const plain = 'on-paper w-max cursor-pointer text-[13px] text-text-secondary hover:text-text-primary';
  return (
    <section aria-label={s.recent}>
      <div className="flex items-end justify-between gap-2">
        <PageHead title={archived ? s.archived : s.recent} />
        {manage && (
          <button type="button" className={`${plain} mb-3`} onClick={() => {
            showArchived(!archived);
            setCount(SHOWN);
          }}>
            {archived ? s.recent : s.archived}
          </button>
        )}
      </div>
      {visible.length === 0 && <p className="on-paper w-max text-text-secondary">{archived ? s.noArchived : s.noRecent}</p>}
      <ul className="grid grid-cols-[1.25fr_1fr_1fr] gap-x-3.5 gap-y-6">
        {visible.slice(0, count).map((project) => (
          <li key={project.slug} className="group min-w-0">
            <button type="button" className="block w-full cursor-pointer text-left" onClick={() => onOpen(project.slug)}>
              <Picture project={project} poster={posterOf(project)} />
              <b className="on-paper mt-2.5 block truncate font-semibold text-text-primary" title={project.title}>
                {project.title}
              </b>
            </button>
            <ProjectActions project={project} manage={manage}>
              {[s.kinds[project.kind], timeAgo(project.updatedMs, now, s.ago)].filter(Boolean).join(', ')}
            </ProjectActions>
          </li>
        ))}
      </ul>
      {visible.length > count && (
        <button type="button" className={`${plain} mt-5`} onClick={() => setCount(count + SHOWN)}>
          {s.showMore}
        </button>
      )}
    </section>
  );
}

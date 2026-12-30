'use client';
// The Create page, route `/create` and `/create/:slug`. One element serves
// both, so making a project from the start page keeps the conversation: the
// route only gains a slug. This container wires the deacon client into the
// viewmodels (di/createDeps.ts) and hands plain values to the page.
import { useMemo } from 'react';
import { revealInFolder } from '@/shared/infrastructure/opener';
import { useRouteParam, useRouter } from '@/shared/infrastructure/router/adapter';
import { createDeps } from '@/features/regent-create/di/createDeps';
import { sizePrompt } from '@/features/regent-create/domain/prompt';
import { t } from '@/shared/i18n/t';
import { useCreateChat } from '@/features/regent-create/viewmodels/useCreateChat';
import { useExports } from '@/features/regent-create/viewmodels/useExports';
import { useProject, useRecent } from '@/features/regent-create/viewmodels/useProject';
import { CreatePage } from './CreatePage';

export function CreateView() {
  const slug = useRouteParam('slug');
  const router = useRouter();
  const deps = useMemo(createDeps, []);
  const project = useProject(deps, slug);
  const exports = useExports(deps, slug, () => void project.refresh());
  // A new project moves the route to it. An edit of an open one refreshes it
  // through the project's own listener, whoever made the edit.
  const chat = useCreateChat(deps, slug, (made) => {
    if (made !== slug) router.replace(`/create/${made}`);
  });
  const recent = useRecent(deps, slug === undefined);
  // "2 h ago" is read against the time the list arrived: `recent` is the trigger, not an input.
  const now = useMemo(() => Date.now(), [recent]);
  const s = t().create;

  const reveal = (name: string) => {
    if (slug === undefined) return;
    void deps.client.exportPath(slug, name).then((reply) => reply.ok && revealInFolder(reply.value));
  };

  return (
    <CreatePage
      slug={slug}
      detail={project.detail}
      problem={project.problem}
      recent={recent}
      chat={chat}
      exports={exports}
      now={now}
      windows={deps.windows}
      onBack={() => (slug === undefined ? chat.reset() : router.push('/create'))}
      onOpen={(opened) => router.push(`/create/${opened}`)}
      onRestore={(version) => void project.restore(version)}
      onSize={(width, height) => slug !== undefined && chat.send(s.sizeChange(width, height), sizePrompt(slug, width, height))}
      onReveal={reveal}
    />
  );
}

'use client';
// Knowledge graph page: what Regent remembers, or the owner's Library, drawn as
// a map on the dotted paper, and what it learned day by day. The key is top
// left, search and the opened memory or page share one card top right, and the
// zoom buttons are bottom left. What is shown and what is open live in the URL
// (`?view=`, `?node=`), so back and forward step through what was read.
import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { useRouter, useSearchParams } from '@/shared/infrastructure/router/adapter';
import { t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';
import { EmptyState } from '@/shared/ui/EmptyState';
import { ErrorState } from '@/shared/ui/ErrorState';
import { Loader } from '@/shared/ui/Loader';
import { usePaper } from '@/shared/ui/dots/paper';
import { revealInFolder } from '@/shared/infrastructure/opener';
import { CloseIcon, ExpandIcon, MinusIcon, PlusIcon } from '@/shared/ui/icons';
import { Segmented } from '@/shared/ui/Segmented';
import { GlassShades } from '@/shared/ui/shades/GlassShades';
import { indexFile } from '@/features/graph/domain/library';
import { countKinds, linksOf, searchNodes, type GraphSource, type MemoryGraph } from '@/features/graph/domain/memory';
import { toTimeline } from '@/features/graph/domain/timeline';
import { useAddSource } from '@/features/graph/viewmodels/useAddSource';
import { useLibraryCheck } from '@/features/graph/viewmodels/useLibraryCheck';
import { useForceLayout } from '@/features/graph/viewmodels/useForceLayout';
import { useGraphData } from '@/features/graph/viewmodels/useGraphData';
import { useSkills } from '@/features/graph/viewmodels/useSkills';
import { useDark, useStill } from '@/features/graph/viewmodels/useSystemLook';
import { AddSource } from './AddSource';
import { CheckLibrary } from './CheckLibrary';
import { GraphCanvas, type GraphCanvasHandle } from './GraphCanvas';
import { GraphKey } from './GraphKey';
import { GraphSearch } from './GraphSearch';
import { NodePanel } from './NodePanel';
import { Timeline } from './Timeline';

const CARD = 384; // px the card takes on the right, with its margins
const ROOM = { top: 76, right: 56, bottom: 28, left: 124 };
const ROOM_BESIDE_CARD = { ...ROOM, right: CARD + 66 }; // half a name clear of it

const NOTHING: MemoryGraph = { nodes: [], edges: [] };

type View = GraphSource | 'timeline';
const address = (view: View, node?: string): string => {
  const q = new URLSearchParams({ ...(view !== 'memory' && { view }), ...(node !== undefined && { node }) }).toString();
  return q === '' ? '/graph' : `/graph?${q}`;
};

export function GraphView() {
  const s = t().graph;
  const router = useRouter();
  const dark = useDark();
  const still = useStill();
  const params = useSearchParams();
  const view = (['library', 'timeline'] as const).find((v) => v === params.get('view')) ?? 'memory';
  const words = view === 'library' ? s.library.words : s.memory;
  usePaper(view === 'timeline' ? 'margins' : 'paper');
  const { graph, loading, error, reload } = useGraphData(view === 'library' ? view : 'memory');
  const skills = useSkills(view === 'timeline');
  const learned = useMemo(() => (view === 'timeline' ? toTimeline(graph.nodes, skills) : []), [view, graph, skills]);
  const layout = useForceLayout(view === 'timeline' ? NOTHING : graph, still);
  const asked = params.get('node') ?? undefined;
  const canvas = useRef<GraphCanvasHandle>(null);
  const card = useRef<HTMLDivElement>(null);
  const [query, setQuery] = useState('');
  const [kind, setKind] = useState<string>();

  const { nodes, edges } = graph;
  const node = useMemo(() => nodes.find((n) => n.id === asked), [nodes, asked]);
  const links = useMemo(() => (node === undefined ? [] : linksOf(node.id, graph)), [node, graph]);
  const kinds = useMemo(() => countKinds(nodes), [nodes]);
  const searching = query.trim() !== '';
  const hits = useMemo(() => (searching ? searchNodes(nodes, query, kind) : []), [nodes, query, kind, searching]);
  const lit = useMemo(() => {
    if (searching) return new Set(hits.map((n) => n.id));
    return kind === undefined ? undefined : new Set(nodes.filter((n) => n.kind === kind).map((n) => n.id));
  }, [searching, hits, nodes, kind]);

  const open = (id: string | undefined) => {
    setQuery('');
    if (id === asked) return;
    router.push(address(view, id));
    if (id === undefined) canvas.current?.focus();
  };
  const show = (next: View) => {
    setQuery('');
    setKind(undefined);
    router.push(address(next));
  };
  const add = useAddSource(view === 'library', ({ pages }) => {
    reload();
    open(pages[0]);
  });
  const check = useLibraryCheck();
  const openFound = (page: string) => {
    if (!nodes.some((n) => n.id === page)) reload(); // made after the map was drawn
    open(page);
  };
  const point = useCallback((id: string | undefined) => canvas.current?.hover(id), []);

  // Escape closes the opened memory, unless something lies over the page and
  // takes it. Ctrl or Cmd F searches.
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') {
        if (asked !== undefined && !e.defaultPrevented && document.querySelector('dialog[open], [aria-modal="true"]') === null) open(undefined);
      } else if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'f' && card.current !== null) {
        e.preventDefault();
        card.current.querySelector('input')?.focus();
      }
    };
    document.addEventListener('keydown', onKey);
    return () => document.removeEventListener('keydown', onKey);
  });

  const loaded = !loading && error === undefined;
  const ready = loaded && view !== 'timeline' && nodes.length > 0;
  const told = loaded && learned.length > 0;
  return (
    // `absolute`, not `fixed`: the page fills the main pane. The route's own
    // entrance made `fixed` mean that too, but not under reduced motion.
    <div className="map-page absolute inset-0 overflow-clip">
      {ready && (
        <GraphCanvas
          ref={canvas}
          layout={layout}
          dark={dark}
          still={still}
          selected={node?.id}
          lit={lit}
          inset={node !== undefined || searching ? ROOM_BESIDE_CARD : ROOM}
          onSelect={open}
          label={words.canvasLabel(nodes.length)}
        />
      )}
      {told && <Timeline items={learned} dark={dark} onOpen={(id) => router.push(address('memory', id))} />}
      {/* The page's own colour behind the title and key, so a memory passing
          under them never costs them their contrast. */}
      <header className="pointer-events-none absolute left-0 top-0 z-10 bg-[radial-gradient(farthest-side_at_0_0,var(--surface)_62%,transparent)] pb-10 pl-5 pr-14 pt-4">
        <h1 data-over-graph className="text-lg font-semibold leading-6 text-text-primary">{s.title}</h1>
        <p className="min-h-4 text-xs tabular-nums text-text-tertiary">{told ? s.timeline.count(learned.length) : ready && words.count(nodes.length, edges.length, graph.sources ?? 0)}</p>
        <Segmented
          label={s.views.label}
          options={[{ id: 'memory', label: s.views.memory }, { id: 'timeline', label: s.views.timeline }, { id: 'library', label: s.views.library }]}
          value={view}
          onChange={show}
          className="pointer-events-auto mt-2.5"
        />
        {ready && view === 'memory' && (
          <div data-over-graph className="pointer-events-auto -ml-1.5 mt-3 w-fit">
            <GraphKey kinds={kinds} picked={kind} onPick={setKind} dark={dark} />
          </div>
        )}
        {ready && graph.folder !== undefined && (
          <Button variant="ghost" size="sm" className="pointer-events-auto ml-1 mt-2 rounded-sm" onClick={() => revealInFolder(indexFile(graph.folder ?? ''))}>
            {s.library.openFolder}
          </Button>
        )}
      </header>

      {ready && (
        <>
          <div data-over-graph className="glass-bar absolute! right-14 top-3 z-10 flex max-h-[calc(100%-1.5rem)] w-80 max-w-[46%] flex-col overflow-clip rounded-2xl">
            <GraphSearch ref={card} query={query} onQuery={setQuery} hits={hits} onOpen={open} onPoint={point} dark={dark} words={words.search} />
            {view === 'library' && !searching && <AddSource add={add} />}
            {view === 'library' && !searching && <CheckLibrary check={check} onOpen={openFound} />}
            {node !== undefined && !searching && (
              <NodePanel node={node} links={links} onOpen={open} onPoint={point} onClose={() => open(undefined)} dark={dark} words={words.panel} />
            )}
          </div>
          <div data-over-graph className="glass-bar absolute! bottom-4 left-4 z-10 flex gap-0.5 rounded-2xl p-1.25">
            <Button variant="ghost" size="icon" aria-label={s.zoomOut} title={s.zoomOut} onClick={() => canvas.current?.zoom(0.7)}>
              <MinusIcon />
            </Button>
            <Button variant="ghost" size="icon" aria-label={s.fit} title={s.fit} onClick={() => canvas.current?.fit()}>
              <ExpandIcon />
            </Button>
            <Button variant="ghost" size="icon" aria-label={s.zoomIn} title={s.zoomIn} onClick={() => canvas.current?.zoom(1.4)}>
              <PlusIcon />
            </Button>
          </div>
        </>
      )}
      <Button
        variant="ghost"
        size="icon"
        aria-label={s.close}
        title={s.close}
        className="absolute right-3 top-3.5 z-10"
        onClick={() => router.push('/')}
      >
        <CloseIcon />
      </Button>

      {add.dragging && (
        <div className="pointer-events-none absolute inset-0 z-20 flex items-center justify-center bg-bg/70 pop-scrim">
          <p className="rounded-2xl border-2 border-dashed border-accent bg-surface px-6 py-4 text-sm text-text-secondary">{s.library.add.dropping}</p>
        </div>
      )}
      {!ready && !told && (
        <div className="on-paper alone absolute left-1/2 top-[46%] flex max-w-full -translate-x-1/2 -translate-y-1/2 flex-col items-center gap-3">
          {loading && (
            <>
              <GlassShades px={4} sweep="fast" />
              <Loader className="text-sm text-text-secondary" />
            </>
          )}
          {!loading && error !== undefined && (
            <>
              <ErrorState title={words.error} description={error} />
              <Button variant="secondary" size="sm" onClick={reload}>
                {s.retry}
              </Button>
            </>
          )}
          {!loading && error === undefined && (
            <>
              <EmptyState icon={<GlassShades px={4} className="mb-4" />} title={words.empty} hint={words.emptyHint} />
              {view === 'library' ? (
                <div className="w-80 max-w-full"><AddSource add={add} open /></div>
              ) : (
                <Button size="sm" onClick={() => router.push('/')}>
                  {s.emptyAction}
                </Button>
              )}
            </>
          )}
        </div>
      )}
    </div>
  );
}

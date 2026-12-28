'use client';
// ```mermaid blocks: the common kinds are read into Regent's own diagrams and
// drawn in dots (fromMermaid); the rest is drawn by Mermaid, on this computer.
// What can't be drawn, as every block half way through being written, is shown
// as the text it is.
import { useCallback, useEffect, useMemo, useState } from 'react';
import { fromMermaid } from '@/shared/diagram/fromMermaid';
import { t } from '@/shared/i18n/t';
import { ExpandIcon } from '@/shared/ui/icons';
import { DiagramLightbox } from '@/shared/ui/markdown/DiagramLightbox';
import { renderMermaid } from '@/shared/ui/markdown/mermaidLoader';
import { SpecDiagram } from '@/shared/ui/markdown/SpecDiagram';
import { useInnerHtml } from '@/shared/ui/useInnerHtml';

function RawSource({ code, error }: { code: string; error?: string }) {
  const s = t().chat.markdown;
  return (
    <div className="my-2 overflow-hidden rounded-md bg-hover">
      <div className="px-3 py-1.5 font-mono text-xs text-text-tertiary">
        mermaid
      </div>
      {error !== undefined && (
        <p className="px-3 pb-1 text-xs text-danger">
          {s.diagramError}: {error}
        </p>
      )}
      <pre className="m-0 overflow-x-auto px-3 pb-3 font-mono text-xs leading-relaxed text-text-primary">{code}</pre>
    </div>
  );
}

export function MermaidDiagram({ code }: { code: string }) {
  const trimmed = code.replace(/\n+$/, '');
  const spec = useMemo(() => fromMermaid(trimmed), [trimmed]);
  return spec === null ? <ByMermaid code={trimmed} /> : <SpecDiagram spec={spec} />;
}

function ByMermaid({ code }: { code: string }) {
  const s = t().chat.markdown;
  const [svg, setSvg] = useState<string | undefined>(undefined);
  const [error, setError] = useState<string | undefined>(undefined);
  const [open, setOpen] = useState(false);
  const close = useCallback(() => setOpen(false), []);

  useEffect(() => {
    let alive = true;
    setSvg(undefined);
    setError(undefined);
    renderMermaid(code).then(
      (result) => {
        if (alive) setSvg(result);
      },
      (err: unknown) => {
        if (alive) setError(err instanceof Error ? err.message : String(err));
      },
    );
    return () => {
      alive = false;
    };
  }, [code]);
  const html = useInnerHtml(svg ?? '');

  if (svg === undefined) return <RawSource code={code} error={error} />;
  return (
    <figure className="relative my-5">
      <div className="[&_svg]:mx-auto [&_svg]:h-auto [&_svg]:max-w-full" dangerouslySetInnerHTML={html} />
      <button
        type="button"
        aria-label={s.openDiagram}
        title={s.openDiagram}
        onClick={() => setOpen(true)}
        className="absolute -top-1.5 right-0 grid size-8 cursor-pointer place-items-center rounded-lg text-text-tertiary transition-colors hover:bg-hover hover:text-text-primary active:scale-[0.95]"
      >
        <ExpandIcon className="size-4" />
      </button>
      {open && (
        <DiagramLightbox title="" onClose={close}>
          {() => <div className="flex h-full w-full items-center justify-center [&_svg]:h-full [&_svg]:max-h-full [&_svg]:max-w-full!" dangerouslySetInnerHTML={html} />}
        </DiagramLightbox>
      )}
    </figure>
  );
}

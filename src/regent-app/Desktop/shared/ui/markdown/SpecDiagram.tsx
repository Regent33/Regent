'use client';
// A diagram in a chat: on the page itself, without a frame, under its name. It
// grows while Regent is still writing it. The button opens it on a sheet of its
// own, to look closer or to turn it.
import { type ComponentType, createContext, lazy, Suspense, useCallback, useEffect, useState } from 'react';
import { closeJson, growingReply } from '@/shared/diagram/growing';
import { inSpace } from '@/shared/diagram/inSpace';
import { isKindName } from '@/shared/diagram/kindTags';
import { extractPresentSpec, type PresentSpec } from '@/shared/diagram/presentSpec';
import { t } from '@/shared/i18n/t';
import { ExpandIcon } from '@/shared/ui/icons';
import { DiagramLightbox } from '@/shared/ui/markdown/DiagramLightbox';
import type { DrawingProps } from '@/shared/ui/markdown/Drawing';

/** The drawings could not be fetched: whoever shows one hears of it, and the rest of the App goes on. */
function Missing({ onFail }: DrawingProps) {
  useEffect(() => onFail?.(), [onFail]);
  return null;
}
const load = () => import('@/shared/ui/markdown/Drawing').catch(() => ({ default: Missing }));
export const Drawing = lazy<ComponentType<DrawingProps>>(load);
/** Fetches the drawings before the first one is needed: on a call, the voice waits for it. */
export const warmDrawing = (): void => void load();

/** Whether the message around is still being written. */
export const Writing = createContext(false);
/** A diagram has begun in this block, and there is nothing to draw yet. */
export const hasBegun = (code: string): boolean => FIRST_LETTERS.test(code.trim()) || growingReply(code.trimStart()) !== undefined;
/** `{"type":"flo`, as far as it has come. */
const FIRST_LETTERS = /^\{\s*(?:"(?:t(?:y(?:p(?:e(?:"\s*(?::\s*(?:"[\w -]*)?)?)?)?)?)?)?)?$/i;

/** Tags whose body may be a diagram: the two the instructions ask for, none, and
 * the name of any kind, since a model told to write `{"type":"timeline"}` reaches
 * for ```timeline often enough. */
const mayDraw = (tag: string) => ['', 'json', 'present', 'diagram'].includes(tag) || isKindName(tag);

/** The diagram in a fenced block, or null (then it is code). A block that is
 * still being written is a diagram as soon as there is something to draw. */
export function specFromCode(language: string, code: string): PresentSpec | null {
  const tag = language.trim().toLowerCase();
  if (!mayDraw(tag)) return null;
  const trimmed = code.trim();
  if (!trimmed.startsWith('{') || !trimmed.includes('"type"')) return null;
  const { spec } = extractPresentSpec(trimmed);
  if (spec !== null) return spec;
  const closed = closeJson(trimmed);
  return closed === null || closed === trimmed ? null : extractPresentSpec(closed).spec;
}

export function SpecDiagram({ spec }: { spec: PresentSpec }) {
  const s = t().chat.markdown;
  const [open, setOpen] = useState(false);
  const [failed, setFailed] = useState(false);
  const fail = useCallback(() => setFailed(true), []);
  const close = useCallback(() => setOpen(false), []);
  const title = spec.title.trim();
  if (failed) return <p role="status" className="my-2 text-xs text-text-tertiary">{s.diagramError}</p>;
  return (
    <figure className="relative my-5">
      {title !== '' && <figcaption className="mb-3 px-11 text-center text-[15px] font-[640] text-balance text-text-primary">{title}</figcaption>}
      <Suspense fallback={<div className="drawing-wait" />}>
        <Drawing spec={spec} onFail={fail} />
      </Suspense>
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
        <DiagramLightbox title={title} solid={inSpace(spec)} onClose={close}>
          {(zoom) => <Suspense fallback={null}><Drawing spec={spec} room={1100} zoom={zoom} /></Suspense>}
        </DiagramLightbox>
      )}
    </figure>
  );
}

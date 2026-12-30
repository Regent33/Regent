// The diagram of one answer on a call: on the page from its first whole piece,
// growing with each reply that comes while Regent still writes it.
import type { Dispatch, SetStateAction } from 'react';
import { fetchTopicImage } from '@/features/butler/data/topicImage';
import type { ButlerState } from '@/features/butler/domain/phase';
import { nextPresentation } from '@/features/butler/domain/presentation';
import { growingReply } from '@/shared/diagram/growing';
import { extractPresentSpec, type PresentSpec } from '@/shared/diagram/presentSpec';

/** The first letters of a block, before it says which kind it is. */
const BEGINS = /^\s*(?:```[a-z]*\s*)?\{\s*(?:"t?y?p?e?"?\s*:?\s*"?[^"]*)?$/i;

/** The diagram in a reply so far. `undefined`: one has begun, and there is
 * nothing of it to draw yet. */
export function diagramIn(reply: string): PresentSpec | null | undefined {
  const { spec } = extractPresentSpec(reply);
  if (spec) return spec;
  if (BEGINS.test(reply)) return undefined;
  const growing = growingReply(reply);
  return growing ? (growing.spec ?? undefined) : null;
}

export function callDiagram({ setState, shown, mayShow, onItsOwn }: {
  setState: Dispatch<SetStateAction<ButlerState>>;
  /** This turn's diagram is on the page. */
  shown: { current: boolean };
  /** The call is still on, and no map has the page. */
  mayShow: () => boolean;
  /** Nothing else was put on the page: a picture of the topic may join it. */
  onItsOwn: () => boolean;
}): (spec: PresentSpec) => void {
  let drawn = '';
  return (spec) => {
    if (!mayShow()) return;
    const now = JSON.stringify(spec);
    const first = !shown.current;
    // The same one again is no news: drawn anew it would start over.
    if (!first && now === drawn) return;
    drawn = now;
    shown.current = true;
    setState((s) =>
      // Put away while it was still being written: it stays away.
      first || s.presentation.kind === 'diagram'
        ? { ...s, presentation: nextPresentation(s.presentation, { type: 'diagram', spec }) }
        : s,
    );
    if (first) void fetchTopicImage(spec.title).then((item) => {
      if (item && mayShow() && onItsOwn()) setState((s) => ({ ...s, content: [item] }));
    });
  };
}

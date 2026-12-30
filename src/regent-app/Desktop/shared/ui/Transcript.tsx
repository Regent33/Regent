'use client';
// The scrolling message list — a plain vertical column that auto-scrolls to
// the newest item, skipping the animation for reduced-motion users. Autoscroll
// is suppressed while the caller reports the user has scrolled away from the
// bottom (`stickToBottom={false}`) — see ChatView's scroll tracking, which
// also renders the floating scroll-to-bottom button.
import { useEffect, useRef } from 'react';
import { Wave } from '@/shared/ui/dots/Wave';
import { MessageRow } from '@/shared/ui/MessageRow';
import { StepsCard } from '@/shared/ui/StepsCard';
import { TurnEnd, turnEnds } from '@/shared/ui/TurnEnd';
import type { QuestionnaireAnswer } from '@/shared/kernel/questionnaire';
import type { TranscriptItem } from '@/shared/kernel/transcript';

/** What Regent did, step after step, stands together on one card. */
function steps(items: readonly TranscriptItem[]): (readonly TranscriptItem[])[] {
  const groups: TranscriptItem[][] = [];
  for (const item of items) {
    const before = groups.at(-1);
    if (item.kind === 'tool' && before?.[0]?.kind === 'tool') before.push(item);
    else groups.push([item]);
  }
  return groups;
}

export function Transcript({
  items,
  busy = false,
  onApproval,
  onQuestion,
  stickToBottom = true,
  bottomClearance,
}: {
  items: readonly TranscriptItem[];
  /** A turn is in flight — show the pending dots in the reply's slot until
   * the first streamed text arrives (reasoning models think silently first). */
  busy?: boolean;
  onApproval?: (approved: boolean, feedback?: string, card?: string) => void;
  onQuestion?: (answer: QuestionnaireAnswer) => void;
  stickToBottom?: boolean;
  /** Height class for the bottom sentinel (e.g. "h-[8.5rem]") — clearance for
   * a composer floating OVER the scroll area. Part of the CONTENT on purpose:
   * bottom padding on the scroll container itself is excluded from the
   * scrollable extent (Chromium), so it never actually cleared anything. The
   * sentinel is what every scroll-to-bottom path targets, so a full scroll
   * always leaves the last message visible above the overlay. */
  bottomClearance?: string;
}) {
  const bottomRef = useRef<HTMLDivElement>(null);
  // This component remounts fresh (ChatView's Loader/Hero/Transcript
  // ternary) the moment items first go from empty to non-empty — history
  // load and a brand-new chat's first send both land here. That first run is
  // a STARTING position, not an animation: jump instantly. Every later
  // append (streaming, the next send) keeps the smooth "follow" scroll.
  const hasScrolledRef = useRef(false);

  useEffect(() => {
    if (!stickToBottom) return;
    const reduceMotion = matchMedia('(prefers-reduced-motion: reduce)').matches;
    const instant = reduceMotion || !hasScrolledRef.current;
    bottomRef.current?.scrollIntoView({ block: 'end', behavior: instant ? 'auto' : 'smooth' });
    if (items.length > 0) hasScrolledRef.current = true;
  }, [items, stickToBottom]);

  const last = items.at(-1);
  const shows = (last?.kind === 'assistant' && last.streaming) || (last?.kind === 'thinking' && last.live);
  const pending = busy && !shows;
  const ends = turnEnds(items, busy);
  let next = 0;

  return (
    <div className="mx-auto flex max-w-175 flex-col [--dock:inherit] gap-5 px-6 pt-8 text-[14.5px] leading-[1.62]">
      {steps(items).map((group, i) => {
        const first = next;
        next += group.length;
        const end = ends.get(next - 1);
        return (
        <div
          key={i}
          // `far-off`: what is scrolled away is not laid out or painted.
          className="far-off group/turn has-data-turn-row:-mb-4 motion-safe:animate-[message-in_280ms_var(--ease-pop)]"
        >
          {group[0]?.kind === 'tool' ? (
            <div className="rounded-xl bg-paper py-1.25 shadow-[inset_0_0_0_1px_var(--stroke-tertiary)]">
              <StepsCard items={group.filter((item) => item.kind === 'tool')} live={busy && next === items.length} />
            </div>
          ) : (
            group.map((item, j) => <MessageRow key={j} item={item} at={first + j} onApproval={onApproval} onQuestion={onQuestion} />)
          )}
          {end !== undefined && <TurnEnd at={next - 1} newest={next === items.length} steps={group[0]?.kind === 'tool'} {...end} />}
        </div>
        );
      })}
      {pending && (
        <div className="py-1 motion-safe:animate-[fadeIn_150ms_var(--ease-pop)]">
          <Wave />
        </div>
      )}
      <div ref={bottomRef} className={bottomClearance} />
    </div>
  );
}

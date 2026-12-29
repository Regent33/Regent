'use client';
// The words Regent writes beside the things on the owner's screen, each with
// its mark, numbered once there are several. A HUD over other apps' pixels:
// neutral and high-contrast in either theme.
import { isMark } from '@/features/pointer/domain/mark';
import { layNotes } from '@/features/pointer/domain/note';
import { Mark } from '@/features/pointer/presentation/Mark';
import type { Shot } from '@/features/pointer/viewmodels/usePointerShot';

const APPEAR =
  '@keyframes rgn-in{from{opacity:0;transform:translateY(4px) scale(.97)}}.rgn{animation:rgn-in .2s cubic-bezier(.23,1,.32,1)}' +
  '@media (prefers-reduced-motion: reduce){@keyframes rgn-in{from{opacity:0}}}';

/** `flying`: the pointer has not reached the newest one yet, so it waits. */
export function Notes({ notes, flying }: { notes: readonly Shot[]; flying: number | null }) {
  const cards = layNotes(notes, { width: window.innerWidth, height: window.innerHeight });
  return (
    <>
      <style>{APPEAR}</style>
      {notes.map((one, i) =>
        one.seq === flying ? null : (
          <div key={one.seq}>
            {isMark(one.mark) && <Mark kind={one.mark} spot={one} />}
            <p
              className="rgn absolute flex items-start gap-2 rounded-2xl bg-[rgb(20_20_22/0.92)] px-3 py-[7px] font-medium text-[14px] text-white leading-5 shadow-lg ring-1 ring-white/15"
              style={{ left: cards[i].x, top: cards[i].y, width: cards[i].width }}
            >
              {notes.length > 1 && (
                <span className="grid size-5 shrink-0 place-items-center rounded-full bg-accent-fill font-semibold text-[12px] text-on-accent tabular-nums">
                  {i + 1}
                </span>
              )}
              <span className="min-w-0 break-words">{one.note}</span>
            </p>
          </div>
        ),
      )}
    </>
  );
}

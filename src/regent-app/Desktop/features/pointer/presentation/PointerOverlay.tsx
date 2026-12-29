'use client';
// Butler Point's overlay page (/pointer, its own click-through window that
// never takes focus): flies the arrow from the cursor to the target, names
// it, and holds while Butler talks about it (a `pointer-release` event when
// the reply has been spoken), then fades and hides the window. Notes it wrote
// stay up together for longer, or until the next question.
import { listen } from '@tauri-apps/api/event';
import { holdWindow, releaseWindow } from '@/features/pointer/data/overlayWindow';
import { useEffect, useLayoutEffect, useRef, useState } from 'react';
import {
  DWELL,
  NOTE_DWELL,
  type Pt,
  fadeAfterRelease,
  planFlight,
  pointOnArc,
} from '@/features/pointer/domain/flight';
import { isMark, markPath } from '@/features/pointer/domain/mark';
import { Cursor } from '@/features/pointer/presentation/Cursor';
import { keep } from '@/features/pointer/domain/note';
import { Mark } from '@/features/pointer/presentation/Mark';
import { Notes } from '@/features/pointer/presentation/Notes';
import { type Shot, usePointerShot } from '@/features/pointer/viewmodels/usePointerShot';

const FADE_MS = 200;
const easeOut = (t: number) => 1 - (1 - t) ** 3;

export function PointerOverlay() {
  const shot = usePointerShot();
  const arrow = useRef<HTMLDivElement>(null);
  const ring = useRef<HTMLSpanElement>(null);
  const [phase, setPhase] = useState<'hidden' | 'flying' | 'landed'>('hidden');
  const [notes, setNotes] = useState<readonly Shot[]>([]);

  useEffect(() => {
    for (const el of [document.documentElement, document.body]) el.style.background = 'transparent';
  }, []);

  // Layout effect: the arrow is placed before the first paint, never at 0,0.
  useLayoutEffect(() => {
    if (!shot) return;
    const from = { x: shot.from_x, y: shot.from_y };
    // With a mark, the arrow lands just outside it, never over the thing.
    const to = isMark(shot.mark) ? markPath(shot.mark, shot).tip : { x: shot.x, y: shot.y };
    const { control, durationMs } = planFlight(from, to, shot.speed);
    const up = keep(notes, shot);
    setNotes(up);
    const dwell = up.length ? NOTE_DWELL : DWELL;
    holdWindow('arrow');
    const still = matchMedia('(prefers-reduced-motion: reduce)').matches;
    const flight = still ? 0 : durationMs;
    const moveTo = (p: Pt) => {
      if (arrow.current) arrow.current.style.transform = `translate(${p.x}px, ${p.y}px)`;
    };
    let pulse: Animation | undefined;
    const land = () => {
      moveTo(to);
      setPhase('landed');
      // "Look here" for as long as the arrow holds. Reduced motion: the same
      // pulse as a fade, no scaling.
      pulse = ring.current?.animate(
        still
          ? [{ opacity: 0.7 }, { opacity: 0 }]
          : [
              { transform: 'scale(0.4)', opacity: 0.7 },
              { transform: 'scale(1.8)', opacity: 0 },
            ],
        { duration: 1400, easing: 'ease-out', iterations: Number.POSITIVE_INFINITY },
      );
    };
    let frame = 0;
    const start = performance.now();
    const step = (now: number) => {
      const t = Math.min((now - start) / flight, 1);
      moveTo(pointOnArc(from, control, to, easeOut(t)));
      if (t < 1) frame = requestAnimationFrame(step);
      else land();
    };
    setPhase('flying');
    if (flight === 0) land();
    else {
      moveTo(from);
      frame = requestAnimationFrame(step);
    }
    let fade = 0;
    let hide = 0;
    const fadeIn = (ms: number) => {
      clearTimeout(fade);
      clearTimeout(hide);
      fade = window.setTimeout(() => setPhase('hidden'), ms);
      hide = window.setTimeout(
        () => releaseWindow('arrow'),
        ms + FADE_MS,
      );
    };
    fadeIn(flight + dwell.maxMs); // the cap, if no release ever comes
    const released = listen<{ now?: boolean } | null>('pointer-release', ({ payload }) =>
      fadeIn(payload?.now ? 0 : fadeAfterRelease(performance.now() - start, flight, dwell)),
    );
    // One Regent cursor at a time: now it does something instead (RegentHand).
    const acted = listen<{ at: unknown }>('hand', (e) => e.payload.at && fadeIn(0));
    return () => {
      cancelAnimationFrame(frame);
      clearTimeout(fade);
      clearTimeout(hide);
      pulse?.cancel();
      for (const on of [released, acted]) void on.then((stop) => stop());
    };
  }, [shot]);

  if (!shot) return null;
  // Keep the name on screen near the right and bottom edges.
  const flipX = shot.x > window.innerWidth - 280;
  const flipY = shot.y > window.innerHeight - 64;
  return (
    <div
      aria-hidden
      className="pointer-events-none fixed inset-0 transition-opacity duration-200"
      style={{ opacity: phase === 'hidden' ? 0 : 1 }}
    >
      <Notes notes={notes} flying={phase === 'flying' ? shot.seq : null} />
      {!shot.note && isMark(shot.mark) && phase !== 'flying' && (
        <Mark key={shot.seq} kind={shot.mark} spot={shot} />
      )}
      <div ref={arrow} className="absolute top-0 left-0 will-change-transform">
        <span
          ref={ring}
          className="absolute -top-6 -left-6 size-12 rounded-full border-2 border-accent opacity-0"
        />
        <Cursor />
        {shot.label && !shot.note && (
          // A HUD over other apps' pixels: neutral and high-contrast in either theme.
          <span
            className={`absolute max-w-60 truncate whitespace-nowrap rounded-full bg-[rgb(20_20_22/0.88)] px-3 py-1 font-medium text-[14px] text-white shadow-lg backdrop-blur-md transition-opacity duration-200 ${
              flipX ? 'right-5' : 'left-8'
            } ${flipY ? 'bottom-5' : 'top-9'}`}
            style={{ opacity: phase === 'landed' ? 1 : 0 }}
          >
            {shot.label}
          </span>
        )}
      </div>
    </div>
  );
}

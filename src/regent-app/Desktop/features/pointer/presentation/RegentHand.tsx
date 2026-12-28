'use client';
// Regent's own cursor using an app: it flies to the thing, presses, drags,
// scrolls or types, while the user's mouse stays where they left it.
import { useLayoutEffect, useRef } from 'react';
import type { Pt } from '@/features/pointer/domain/flight';
import { DRAG_MS, FADE_MS, flightMs, type HandAct, stretch } from '@/features/pointer/domain/hand';
import { Cursor } from '@/features/pointer/presentation/Cursor';
import { useHand } from '@/features/pointer/viewmodels/useHand';
import { ChevronDownIcon } from '@/shared/ui/icons';

/** Leaves at once and settles at the end: a quick hand, not a machine. */
const REACH = 'cubic-bezier(0.23, 1, 0.32, 1)';
const move = (p: Pt) => `translate(${p.x}px, ${p.y}px)`;
const pt = ([x, y]: readonly [number, number]): Pt => ({ x, y });

/** Where the cursor is on screen right now, even halfway through a flight. */
function placeOf(el: HTMLElement): Pt {
  const { m41, m42 } = new DOMMatrixReadOnly(getComputedStyle(el).transform);
  return { x: m41, y: m42 };
}

export function RegentHand() {
  const { act, spot, leaving } = useHand();
  const hand = useRef<HTMLDivElement>(null);
  const body = useRef<HTMLDivElement>(null);
  const wake = useRef<HTMLDivElement>(null);
  const trail = useRef<HTMLDivElement>(null);
  const rings = useRef<HTMLDivElement>(null);
  /** On screen already, so the next flight starts from where it is. */
  const out = useRef(false);

  // Layout effect: placed before the first paint, never seen at 0,0.
  useLayoutEffect(() => {
    if (!act) out.current = false;
    if (!act?.at || !hand.current || !body.current) return;
    const still = matchMedia('(prefers-reduced-motion: reduce)').matches;
    const at = pt(act.at);
    const end = act.act === 'drag' ? pt(act.to) : at;
    const start = out.current && !act.moved ? placeOf(hand.current) : pt(act.from);
    const fly = still ? 0 : flightMs(act, Date.now());
    const drag = act.act === 'drag' && !still ? DRAG_MS : 0;
    hand.current.style.transform = move(end);
    if (!out.current) hand.current.animate([{ opacity: 0 }, { opacity: 1 }], 120);
    out.current = true;
    if (still) {
      // The same news without the movement: the place lights up and fades.
      rings.current?.firstElementChild?.animate([{ opacity: 0.9 }, { opacity: 0 }], 600);
      return;
    }
    hand.current.animate(
      [
        { transform: move(start), easing: REACH },
        { transform: move(at), offset: fly / (fly + drag) },
        { transform: move(end) },
      ],
      fly + drag,
    );

    const flown = stretch(at, start);
    if (wake.current && flown.length > 24) {
      const back = `rotate(${flown.angle}deg)`;
      wake.current.style.width = `${Math.min(flown.length * 0.6, 180)}px`;
      wake.current.animate(
        [
          { transform: `${back} scaleX(0.2)`, opacity: 0 },
          { transform: `${back} scaleX(1)`, opacity: 0.75, offset: 0.3 },
          { transform: `${back} scaleX(0)`, opacity: 0 },
        ],
        { duration: fly + 80, easing: 'ease-out' },
      );
    }
    if (drag && trail.current) {
      const { length, angle } = stretch(at, end);
      Object.assign(trail.current.style, {
        left: `${at.x}px`,
        top: `${at.y}px`,
        width: `${length}px`,
        rotate: `${angle}deg`,
      });
      trail.current.animate(
        [
          { transform: 'scaleX(0)', opacity: 0.6 },
          { transform: 'scaleX(1)', opacity: 0.6, offset: 0.4 },
          { transform: 'scaleX(1)', opacity: 0 },
        ],
        { duration: drag / 0.4, delay: fly },
      );
    }
    if (act.act === 'scroll') return;
    // Showing where something is: two rings, and nothing is pressed.
    const points = act.act === 'point';
    const presses = points ? [0, 420] : act.act === 'double' ? [0, 130] : [0];
    for (const [i, later] of presses.entries()) {
      // Down as it lands, up a moment after; a drag stays down until it is there.
      const press = points ? null : body.current;
      press?.animate(
        [
          { transform: 'scale(1)' },
          { transform: 'scale(0.82)', offset: 0.3 },
          { transform: 'scale(0.82)', offset: drag ? 0.85 : 0.4 },
          { transform: 'scale(1)' },
        ],
        {
          duration: drag ? drag + 100 : presses.length > 1 ? 120 : 220,
          delay: Math.max(fly - 40, 0) + later,
          easing: 'ease-out',
        },
      );
      rings.current?.children[i]?.animate(
        [
          { transform: 'scale(0.35)', opacity: 0.95 },
          { transform: 'scale(1.5)', opacity: 0 },
        ],
        { duration: 480, delay: fly + drag + later, easing: REACH },
      );
    }
  }, [act]);

  if (!act) return null;
  // The name stays on the screen, whichever edge the cursor is at.
  const [x, y] = spot;
  const side = `${x > innerWidth - 130 ? 'right-1' : 'left-7'} ${y > innerHeight - 70 ? 'bottom-2' : 'top-8'}`;
  return (
    <div
      aria-hidden
      className="pointer-events-none fixed inset-0 overflow-hidden transition-opacity ease-out"
      style={{ opacity: leaving ? 0 : 1, transitionDuration: `${FADE_MS}ms` }}
    >
      <div ref={trail} className="absolute h-[3px] origin-left rounded-full bg-accent opacity-0" />
      <div ref={hand} className="absolute top-0 left-0 will-change-transform">
        <div
          ref={wake}
          className="absolute -top-[2px] left-0 h-1 origin-left rounded-full bg-gradient-to-r from-accent to-transparent opacity-0"
        />
        {/* A right click lights up the right half only. */}
        <div ref={rings} className={act.act === 'right' ? '[clip-path:inset(-48px_-48px_-48px_0)]' : ''}>
          {[0, 1].map((i) => (
            <span
              key={i}
              className="absolute -top-6 -left-6 size-12 rounded-full border-[3px] border-accent opacity-0 shadow-[0_0_0_1px_rgb(255_255_255/0.7)]"
            />
          ))}
        </div>
        <div ref={body} className="absolute top-0 left-0 origin-top-left">
          <Cursor />
        </div>
        <span
          className={`absolute ${side} flex items-center gap-1 whitespace-nowrap rounded-full bg-accent-fill px-2.5 py-[3px] font-medium text-[12px] text-white shadow-[0_2px_8px_rgb(0_0_0/0.3)]`}
        >
          Regent
          <Doing act={act.act} to={act.to} />
        </span>
      </div>
    </div>
  );
}

/** What the tag adds to the name when the cursor itself does not move. */
function Doing({ act, to }: Pick<HandAct, 'act' | 'to'>) {
  if (act === 'type' || act === 'key')
    return <span className="h-3 w-[2px] rounded-full bg-white motion-safe:animate-pulse" />;
  if (act !== 'scroll') return null;
  const [across, down] = to;
  const turn = across > 0 ? '-rotate-90' : across < 0 ? 'rotate-90' : down < 0 ? 'rotate-180' : '';
  return <ChevronDownIcon className={`size-3 ${turn}`} />;
}

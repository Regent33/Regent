'use client';
// A trigger and a floating panel under (or over) it. Escape closes it and puts
// focus back on the trigger; a press outside, or focus moving on to something
// outside, closes it too. A keyboard click on the trigger moves focus into the
// panel, a mouse click does not. The panel springs out of the trigger's corner
// and shrinks back into it as it closes (`pop-spring`, app/popups.css); under
// reduced motion it only fades. It turns round where it would be cut off, to
// the other side or the other edge, and
// scrolls when even the bigger side is too small (popPlace).
//
// Layers, for the whole app: sticky bars z-10, popovers z-20, overlays z-50.
import { type MouseEvent, type ReactNode, useCallback, useEffect, useId, useLayoutEffect, useRef, useState } from 'react';
import { edgeFor, placeFor, seenIn, type Side } from '@/shared/ui/popPlace';
import { usePresence } from '@/shared/ui/usePresence';

/** What the trigger element must carry; spread it onto a Button. */
export interface PopoverTrigger {
  readonly 'aria-haspopup': 'dialog';
  readonly 'aria-expanded': boolean;
  readonly 'aria-controls': string;
  readonly onClick: (event: MouseEvent) => void;
}

export interface PopoverProps {
  /** Names the panel for assistive tech. */
  readonly label: string;
  readonly trigger: (props: PopoverTrigger) => ReactNode;
  /** The panel's content, or a function of how to close it (a menu closes on pick). */
  readonly children: ReactNode | ((close: () => void) => ReactNode);
  readonly side?: Side;
  /** Which edge of the trigger the panel lines up with. */
  readonly align?: 'left' | 'right';
  /** A Tailwind width class. */
  readonly width?: string;
  /** The gap between the trigger and the panel, in px. A trigger in a bar
   * passes enough to clear the bar's own edge. */
  readonly gap?: number;
  readonly defaultOpen?: boolean;
  /** Stand on the nearest positioned ancestor instead of the trigger: over an
   * input bar, so a tall message is not covered. */
  readonly onBar?: boolean;
}

const FIRST_FOCUSABLE = 'button:not(:disabled), input:not(:disabled), [href], [tabindex]:not([tabindex="-1"])';

/** Kept free between a pop-up and the edge that would cut it off. */
const EDGE = 8;

export function Popover({
  label,
  trigger,
  children,
  side: wanted = 'down',
  align: edge = 'right',
  width = 'w-80',
  gap = 8,
  defaultOpen = false,
  onBar = false,
}: PopoverProps) {
  const [open, setOpen] = useState(defaultOpen);
  const wrap = useRef<HTMLDivElement>(null);
  const panel = useRef<HTMLDivElement>(null);
  const byKeyboard = useRef(false);
  const id = useId();
  const close = useCallback(() => setOpen(false), []);
  // Stays up while its exit plays (app/popups.css).
  const { shown, closing } = usePresence(open);
  const [place, setPlace] = useState<{ readonly side: Side; readonly room?: number; readonly align?: 'left' | 'right' }>({ side: wanted });
  const { side, room, align = edge } = place;
  // Before the first paint, so it never jumps. offsetHeight: the spring has not scaled it.
  useLayoutEffect(() => {
    const el = panel.current;
    const stands = el?.offsetParent?.getBoundingClientRect();
    if (!shown || el === null || stands === undefined) return;
    const seen = seenIn(el);
    const taken = gap + EDGE;
    setPlace({
      ...placeFor(wanted, el.scrollHeight, stands.top - seen.top - taken, seen.bottom - stands.bottom - taken),
      align: edgeFor(edge, el.offsetWidth, seen.right - stands.left - EDGE, stands.right - seen.left - EDGE),
    });
  }, [shown, wanted, gap, edge]);

  useEffect(() => {
    if (!open) return;
    const onKey = (event: KeyboardEvent) => {
      if (event.key !== 'Escape') return;
      // Taken before anything else hears it: the popover closes, nothing behind it does.
      event.preventDefault();
      event.stopPropagation();
      setOpen(false);
      wrap.current?.querySelector<HTMLElement>(':scope > [aria-haspopup]')?.focus();
    };
    const onPress = (event: PointerEvent) => {
      if (!wrap.current?.contains(event.target as Node)) setOpen(false);
    };
    document.addEventListener('keydown', onKey, true);
    document.addEventListener('pointerdown', onPress, true);
    if (byKeyboard.current) {
      byKeyboard.current = false;
      panel.current?.querySelector<HTMLElement>(FIRST_FOCUSABLE)?.focus();
    }
    return () => {
      document.removeEventListener('keydown', onKey, true);
      document.removeEventListener('pointerdown', onPress, true);
    };
  }, [open]);

  return (
    <div
      ref={wrap}
      className={onBar ? undefined : 'relative'}
      onBlur={(event) => {
        // Focus left for another element (Tab past the end); a click on the
        // panel's own blank space has no next element and must not close it.
        const next = event.relatedTarget as Node | null;
        if (next !== null && !event.currentTarget.contains(next)) setOpen(false);
      }}
    >
      {trigger({
        'aria-haspopup': 'dialog',
        'aria-expanded': open,
        'aria-controls': id,
        onClick: (event) => {
          byKeyboard.current = event.detail === 0;
          setOpen((was) => !was);
        },
      })}
      {shown && (
        <div
          ref={panel}
          id={id}
          role="dialog"
          aria-label={label}
          // A press on something in it that takes no focus (a label, blank
          // space) stays in it: in a dialog the focus went to the dialog, and
          // the panel closed before the click counted.
          tabIndex={-1}
          data-closing={closing || undefined}
          // Springs out of the trigger's corner, ScreenForge's popover motion.
          className={`pop-spring absolute z-20 max-w-[calc(100vw-2rem)] overflow-x-clip overflow-y-auto [scrollbar-width:none] pop-sheet rounded-2xl whitespace-normal outline-none ${width} ${
            side === 'down' ? 'top-full' : 'bottom-full'
          } ${align === 'right' ? 'right-0' : 'left-0'}`}
          style={{
            [side === 'down' ? 'marginTop' : 'marginBottom']: gap,
            maxHeight: room,
            transformOrigin: `${side === 'down' ? 'top' : 'bottom'} ${align}`,
          }}
        >
          {typeof children === 'function' ? children(close) : children}
        </div>
      )}
    </div>
  );
}

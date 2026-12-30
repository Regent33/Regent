'use client';
// A draggable text panel (Conversation, Results, Insights): a sheet of glass,
// its name as the drag handle, click-to-front, a spring pop-in
// on mount. A drag pushes the position through immediately (useDragResize owns
// the pointer-capture gesture). Reduced motion skips the pop-in. Pictures and
// videos have their own card (MediaCard).
import { animated, useSpring } from '@react-spring/web';
import { useEffect, type ReactNode } from 'react';
import { Button } from '@/shared/ui/Button';
import { CloseIcon } from '@/shared/ui/icons';
import { useDragResize } from '@/features/butler/presentation/useDragResize';

export interface FloatingWindowProps {
  title: string;
  closeLabel: string;
  x: number;
  y: number;
  z: number;
  width?: number;
  onFocus: () => void;
  onClose: () => void;
  onMove: (x: number, y: number) => void;
  children: ReactNode;
}

const reducedMotion = () => matchMedia('(prefers-reduced-motion: reduce)').matches;

export function FloatingWindow({
  title,
  closeLabel,
  x,
  y,
  z,
  width = 300,
  onFocus,
  onClose,
  onMove,
  children,
}: FloatingWindowProps) {
  const [pos, api] = useSpring(() => ({
    x,
    y,
    scale: reducedMotion() ? 1 : 0.96,
    opacity: reducedMotion() ? 1 : 0,
    config: { tension: 320, friction: 32 },
  }));

  // Reopen at the remembered geometry (registry owns persistence).
  useEffect(() => {
    void api.start({ x, y, immediate: true });
  }, [api, x, y]);

  // Pop in once on mount — skipped outright when reduced motion is asked for.
  useEffect(() => {
    void api.start({ scale: 1, opacity: 1, immediate: reducedMotion() });
    // eslint-disable-next-line react-hooks/exhaustive-deps -- once per mount
  }, []);

  const { drag } = useDragResize(
    {
      getX: () => pos.x.get(),
      getY: () => pos.y.get(),
      getWidth: () => width,
      getHeight: () => 0,
      setPosition: (nx, ny) => void api.start({ x: nx, y: ny, immediate: true }),
      setSize: () => undefined,
    },
    onFocus,
    onMove,
  );

  return (
    <animated.div
      role="dialog"
      aria-label={title}
      className="pop-sheet absolute flex flex-col rounded-2xl"
      style={{
        x: pos.x,
        y: pos.y,
        zIndex: z,
        width,
        scale: pos.scale,
        opacity: pos.opacity,
      }}
      onPointerDown={onFocus}
    >
      <div
        className="flex cursor-grab touch-none select-none items-center justify-between py-1.5 pl-3.5 pr-1.5 active:cursor-grabbing"
        {...drag}
      >
        <span className="text-[13px] font-[620] text-text-primary">{title}</span>
        <Button variant="ghost" size="iconSm" aria-label={closeLabel} onClick={onClose}>
          <CloseIcon className="size-3.5" />
        </Button>
      </div>
      <div className="max-h-80 overflow-y-auto px-3.5 pt-0.5 pb-3.5">{children}</div>
    </animated.div>
  );
}

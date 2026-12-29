'use client';
// Low to Ultra on one thin line, with Regent's shades as the thumb. Water
// shoots along the line into the thumb and splashes: none at Low, harder with
// every level. The pointer is followed directly; the real range input under
// it serves the keyboard and screen readers. Look and motion: app/effort.css.
import { type CSSProperties, type PointerEvent, useRef } from 'react';
import { t } from '@/shared/i18n/t';
import { GlassShades } from '@/shared/ui/shades/GlassShades';
import type { Effort } from './effortStore';
import { EffortWater } from './EffortWater';
import { LAST, levelAt, LINE, placeOf, stepOf } from './levels';

/** The thumb's width in px, as in effort.css (`--thumb`). */
const THUMB = 38;

export function EffortSlider({ value, drag, onDrag, onPick }: {
  value: Effort;
  /** The thumb's place (0 to 1) while it is held, else null. */
  drag: number | null;
  onDrag: (place: number | null) => void;
  onPick: (level: Effort) => void;
}) {
  const s = t().effort;
  const held = drag !== null;
  const level = held ? levelAt(drag) : value;
  const place = drag ?? placeOf(value);
  const range = useRef<HTMLInputElement>(null);
  const thumb = useRef<HTMLSpanElement>(null);
  /** How far from the thumb's middle it was taken, so it doesn't jump. */
  const grip = useRef(0);

  const under = (event: PointerEvent<HTMLDivElement>): number => {
    const box = event.currentTarget.getBoundingClientRect();
    const at = (event.clientX - grip.current - box.left - THUMB / 2) / (box.width - THUMB);
    return Math.min(1, Math.max(0, at));
  };

  return (
    <div
      className="effort-slider"
      data-level={level}
      data-held={held || undefined}
      style={{ '--at': place } as CSSProperties}
      onPointerDown={(event) => {
        if (event.button !== 0) return;
        event.preventDefault();
        range.current?.focus({ preventScroll: true });
        event.currentTarget.setPointerCapture(event.pointerId);
        grip.current = 0;
        const off = (under(event) - place) * (event.currentTarget.clientWidth - THUMB);
        if (value !== 'default' && Math.abs(off) <= THUMB / 2) grip.current = off;
        onDrag(under(event));
      }}
      onPointerMove={(event) => {
        if (held) onDrag(under(event));
      }}
      onPointerUp={(event) => {
        if (!held) return;
        onDrag(null);
        onPick(levelAt(under(event)));
      }}
      onPointerCancel={() => onDrag(null)}
    >
      <span aria-hidden className="effort-line" />
      <EffortWater thumb={thumb} />
      {LINE.map((stop) => (
        <span
          aria-hidden
          key={stop}
          className="effort-stop"
          data-passed={(level !== 'default' && placeOf(stop) <= place) || undefined}
          data-on={stop === level || undefined}
          style={{ '--stop': placeOf(stop) } as CSSProperties}
        >
          {s.names[stop]}
        </span>
      ))}
      <input
        ref={range}
        type="range"
        className="effort-range"
        aria-label={s.label}
        aria-valuetext={s.names[level]}
        min={1}
        max={LAST}
        value={stepOf(level)}
        onChange={(event) => onPick(LINE[Number(event.target.value) - 1] ?? 'medium')}
        onKeyDown={(event) => {
          // Default is not on the line, so the first press lands on Medium.
          if (value !== 'default' || !/^(Arrow|Page)/.test(event.key)) return;
          event.preventDefault();
          onPick('medium');
        }}
      />
      <span ref={thumb} aria-hidden className="effort-thumb">
        <GlassShades px={1} float={false} sweep={level === 'xhigh' || level === 'max' ? 'fast' : level === 'ultra' ? 'idle' : 'none'} />
      </span>
    </div>
  );
}

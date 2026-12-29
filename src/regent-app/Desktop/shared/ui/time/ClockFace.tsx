'use client';
// A clock to set: hours on the inner ring, minutes on the outer one, so two
// clicks make a time. Dragging round the outer ring gives the minutes between.
// The field it belongs to can be typed into, so the keyboard needs one stop
// for each ring here, and the arrows.
import { type KeyboardEvent, type PointerEvent, useRef, useState } from 'react';
import { t } from '@/shared/i18n/t';
import { Segmented } from '@/shared/ui/Segmented';
import { angleOf, halfDays, hourAt, minuteAt, type Time, turnTo } from './clock';

const SIZE = 220;
const [HOURS, MINUTES] = [57, 91]; // how far out each ring lies
const BETWEEN = 74;
const TWELVE = Array.from({ length: 12 }, (_, i) => i);

type Ring = 'hour' | 'minute';

function Mark({ ring, at, label, text, on, stop, onKeys }: {
  ring: Ring;
  at: number;
  label: string;
  text: string;
  on: boolean;
  /** Tab stops here. */
  stop: boolean;
  onKeys: (e: KeyboardEvent) => void;
}) {
  const far = ring === 'hour' ? HOURS : MINUTES;
  const turn = (at * Math.PI) / 6;
  return (
    <button
      type="button"
      aria-label={label}
      aria-pressed={on}
      tabIndex={stop ? 0 : -1}
      data-ring={ring}
      onKeyDown={onKeys}
      className={`absolute grid size-7.5 -translate-1/2 cursor-pointer place-items-center rounded-full tabular-nums transition-colors duration-150 ${
        ring === 'hour' ? 'text-[13.5px] font-[560]' : 'text-[11.5px]'
      } ${on ? 'bg-accent-fill text-on-accent' : `hover:bg-hover ${ring === 'hour' ? 'text-text-primary' : 'text-text-secondary'}`}`}
      style={{ left: SIZE / 2 + far * Math.sin(turn), top: SIZE / 2 - far * Math.cos(turn) }}
    >
      {text}
    </button>
  );
}

function Hand({ far, turn, thin = false }: { far: number; turn: number; thin?: boolean }) {
  return (
    <span
      aria-hidden
      // The long one stops short of the hours, and goes on behind them.
      className={`clock-hand absolute bottom-1/2 left-1/2 origin-bottom rounded-full ${
        thin ? '-ml-px w-0.5 bg-[linear-gradient(to_top,var(--accent-fill)_41px,transparent_41px_73px,var(--accent-fill)_73px)]' : '-ml-[1.5px] w-0.75 bg-accent-fill'
      }`}
      style={{ height: far, rotate: `${turn}deg` }}
    />
  );
}

export function ClockFace({ time, onChange }: { time: Time; onChange: (time: Time) => void }) {
  const s = t().time;
  const face = useRef<HTMLDivElement>(null);
  const held = useRef<{ ring: Ring; x: number; y: number; moved: boolean } | undefined>(undefined);
  const [dragging, setDragging] = useState(false);
  const { hour, minute } = time;
  const halves = halfDays();
  const late = hour >= 12;

  // The hands keep counting, so none ever swings back over the whole face.
  const hands = useRef({ hour: 0, minute: 0 });
  hands.current = { hour: turnTo(hands.current.hour, (hour % 12) * 30), minute: turnTo(hands.current.minute, minute * 6) };

  const set = (ring: Ring, angle: number, every: 1 | 5) =>
    onChange(ring === 'hour' ? { hour: hourAt(angle, hour), minute } : { hour, minute: minuteAt(angle, every) });
  /** From the middle, in the face's own size: the sheet may still be springing open. */
  const place = (e: PointerEvent) => {
    const box = face.current!.getBoundingClientRect();
    const scale = SIZE / box.width;
    return [(e.clientX - box.left - box.width / 2) * scale, (e.clientY - box.top - box.height / 2) * scale] as const;
  };
  const onPointerDown = (e: PointerEvent) => {
    const [dx, dy] = place(e);
    const far = Math.hypot(dx, dy);
    if (e.button !== 0 || far > SIZE / 2 || far < 24) return;
    const ring = far < BETWEEN ? 'hour' : 'minute';
    held.current = { ring, x: e.clientX, y: e.clientY, moved: false };
    face.current!.setPointerCapture(e.pointerId);
    set(ring, angleOf(dx, dy), 5);
  };
  const onPointerMove = (e: PointerEvent) => {
    const now = held.current;
    if (now === undefined || (!now.moved && Math.hypot(e.clientX - now.x, e.clientY - now.y) < 5)) return;
    now.moved = true;
    setDragging(true);
    set(now.ring, angleOf(...place(e)), 1);
  };
  const letGo = () => {
    held.current = undefined;
    setDragging(false);
  };
  const keys = (ring: Ring) => (e: KeyboardEvent) => {
    const by = e.key === 'ArrowUp' || e.key === 'ArrowRight' ? 1 : e.key === 'ArrowDown' || e.key === 'ArrowLeft' ? -1 : 0;
    if (by === 0) return;
    e.preventDefault();
    if (ring === 'hour') onChange({ hour: (hour + by + 24) % 24, minute });
    else onChange({ hour, minute: (minute + by + 60) % 60 });
    requestAnimationFrame(() => face.current?.querySelector<HTMLElement>(`[data-ring=${ring}][tabindex="0"]`)?.focus());
  };
  const shown = (i: number) => (halves ? String(i === 0 ? 12 : i) : String(i + (late ? 12 : 0)));
  const nearest = Math.round(minute / 5) % 12;

  return (
    <div className="grid justify-items-center gap-3 p-3.5 select-none">
      <div
        ref={face}
        data-dragging={dragging || undefined}
        onPointerDown={onPointerDown}
        onPointerMove={onPointerMove}
        onPointerUp={letGo}
        onPointerCancel={letGo}
        className="clock-face relative touch-none rounded-full bg-well"
        style={{ width: SIZE, height: SIZE }}
      >
        <Hand far={MINUTES - 15} turn={hands.current.minute} thin />
        <Hand far={HOURS - 15} turn={hands.current.hour} />
        <span aria-hidden className="absolute top-1/2 left-1/2 size-2 -translate-1/2 rounded-full bg-accent-fill" />
        <div role="group" aria-label={s.minutes}>
          {TWELVE.map((i) => (
            <Mark
              key={i}
              ring="minute"
              at={i}
              text={String(i * 5).padStart(2, '0')}
              label={s.minute(i * 5)}
              on={minute === i * 5}
              stop={i === nearest}
              onKeys={keys('minute')}
            />
          ))}
        </div>
        <div role="group" aria-label={s.hours}>
          {TWELVE.map((i) => (
            <Mark
              key={i}
              ring="hour"
              at={i}
              text={shown(i)}
              label={s.hour(shown(i))}
              on={hour % 12 === i}
              stop={hour % 12 === i}
              onKeys={keys('hour')}
            />
          ))}
        </div>
      </div>
      <Segmented
        label={s.half}
        value={late ? 'late' : 'early'}
        onChange={(half) => onChange({ hour: (hour % 12) + (half === 'late' ? 12 : 0), minute })}
        options={[
          { id: 'early', label: halves ? 'AM' : '0-11' },
          { id: 'late', label: halves ? 'PM' : '12-23' },
        ]}
      />
    </div>
  );
}

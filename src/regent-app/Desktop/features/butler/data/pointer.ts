// Butler Point: hands a `point` line from the turn stream to the shell, which
// flies the pointer over the target (src-tauri/src/pointer.rs).
import { invoke } from '@tauri-apps/api/core';
import { emitTo } from '@tauri-apps/api/event';
import { isTauri } from '@/shared/infrastructure/rpc/client';

let pointerUp = false;
/** Notes stay up after the answer, until the next question. */
let notesUp = false;

/** Physical pixels on the virtual desktop. */
export interface PointLine {
  readonly x: number;
  readonly y: number;
  readonly label: string;
  /** The thing's size, when known: a mark is drawn round it. */
  readonly w?: number;
  readonly h?: number;
  /** "arrow" (the default), "circle", "box", "underline" or "trace". */
  readonly mark?: string;
  /** A line or an edge's two ends, physical pixels: what a trace follows. */
  readonly line?: readonly number[];
  /** Text over several lines: `[left, top, width, height]` of each. */
  readonly lines?: readonly (readonly number[])[];
  /** What the model asked to point at: the words it will likely say again. */
  readonly target?: string;
  /** Written beside it on the screen, and left there. */
  readonly note?: string;
  /** "slow" or "fast", when the owner chose that. */
  readonly speed?: string;
  /** A step they do themselves: the next comes once they've clicked it. */
  readonly wait?: boolean;
}

/** The `point` line is tool output off the wire — check it before flying anything. */
export function isPoint(value: unknown): value is PointLine {
  if (typeof value !== 'object' || value === null) return false;
  const p = value as Partial<PointLine>;
  const four = (l: unknown) => Array.isArray(l) && l.length === 4 && l.every(Number.isInteger);
  const optional = (v: unknown, ok: (v: unknown) => boolean) => v === undefined || ok(v);
  return (
    Number.isInteger(p.x) &&
    Number.isInteger(p.y) &&
    typeof p.label === 'string' &&
    optional(p.w, Number.isInteger) &&
    optional(p.h, Number.isInteger) &&
    optional(p.mark, (m) => typeof m === 'string') &&
    optional(p.line, four) &&
    optional(p.lines, (l) => Array.isArray(l) && l.length <= 8 && l.every(four)) &&
    optional(p.target, (t) => typeof t === 'string') &&
    optional(p.note, (n) => typeof n === 'string') &&
    optional(p.speed, (s) => typeof s === 'string') &&
    optional(p.wait, (w) => typeof w === 'boolean')
  );
}

/** Best effort: a pointer that can't be shown never breaks the call. `first`:
 * the first of this answer, so the last answer's notes go. */
export function showPointer({ x, y, label, w, h, mark, line, lines, note, speed }: PointLine, first: boolean): void {
  if (!isTauri()) return;
  pointerUp = true;
  notesUp = first ? !!note : notesUp || !!note;
  void invoke('show_pointer', { x, y, label, shape: { w, h, mark, line, lines, note, first, speed } }).catch(() => undefined);
}

/** A new question was heard: the last answer's notes have done their job. */
export function clearNotes(): void {
  if (!notesUp) return;
  notesUp = false;
  void emitTo('pointer', 'pointer-release', { now: true }).catch(() => undefined);
}

/** Butler has finished talking about it (or a new turn began): the arrow
 * lingers a moment, then fades. No-op when nothing is pointed at. */
export function releasePointer(): void {
  if (!pointerUp) return;
  pointerUp = false;
  void emitTo('pointer', 'pointer-release').catch(() => undefined);
}

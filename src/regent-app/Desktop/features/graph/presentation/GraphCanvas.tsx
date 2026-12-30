'use client';
// The canvas the memory graph is drawn on, and what the pointer and keyboard
// do to it: the wheel zooms where it points, a drag moves the page or a
// memory, a click opens one. All state between frames is in GraphStage.
import { useEffect, useImperativeHandle, useRef, type KeyboardEvent, type PointerEvent, type Ref } from 'react';
import type { ForceLayout, LayoutNode } from '@/features/graph/viewmodels/useForceLayout';
import { paper } from '@/shared/ui/dots/paper';
import type { Insets } from './camera';
import { GraphStage, type Lit } from './stage';

export interface GraphCanvasHandle {
  /** Point at a memory, as if the pointer were on it. */
  hover(id: string | undefined): void;
  zoom(factor: number): void;
  fit(): void;
  focus(): void;
}

interface Props {
  layout: ForceLayout;
  dark: boolean;
  still: boolean;
  selected?: string;
  /** What a search or a kind keeps bright; undefined for everything. */
  lit: Lit;
  inset: Insets;
  /** A memory was clicked, or empty space (undefined). */
  onSelect: (id: string | undefined) => void;
  label: string;
  ref?: Ref<GraphCanvasHandle>;
}

const CLICK_SLOP = 4; // px a press may wander and still be a click
const KEY_PAN = 64;
const PANS: Record<string, readonly [number, number]> = {
  ArrowLeft: [KEY_PAN, 0],
  ArrowRight: [-KEY_PAN, 0],
  ArrowUp: [0, KEY_PAN],
  ArrowDown: [0, -KEY_PAN],
};

export function GraphCanvas({ layout, dark, still, selected, lit, inset, onSelect, label, ref }: Props) {
  const canvas = useRef<HTMLCanvasElement>(null);
  const stage = useRef<GraphStage | null>(null);
  const drag = useRef<{ x: number; y: number; moved: number; node?: LayoutNode } | null>(null);

  useEffect(() => {
    const el = canvas.current!;
    const box = el.parentElement!;
    const made = new GraphStage(el, layout, still);
    stage.current = made;
    const size = new ResizeObserver(() => made.resize(box.clientWidth, box.clientHeight));
    size.observe(box);
    // Not passive: the wheel is the graph's, nothing else may scroll with it.
    const wheel = (e: WheelEvent) => {
      e.preventDefault();
      const step = Math.max(-60, Math.min(60, e.deltaY)) * (e.ctrlKey ? 0.012 : 0.0036);
      made.zoom(Math.exp(-step), e.offsetX, e.offsetY);
    };
    el.addEventListener('wheel', wheel, { passive: false });
    return () => {
      el.removeEventListener('wheel', wheel);
      size.disconnect();
      made.destroy();
      stage.current = null;
    };
  }, [layout, still]);

  useEffect(() => {
    const css = getComputedStyle(document.documentElement);
    const token = (name: string) => css.getPropertyValue(name).trim();
    stage.current?.setTheme({
      dark,
      page: token('--surface'),
      ink: token('--text-primary'),
      muted: token('--text-secondary'),
      accent: token('--accent'),
    });
  }, [layout, still, dark]);

  const { top, right, bottom, left } = inset;
  useEffect(() => {
    stage.current?.setInset({ top, right, bottom, left });
  }, [layout, still, top, right, bottom, left]);
  useEffect(() => {
    stage.current?.show(selected, lit);
  }, [layout, still, selected, lit]);
  useEffect(() => {
    if (selected !== undefined) stage.current?.focusOn(selected);
  }, [layout, still, selected]);

  useImperativeHandle(
    ref,
    () => ({
      hover: (id) => stage.current?.hover(id),
      zoom: (factor) => stage.current?.zoom(factor),
      fit: () => stage.current?.fit(),
      focus: () => canvas.current?.focus({ preventScroll: true }),
    }),
    [],
  );

  /** The map lies on the paper: pulling one pulls the other along. */
  const pan = (dx: number, dy: number) => {
    stage.current?.pan(dx, dy);
    paper.dots?.move(dx, dy);
  };
  const at = (e: PointerEvent): [number, number] => {
    const box = e.currentTarget.getBoundingClientRect();
    return [e.clientX - box.left, e.clientY - box.top];
  };
  const cursor = (value: string) => {
    canvas.current!.style.cursor = value;
  };

  const down = (e: PointerEvent) => {
    if (e.button !== 0) return;
    e.currentTarget.setPointerCapture(e.pointerId);
    const node = stage.current?.nodeAt(...at(e));
    drag.current = { x: e.clientX, y: e.clientY, moved: 0, node };
  };
  const move = (e: PointerEvent) => {
    const d = drag.current;
    if (d === null) {
      const node = stage.current?.nodeAt(...at(e));
      stage.current?.hover(node?.id);
      cursor(node === undefined ? 'grab' : 'pointer');
      return;
    }
    const dx = e.clientX - d.x;
    const dy = e.clientY - d.y;
    d.moved += Math.abs(dx) + Math.abs(dy);
    d.x = e.clientX;
    d.y = e.clientY;
    if (d.moved <= CLICK_SLOP) return;
    cursor('grabbing');
    if (d.node === undefined) pan(dx, dy);
    else stage.current?.drag(d.node, ...at(e));
  };
  const up = () => {
    const d = drag.current;
    drag.current = null;
    if (d === null) return;
    cursor(d.node === undefined ? 'grab' : 'pointer');
    if (d.node !== undefined) stage.current?.release(d.node);
    if (d.moved <= CLICK_SLOP) onSelect(d.node?.id);
  };

  const press = (e: KeyboardEvent) => {
    const { key } = e;
    if (e.ctrlKey || e.metaKey || e.altKey) return;
    if (key in PANS) pan(...PANS[key]);
    else if (key === '+' || key === '=') stage.current?.zoom(1.25);
    else if (key === '-') stage.current?.zoom(0.8);
    else if (key === '0') stage.current?.fit();
    else return;
    e.preventDefault();
  };

  // The `!`: the App's focus ring is unlayered CSS, which outranks utilities.
  return (
    <canvas
      ref={canvas}
      tabIndex={0}
      role="application"
      aria-label={label}
      className="absolute inset-0 size-full touch-none select-none focus-visible:-outline-offset-4!"
      onPointerDown={down}
      onPointerMove={move}
      onPointerUp={up}
      onPointerCancel={up}
      onPointerLeave={() => drag.current === null && stage.current?.hover(undefined)}
      onKeyDown={press}
    />
  );
}

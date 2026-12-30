'use client';
// A diagram on the paper: its dots on a canvas, its words over them. It grows
// and glides when its spec changes, and stands still where dots do. Loaded when
// the first diagram appears (see SpecDiagram and Butler's stage).
import { type CSSProperties, useEffect, useLayoutEffect, useMemo, useRef, useState } from 'react';
import { type Alive, alive } from '@/shared/diagram/alive';
import { type FlatSpec, printOf, sceneOf } from '@/shared/diagram/draw';
import { inSpace } from '@/shared/diagram/inSpace';
import type { Print } from '@/shared/diagram/print/press';
import type { PresentSpec } from '@/shared/diagram/presentSpec';
import { pieceSaid } from '@/shared/diagram/saying';
import { type Living, live } from '@/shared/diagram/space/live';
import { t } from '@/shared/i18n/t';
import { useAppearance } from '@/shared/state/appearance';

export interface DrawingProps {
  spec: PresentSpec;
  /** How many px it may lay itself out on; measured when missing. */
  room?: number;
  /** Enlarges the words of a figure that is shown small. */
  letters?: number;
  /** What Regent is saying: the piece he talks about is lit. */
  said?: string;
  /** How much larger its holder shows it. */
  zoom?: number;
  onReady?: () => void;
  onFail?: () => void;
}

/** The same object as long as it says the same: a reply is parsed again with every word. */
function useSame<T>(value: T): T {
  const last = useRef({ value, json: '' });
  const json = JSON.stringify(value);
  if (json !== last.current.json) last.current = { value, json };
  return last.current.value;
}

export default function Drawing(props: DrawingProps) {
  const spec = useSame(props.spec);
  const lively = useAppearance('dots') === 'lively';
  const still = !lively || matchMedia('(prefers-reduced-motion: reduce)').matches;
  const given = { ...props, still };
  return inSpace(spec) ? <InSpace key={spec.type} {...given} spec={spec} /> : <Flat key={spec.type} {...given} spec={spec as FlatSpec} />;
}

/** Tells its holder once the first picture is really on screen. */
function useShown(onReady: (() => void) | undefined): void {
  const tell = useRef(onReady);
  tell.current = onReady;
  useEffect(() => {
    let frame = requestAnimationFrame(() => (frame = requestAnimationFrame(() => tell.current?.())));
    return () => cancelAnimationFrame(frame);
  }, []);
}

/** On a stage it is too tall for, a drawing moves to what Regent talks about. */
function follow(el: HTMLElement, print: Print, piece: number | undefined): void {
  const stage = el.closest('.drawing-stage');
  const over = stage === null ? 0 : el.offsetHeight - (stage.clientHeight - 44);
  if (stage === null || over <= 1) return void (el.style.translate = '');
  if (piece === undefined) return;
  const [, top, , high] = print.box;
  const at = ((print.pieces[piece].middle[1] - top) / high) * el.offsetHeight;
  el.style.translate = `0 ${Math.min(0, Math.max(-over, stage.clientHeight / 2 - at))}px`;
}

type Held<S> = Omit<DrawingProps, 'spec'> & { spec: S; still: boolean };

function Flat({ spec, room, letters, said = '', zoom = 1, still, onReady, onFail }: Held<FlatSpec>) {
  const [box, canvas, words] = [useRef<HTMLDivElement>(null), useRef<HTMLCanvasElement>(null), useRef<SVGSVGElement>(null)];
  const [wide, setWide] = useState(room ?? 760);
  // In steps, so a window that is being resized doesn't lay it out at every px.
  useLayoutEffect(() => {
    const around = box.current?.parentElement;
    if (room !== undefined || !around) return undefined;
    const seen = new ResizeObserver(() => setWide(Math.max(320, Math.min(1100, Math.round(around.clientWidth / 80) * 80))));
    seen.observe(around);
    return () => seen.disconnect();
  }, [room]);
  const print = useMemo((): Print | null => {
    try {
      const made = printOf(spec, room ?? wide, letters);
      return made.pieces.length > 0 && Number.isFinite(made.box[2] + made.box[3]) ? made : null;
    } catch (why) {
      console.warn('[diagram] could not be drawn', why);
      return null;
    }
  }, [spec, room, wide, letters]);

  const it = useRef<Alive | undefined>(undefined);
  const drawn = useRef<Print | null>(null);
  const failed = print === null;
  useLayoutEffect(() => {
    if (failed) return undefined;
    const now = alive(canvas.current!, words.current!, print!, still);
    [it.current, drawn.current] = [now, print];
    return () => { now.stop(); it.current = undefined; };
    // eslint-disable-next-line react-hooks/exhaustive-deps -- a changed print is an update, below
  }, [still, failed]);
  useLayoutEffect(() => {
    if (print !== null && drawn.current !== print) it.current?.update(print);
    drawn.current = print;
  }, [print]);
  useEffect(() => {
    const piece = print !== null && said !== '' ? pieceSaid(print, said) : undefined;
    it.current?.light(piece);
    if (print !== null && box.current !== null) follow(box.current, print, piece);
  }, [said, print, still]);
  useEffect(() => it.current?.zoom(zoom), [zoom]);
  useShown(onReady);
  useEffect(() => { if (failed) onFail?.(); }, [failed, onFail]);
  if (failed) return null;
  const [, , w, h] = print.box;
  return (
    <div ref={box} className="drawing" data-drawing style={{ '--w': w, '--h': h } as CSSProperties}>
      <canvas ref={canvas} aria-hidden />
      <svg ref={words} role="img" aria-label={`${spec.title}: ${print.pieces.flatMap((p) => p.texts.map((t) => t.text)).join(', ')}`} />
    </div>
  );
}

function InSpace({ spec, zoom = 1, still, onReady, onFail }: Held<Extract<PresentSpec, Parameters<typeof sceneOf>[0]>>) {
  const canvas = useRef<HTMLCanvasElement>(null);
  const it = useRef<Living | undefined>(undefined);
  const scene = useMemo(() => {
    try {
      return sceneOf(spec);
    } catch (why) {
      console.warn('[diagram] could not be built', why);
      return null;
    }
  }, [spec]);
  const drawn = useRef(scene);
  const failed = scene === null;
  useLayoutEffect(() => {
    if (failed) return undefined;
    const now = live(canvas.current!, scene!, still);
    [it.current, drawn.current] = [now, scene];
    return () => { now.stop(); it.current = undefined; };
    // eslint-disable-next-line react-hooks/exhaustive-deps -- a changed scene is an update, below
  }, [still, failed]);
  useLayoutEffect(() => {
    if (scene !== null && drawn.current !== scene) it.current?.update(scene);
    drawn.current = scene;
  }, [scene]);
  useEffect(() => it.current?.zoom(zoom), [zoom]);
  useShown(onReady);
  useEffect(() => { if (failed) onFail?.(); }, [failed, onFail]);
  if (failed) return null;
  const formula = 'formula' in spec ? spec.formula : [];
  return (
    <div className="drawing-3d" data-drawing>
      <canvas ref={canvas} data-solid tabIndex={0} role="img" aria-label={t().chat.markdown.turnDiagram(`${spec.title}: ${scene.words.map((w) => w.text).join(', ')}`)} />
      {formula.length > 0 && <p>{formula.map((line) => <span key={line}>{line}</span>)}</p>}
    </div>
  );
}

'use client';
// Regent anywhere's pill, beside the cursor in the overlay. Regent's shades
// float on top of a dark capsule that names the state (or holds your
// question), shows bars while the mic is open, and ends in a white stop
// button. What Regent says, asks or needs goes in a bubble below; the
// answer's figure or diagram in a card beyond that. Drag it anywhere out of
// the way; later answers open where you left it, until Regent restarts.
import { liveWords } from '@/features/butler/data/speechClient';
import { useLiveModel } from '@/features/butler/viewmodels/useLiveModel';
import { useCallback, useEffect, useLayoutEffect, useReducer, useRef, useState } from 'react';
import { t } from '@/shared/i18n/t';
import { GlassShades } from '@/shared/ui/shades/GlassShades';
import { SHADES_H } from '@/shared/ui/shades/shades';
import { reportHit } from '@/features/companion/data/hit';
import { anchorBeside, clearOf, clickArea } from '@/features/companion/domain/anchor';
import { type Body, pillView } from '@/features/companion/domain/pillView';
import { type CameraNotice, CompanionCamera } from './CompanionCamera';
import { AskCard } from '@/features/companion/presentation/AskCard';
import { CARD_WIDTH, cardWidth, CompanionCard } from '@/features/companion/presentation/CompanionCard';
import { CompanionMedia } from '@/features/companion/presentation/CompanionMedia';
import { dropKeep, useCallKeep } from '@/features/butler/data/callKeep';
import { JobBubble } from '@/features/companion/presentation/JobBubble';
import { KeepBubble } from '@/features/companion/presentation/KeepBubble';
import { Bars, Choice, GLASS, StopButton, TypeBox } from '@/features/companion/presentation/PillParts';
import { SpokenWords } from '@/features/companion/presentation/SpokenWords';
import { useCompanion } from '@/features/companion/viewmodels/useCompanion';
import { useSpot } from '@/features/pointer/viewmodels/useSpot';
import type { QuestionnaireAnswer } from '@/shared/kernel/questionnaire';
import { useDragResize } from '@/features/butler/presentation/useDragResize';

const WIDTH = 396;
const GAP = 18;
const EDGE = 8;
/** One pixel of the shades: small, so they sit quietly on the pill. */
const SHADES_PX = 3;
/** Room above the pill for the shades: their height, less the 3px they rest
 * on the pill's edge, plus their float. */
const PERCH = SHADES_H * SHADES_PX - 3 + 4;
/** The shades, the pill and a bubble, for placing the stack beside the pointer. */
const STACK_HEIGHT = PERCH + 36 + 8 + 94;
/** The memory question under it. */
const KEEP_HEIGHT = 132;

function Below({ body, onAnswer, onReply }: {
  body: Body;
  onAnswer: (allowed: boolean) => void;
  onReply: (answer: QuestionnaireAnswer) => void;
}) {
  const s = t().butler.companion;
  const words = (() => {
    switch (body.kind) {
      case 'ask':
        return <AskCard questionnaire={body.questionnaire} onAnswer={onReply} />;
      case 'consent':
        return (
          <>
            <p>{s.consent}</p>
            <Choice yes={s.allow} no={s.notNow} onAnswer={onAnswer} />
          </>
        );
      case 'caption':
        return <SpokenWords text={body.text} />;
      case 'error':
        return <p>{body.text}</p>;
      case 'hint':
        return <p className="text-white/70">{s.seeing}</p>;
      case 'type':
      case 'none':
        return null;
    }
  })();
  if (words === null) return null;
  return (
    <div
      className={`max-h-[45vh] w-fit max-w-full overflow-y-auto rounded-[18px] px-3.5 py-2 text-[13px] leading-[1.45] font-medium motion-safe:animate-[fadeIn_150ms_var(--ease-pop)] ${GLASS}`}
    >
      {words}
    </div>
  );
}

export function CompanionPill() {
  const s = t().butler.companion;
  const model = useLiveModel();
  const { phase, at, caption, heard, error, level, spec, media, question, jobs, close, typeQuestion, submit, answer, reply, answerJob, hideMedia } = useCompanion();
  const { spot, forget } = useSpot();
  const keep = useCallKeep();
  useEffect(() => { if (phase === 'idle') dropKeep(); }, [phase]); // it still waits in the chat
  const stackRef = useRef<HTMLDivElement>(null);
  const [pos, setPos] = useState<{ x: number; y: number } | null>(null);
  const [deviceNotice, setDeviceNotice] = useState<CameraNotice>();
  const [dragging, setDragging] = useState(false);
  // Which picture, video or model fills the screen; the next one opens small.
  const [fullId, setFullId] = useState<string | null>(null);
  if (!media && fullId !== null) setFullId(null); // closed while full: the same one asked for again opens small too
  const full = !question && media !== null && media.id === fullId;
  // The card's own height: a wide video leaves room a tall drawing doesn't.
  const [card, setCard] = useState(0);
  const measure = useCallback((el: HTMLElement | null) => {
    if (!el) return;
    const seen = new ResizeObserver(() => setCard(el.offsetHeight));
    seen.observe(el);
    return () => {
      seen.disconnect();
      setCard(0);
    };
  }, []);
  // The answer's bubble grows on its own, without a render: this asks for one,
  // so the part that takes clicks grows with it.
  const [, grew] = useReducer((n: number) => n + 1, 0);
  const holdStack = useCallback((el: HTMLDivElement | null) => {
    stackRef.current = el;
    if (!el) return;
    const seen = new ResizeObserver(grew);
    seen.observe(el);
    return () => {
      seen.disconnect();
      stackRef.current = null;
    };
  }, []);
  const box = () => stackRef.current?.getBoundingClientRect() ?? new DOMRect();
  const { drag } = useDragResize(
    {
      getX: () => box().x,
      getY: () => box().y,
      getWidth: () => box().width,
      getHeight: () => box().height,
      setPosition: (x, y) => setPos({ x, y }),
      setSize: () => undefined,
    },
    () => {
      setDragging(true);
      forget(); // wherever they put it now is where they want it
    },
    () => setDragging(false),
  );
  // Measured every render (reportHit skips repeats).
  useLayoutEffect(() => {
    const r = stackRef.current?.getBoundingClientRect();
    const stack = r ? { x: r.x, y: r.y, width: r.width, height: r.height } : null;
    reportHit(clickArea(stack, dragging || full, { width: window.innerWidth, height: window.innerHeight }));
  });
  if (phase === 'idle' && error === null) return null;
  const view = { width: window.innerWidth, height: window.innerHeight };
  const stack = { width: card ? (media || !spec ? CARD_WIDTH : cardWidth(spec)) : WIDTH, height: STACK_HEIGHT + (keep ? KEEP_HEIGHT : 0) + (card && card + 8) };
  // Where it was dragged, kept on screen as the widget grows.
  const home = pos
    ? {
        left: Math.max(EDGE, Math.min(pos.x, view.width - stack.width - EDGE)),
        top: Math.max(EDGE, Math.min(pos.y, view.height - stack.height - EDGE)),
      }
    : anchorBeside(at, view, stack, GAP);
  const placed = spot && !full ? clearOf(home, stack, spot, view) : home;
  const { label, heard: asked, live, body } = pillView({ phase, caption, heard, error, question });
  const typing = body.kind === 'type';
  return (
    <div
      ref={holdStack}
      className={`pointer-events-auto fixed flex touch-none select-none flex-col items-start gap-2 ${
        dragging ? 'cursor-grabbing' : 'cursor-grab motion-safe:transition-[left,top] motion-safe:duration-200'
      }`}
      style={placed}
      onTransitionEnd={grew}
      {...drag}
    >
      {/* All on one left edge, so the pill stays put as its answer grows. */}
      <div className="flex flex-col items-start gap-2" style={{ paddingTop: PERCH, maxWidth: WIDTH }}>
        <div
          className={`relative flex h-9 max-w-full items-center gap-2.5 rounded-full pr-1 pl-4 text-[13px] font-semibold motion-safe:animate-[fadeIn_150ms_var(--ease-pop)] ${GLASS}`}
          style={typing ? { width: WIDTH - 20 } : undefined}
        >
          <GlassShades
            px={SHADES_PX}
            // Once as the pill opens and as the answer starts; fast while thinking.
            sweep={phase === 'thinking' ? 'fast' : 'once'}
            replay={phase === 'speaking'}
            className="pointer-events-none absolute bottom-[calc(100%-3px)] left-1/2 -translate-x-1/2"
          />
          {typing ? <TypeBox hint={s.typeHint} onSubmit={submit} /> : <span className="min-w-0 truncate">{asked ?? s[label]}</span>}
          {model && !typing && <span className="shrink-0 text-[11px]" title={model}>{liveWords(model)}</span>}
          {live && <Bars level={level} />}
          {!typing && !question && phase !== 'idle' && phase !== 'consent' && (
            <button type="button" aria-label={s.typeQuestion} title={`${s.typeQuestion} (Ctrl + Alt + Space)`}
              className="shrink-0 rounded-full bg-white/10 px-2 py-1 text-xs hover:bg-white/20"
              onPointerDown={(event) => event.stopPropagation()} onClick={typeQuestion}>{s.type}</button>
          )}
          {phase !== 'idle' && phase !== 'consent' && <CompanionCamera onNotice={setDeviceNotice} />}
          <StopButton title={s.close} onClick={close} />
        </div>
        {question && error && <p role="alert" className="rounded-lg bg-red-950 px-2 py-1 text-xs text-white">{error}</p>}
        {deviceNotice && !question && (
          <p role="status" className={`rounded-xl px-3 py-2 text-xs ${GLASS}`}>
            {deviceNotice.text} {deviceNotice.id === 'on' ? '' : s.changeDevices}
          </p>
        )}
        <Below body={body} onAnswer={answer} onReply={reply} />
        {!question && phase !== 'consent' && jobs.slice(0, 2).map((job) => <JobBubble key={job.id} job={job} onAnswer={answerJob} />)}
        {keep && !question && <KeepBubble key={keep.id} save={keep} />}
      </div>
      {/* One card at a time: what it was asked to show wins over a drawing. */}
      {!question && (media || spec) && (
        <div ref={measure}>
          {media ? (
            <CompanionMedia key={media.id} item={media} full={full} onFull={(on) => setFullId(on ? media.id : null)} onClose={hideMedia} />
          ) : (
            spec && <CompanionCard spec={spec} />
          )}
        </div>
      )}
    </div>
  );
}

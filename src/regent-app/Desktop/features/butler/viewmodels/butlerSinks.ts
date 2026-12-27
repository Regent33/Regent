// The CallSinks the VAD loop drives: caption/reply/error updates, the
// visual-first gate, and turn-end diagram recovery. The phase handler (turn
// archiving + stage routing) lives in butlerPhase.ts.
import type { Dispatch, SetStateAction } from 'react';
import type { ButlerState } from '@/features/butler/domain/phase';
import {
  createVisualReadyGate,
  expectsVisualExplanation,
  fallbackPresentSpec,
  type VisualReadyGate,
} from '@/features/butler/domain/visualReady';
import { isConversationalTurn } from '@/features/butler/domain/smallTalk';
import { nextPresentation } from '@/features/butler/domain/presentation';
import { isExitButlerCommand } from '@/features/butler/domain/exitIntent';
import type { CallSinks } from '@/features/butler/data/callTypes';
import type { Questionnaire } from '@/shared/kernel/questionnaire';
import { recoverDiagramArtifact } from '@/features/butler/data/diagramArtifact';
import { hasPlaceCandidate } from '@/features/butler/domain/placeWords';
import { extractPresentSpec, stripPresentTail } from '@/shared/diagram/presentSpec';
import { makeSetPhase } from '@/features/butler/viewmodels/butlerPhase';
import { callDiagram, diagramIn } from '@/features/butler/viewmodels/callDiagram';
import { callMap } from '@/features/butler/viewmodels/callMap';

/** Structural ref type — works with both React 18 and 19 useRef typings. */
export type Ref<T> = { current: T };

export type PresentSpec = NonNullable<ReturnType<typeof extractPresentSpec>['spec']>;

export interface SinkDeps {
  isCancelled: () => boolean;
  setState: Dispatch<SetStateAction<ButlerState>>;
  markDiagramReady: () => void;
  analyser: AnalyserNode;
  playAnalyser: AnalyserNode;
  analyserRef: Ref<AnalyserNode | null>;
  heardRef: Ref<string>;
  fullReplyRef: Ref<string>;
  prevPhaseRef: Ref<string>;
  specShownRef: Ref<boolean>;
  visualGateRef: Ref<VisualReadyGate | null>;
  visualDecisionRef: Ref<boolean>;
  visualExpectedRef: Ref<boolean>;
  /** Is the globe/map currently centre-stage? While it is, a follow-up may
   *  name a new place without repeating an explicit cue ("what about Tokyo"). */
  mapOpenRef: Ref<boolean>;
  /** Leave Butler mode — "exit butler mode" said aloud should actually work,
   *  since reaching for the mouse defeats a hands-free surface. */
  onExit: () => void;
}

export function createButlerSinks(deps: SinkDeps): CallSinks {
  const {
    isCancelled,
    setState,
    markDiagramReady,
    heardRef,
    fullReplyRef,
    specShownRef,
    visualGateRef,
    visualDecisionRef,
    visualExpectedRef,
    mapOpenRef,
    onExit,
  } = deps;

  // STRICT (explicit cue only) — this decides whether a place ask OWNS the
  // stage, so it must never fire on an explainer. The loose follow-up form is
  // for moving an already-open map and nothing else: it accepts any short noun
  // ("show me photosynthesis"), and as a stage-owner that left neither the map
  // nor the diagram.
  const placeOwnsStage = () => hasPlaceCandidate(heardRef.current);

  // This turn put a picture, video or model on screen: it is the answer, so
  // no diagram is made up for the turn and its end leaves the stage alone.
  const mediaShown = { current: false };

  const openMap = callMap({ setState, isCancelled, open: mapOpenRef });
  const showDiagram = callDiagram({
    setState,
    shown: specShownRef,
    // Never on a turn that was only pleasantries: a model volunteers a diagram
    // for anything ("You're welcome" -> "Glad that helped").
    mayShow: () => !isCancelled() && !placeOwnsStage() && !isConversationalTurn(heardRef.current),
    onItsOwn: () => !mediaShown.current,
  });

  return {
    setPhase: makeSetPhase(deps, mediaShown),
    // On screen the moment it is found, before the words about it. A map or
    // diagram this turn drew keeps the middle; the card goes beside it.
    setMedia: (...items) => {
      if (isCancelled()) return;
      mediaShown.current = true;
      const beside = placeOwnsStage() || specShownRef.current;
      setState((s) => ({
        ...s,
        content: items,
        presentation: beside ? s.presentation : nextPresentation(s.presentation, { type: 'content' }),
      }));
    },
    liveCaption: (heard, reply, complete) => {
      if (isCancelled()) return;
      // A turn begins: nothing of it is on the page yet.
      if (!heard && !reply && !complete) {
        specShownRef.current = false;
        mediaShown.current = false;
      }
      const moved = complete && !specShownRef.current && !mediaShown.current && !mapOpenRef.current;
      setState(s => ({
        ...s, heard, reply, question: complete ? null : s.question,
        // It put nothing there: what an earlier answer showed is over.
        presentation: moved ? nextPresentation(s.presentation, { type: 'voice' }) : s.presentation,
        log: complete ? [
          ...s.log,
          ...(heard ? [{ who: 'you' as const, text: heard }] : []),
          ...(reply ? [{ who: 'regent' as const, text: reply }] : []),
        ] : s.log,
      }));
    },
    liveAsked: (heard) => {
      heardRef.current = heard;
      openMap(heard);
    },
    setDrawn: (reply) => {
      const { spec } = extractPresentSpec(reply);
      if (spec) showDiagram(spec);
    },
    // Nothing to render: the filler is audio the caller hears, and showing it
    // as text would put "let me check" on screen as if it were the answer.
    // It exists on the wire purely so the echo veto knows those words are his.
    setFiller: () => undefined,
    // The caption: what Regent has said aloud so far, each sentence just after
    // its voice (owner, 2026-10-20: "the voice comes first then the text").
    // Drops a partial or complete spec block (no JSON flash).
    setSpoken: (said) => {
      if (!isCancelled()) setState((s) => ({ ...s, reply: stripPresentTail(said) }));
    },
    setHeard: (heard) => {
      if (isCancelled()) return;
      // "Exit butler mode" said aloud leaves Butler mode. Handled before any
      // turn bookkeeping: the surface is going away, so raising a diagram or
      // geocoding a place for it would be wasted work (and unmounting cancels
      // the in-flight turn anyway).
      if (isExitButlerCommand(heard)) {
        onExit();
        return;
      }
      heardRef.current = heard;
      specShownRef.current = false; // new turn — allow the next spec to raise
      mediaShown.current = false;
      visualGateRef.current?.release();
      visualExpectedRef.current = expectsVisualExplanation(heard);
      visualGateRef.current = visualExpectedRef.current ? createVisualReadyGate() : null;
      visualDecisionRef.current = false;
      // Speaking answers the card: the voice server interrupts the paused turn
      // to carry this utterance, so the question it was waiting on is gone.
      // Leaving the card up would offer taps that resolve nothing.
      setState((s) => ({
        ...s,
        heard,
        question: null,
        log: [...s.log, { who: 'you', text: heard }],
      }));
      // No placeholder diagram while thinking: a generic scaffold titled
      // with the raw request reads as a wrong finished answer. The stage
      // stays on voice until a REAL diagram is ready — the model's own spec
      // (setReply) or the reply-content fallback at turn end (finalizeVisual).
      openMap(heard);
    },
    setReply: (reply) => {
      if (isCancelled()) return;
      fullReplyRef.current = reply;
      const placeAsked = placeOwnsStage();
      const spec = diagramIn(reply);
      // Its first letters: too early to say whether, or what, there is to draw.
      if (spec === undefined) return;
      // The server emits `reply` immediately before the corresponding audio
      // sentence. Therefore the first reply is the hard decision point: a
      // leading spec keeps/creates the gate until Mermaid is visible; no
      // spec (or a map-owned turn) releases it before normal speech.
      const firstDecision = !visualDecisionRef.current;
      if (firstDecision) {
        visualDecisionRef.current = true;
        if (spec && !placeAsked && !isConversationalTurn(heardRef.current)) {
          visualGateRef.current ??= createVisualReadyGate();
        } else {
          // No leading spec in the first reply. Don't stall the voice on the
          // gate's full timeout waiting for a diagram that isn't streaming —
          // release now so speech starts on time. A real diagram still comes:
          // the reply-content fallback raises one at turn end (finalizeVisual),
          // and a spec in a later chunk still shows via showDiagram below.
          markDiagramReady();
        }
      }
      // The caption is setSpoken's: the words show as they are said.
      // The diagram goes up with its first whole piece and grows with every
      // reply, so it is there long before the voice has said it all.
      // Whether this turn deserves one at all is showDiagram's to say.
      if (spec) showDiagram(spec);
    },
    setError: (error) => {
      if (!isCancelled()) setState((s) => ({ ...s, error }));
    },
    setQuestion: (question: Questionnaire | null) => {
      if (!isCancelled()) setState((s) => ({ ...s, question }));
    },
    waitForVisual: () => visualGateRef.current?.wait() ?? Promise.resolve(),
    finalizeVisual: async () => {
      const placeAsked = placeOwnsStage();
      if (placeAsked || (mediaShown.current && !specShownRef.current)) {
        markDiagramReady();
        return;
      }
      if (specShownRef.current) return;

      let spec = extractPresentSpec(fullReplyRef.current).spec;
      // An artifact the model wrote is its own decision to draw; the
      // synthesized fallback is not, so `fallbackPresentSpec` additionally
      // requires the REQUEST to have asked for an explanation — otherwise
      // every two-sentence reply came back as its sentences in boxes.
      const answerCouldCarryOne = !isConversationalTurn(heardRef.current);
      if (!spec && answerCouldCarryOne) {
        spec = await recoverDiagramArtifact(fullReplyRef.current);
      }
      if (!spec && answerCouldCarryOne) {
        spec = fallbackPresentSpec(heardRef.current, stripPresentTail(fullReplyRef.current));
      }
      if (spec) {
        showDiagram(spec);
        return;
      }
      markDiagramReady();
      // No diagram this turn — the weak model emitted a tool call, plain
      // reasoning, or an empty reply. If a PRIOR turn's diagram is still on
      // the stage, yield it back to voice so a bare turn doesn't leave a
      // stale, unrelated diagram sitting there.
      if (!isCancelled()) {
        setState((s) =>
          s.presentation.kind === 'diagram'
            ? { ...s, presentation: nextPresentation(s.presentation, { type: 'voice' }) }
            : s,
        );
      }
    },
  };
}

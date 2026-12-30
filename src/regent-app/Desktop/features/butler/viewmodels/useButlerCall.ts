'use client';
// Butler call lifecycle: ensure the voice server, open the mic (echo
// cancellation ON — barge-in depends on it), wire the VAD loop, and expose
// phase/captions plus the analyser the voice mark visualizes.
//
// The AudioContext is created SYNCHRONOUSLY at mount — inside the opening
// click's transient-activation window — because WebView2 hands back a
// permanently-suspended context when creation happens after long awaits
// (server probe + mic prompt), and a suspended graph = dead VAD + frozen
// visualizer with no error anywhere ("stuck on Listening"). If it still
// reports suspended after setup, that state is SHOWN and any click/key
// resumes it.
//
// Split across: butlerSinks.ts / butlerPhase.ts (the CallSinks the loop
// drives), openButlerCall.ts (call-open) and data/butlerSetup.ts +
// data/captureWatchdog.ts (plumbing).
import { useCallback, useEffect, useRef, useState } from 'react';
import { watchDeadInput } from '@/shared/infrastructure/deadInput';
import { silentMicMessage } from '@/shared/infrastructure/mediaAccess';
import { t } from '@/shared/i18n/t';
import { type ButlerState, initialButlerState } from '@/features/butler/domain/phase';
import { nextPresentation } from '@/features/butler/domain/presentation';
import { type VisualReadyGate } from '@/features/butler/domain/visualReady';
import { forgetCallToken, liveModel } from '../data/speechClient';
import { startCallLoop } from '@/features/butler/data/callLoop';
import { jobAway, watchJobs } from '@/features/butler/data/callJobs';
import { useButlerMic } from './useButlerMic';
import { createCallAudio } from '@/features/butler/data/callAudio';
import { setCameraDeviceId } from '@/shared/infrastructure/camera';
import { type CameraView, useCameraControl } from '@/features/butler/viewmodels/useCameraControl';
import { openButlerCall, type SessionStart } from '@/features/butler/viewmodels/openButlerCall';
import { resumeCallAudio, startWarmPoll } from '@/features/butler/data/butlerSetup';
import { startCaptureWatchdog } from '@/features/butler/data/captureWatchdog';
import { createButlerSinks } from '@/features/butler/viewmodels/butlerSinks';
import { sendQuestionAnswer } from '@/features/butler/data/callAnswer';
import type { QuestionnaireAnswer } from '@/shared/kernel/questionnaire';

export interface ButlerCall {
  readonly state: ButlerState;
  readonly analyserRef: React.RefObject<AnalyserNode | null>;
  /** Dismiss whatever backdrop holds the stage (globe or diagram) → voice. */
  readonly dismissStage: () => void;
  /** Called by the diagram after its first visible frame. */
  readonly markDiagramReady: () => void;
  readonly micMuted: boolean;
  readonly everywhereActive: boolean;
  readonly toggleMic: () => void;
  /** Butler's camera: off / on / only sending black. */
  readonly camera: CameraView;
  readonly toggleCamera: () => void;
  readonly pickCamera: (deviceId: string) => void;
  readonly submitText: (text: string) => void;
  /** Answer the open question card. Tapping is a convenience — the caller can
   *  always just say it, which the mic path carries as the next turn. */
  readonly answerQuestion: (answer: QuestionnaireAnswer) => void;
}

export function useButlerCall(options: { onExit?: () => void } = {}): ButlerCall {
  const [state, setState] = useState<ButlerState>(initialButlerState);
  // Held in a ref, never in the effect's deps: a caller passing an inline
  // arrow would otherwise change identity every render and tear down and
  // rebuild the entire audio graph (mic, contexts, VAD loop) each time.
  const onExitRef = useRef(options.onExit);
  onExitRef.current = options.onExit;
  const { loopRef, audioTrackRef, setQuietRef, micMuted, toggleMic, everywhereActive, syncMic } = useButlerMic();
  const { camera, attach: attachCamera, toggle: toggleCamera } = useCameraControl();
  const [captureGeneration, setCaptureGeneration] = useState(0);
  const analyserRef = useRef<AnalyserNode | null>(null);
  const sessionStartRef = useRef<SessionStart | null>(null);
  useEffect(() => () => {
    sessionStartRef.current = null;
    forgetCallToken();
  }, []);
  // The RAW reply (```present block intact) — turn-end parses the spec from it.
  const fullReplyRef = useRef('');
  // Latest transcript + prior phase, read by the async place resolver (which
  // runs after the sync archive and can't reach the reducer's `s`).
  const heardRef = useRef('');
  const prevPhaseRef = useRef('connecting');
  // Once a turn's diagram spec has been raised (mid-stream), don't re-raise it.
  const specShownRef = useRef(false);
  // The first audio chunk waits here for visual-first explanation turns. The
  // gate is released by the diagram's visible frame, or by the first reply
  // proving there is no leading diagram.
  const visualGateRef = useRef<VisualReadyGate | null>(null);
  const visualDecisionRef = useRef(false);
  const visualExpectedRef = useRef(false);
  // Mirrors "the map holds the stage" for the sinks, which run outside React
  // and need it synchronously. While it is up, a follow-up can name a new
  // place without repeating an explicit cue ("what about Tokyo").
  const mapOpenRef = useRef(false);
  mapOpenRef.current = state.presentation.kind === 'map';

  const markDiagramReady = useCallback(() => {
    visualGateRef.current?.release();
    visualGateRef.current = null;
  }, []);

  useEffect(() => {
    let cancelled = false;
    const isCancelled = () => cancelled;
    const cleanups: Array<() => void> = [];

    // Synchronous — see module comment. Everything async comes after.
    const ctx = new AudioContext();
    cleanups.push(() => void ctx.close());
    // Regent's voice renders through its OWN capture-free context: rendering
    // through the mic context (a communications session — echo-cancelled
    // capture) put TTS and, via driver voice-call DSP, other apps' audio onto
    // the phone-call path: muffled voice, ducked music (see callLoop).
    const playCtx = new AudioContext();
    cleanups.push(() => void playCtx.close());

    const unstick = () => {
      void playCtx.resume();
      void ctx.resume().then(() => {
        if (!cancelled && ctx.state === 'running' && playCtx.state === 'running') {
          setState((s) => (s.error === t().butler.audioStuck ? { ...s, error: null } : s));
        }
      });
    };
    window.addEventListener('pointerdown', unstick);
    window.addEventListener('keydown', unstick);
    cleanups.push(() => {
      window.removeEventListener('pointerdown', unstick);
      window.removeEventListener('keydown', unstick);
    });

    void (async () => {
      const opened = await openButlerCall(sessionStartRef, isCancelled);
      if (!opened.ok) {
        const message = opened.message;
        if (message !== null) setState((s) => ({ ...s, error: message }));
        return;
      }
      if (!liveModel()) cleanups.push(startWarmPoll(isCancelled, setState));
      // Microphone only: a camera left on joins by itself (useCameraControl), so
      // the call never waits for it.
      const stream = opened.stream;
      cleanups.push(() => {
        for (const track of stream.getTracks()) track.stop();
      });
      audioTrackRef.current = stream.getAudioTracks()[0] ?? null;
      // An open mic that sends nothing used to leave Butler "listening" forever.
      cleanups.push(
        watchDeadInput(stream, (label) => setState((s) => ({ ...s, error: silentMicMessage(label) }))),
      );
      syncMic();
      // The camera button: feeds the agent's camera_capture tool while it is on.
      cleanups.push(attachCamera(stream));

      await resumeCallAudio(ctx, playCtx);
      if (cancelled) return;
      const audio = createCallAudio(ctx, playCtx, stream);
      const { analyser, playAnalyser } = audio;
      analyserRef.current = analyser;

      const sinks = createButlerSinks({
        isCancelled,
        setState,
        markDiagramReady,
        analyser,
        playAnalyser,
        analyserRef,
        heardRef,
        fullReplyRef,
        prevPhaseRef,
        specShownRef,
        visualGateRef,
        visualDecisionRef,
        visualExpectedRef,
        mapOpenRef,
        onExit: () => onExitRef.current?.(),
      });
      const loop = startCallLoop(ctx, audio.source, analyser, audio.playback, sinks);
      loopRef.current = loop;
      // His own question first; a job's comes up on the same card.
      cleanups.push(watchJobs({ open: () => !cancelled, tell: loop.tell, away: jobAway, onJobs: (jobs) => {
        const asks = jobs.find((job) => job.question)?.question;
        if (asks) setState((s) => (s.question ? s : { ...s, question: asks }));
      } }));
      setQuietRef.current = audio.setQuiet;
      syncMic();
      cleanups.push(
        startCaptureWatchdog({
          ctx,
          isCancelled,
          lastAudioFrameAt: loop.lastAudioFrameAt,
          audioTrack: () => audioTrackRef.current,
          requestRestart: () => setCaptureGeneration((generation) => generation + 1),
        }),
      );
      cleanups.push(() => {
        loop.dispose();
        audio.source.disconnect();
        if (loopRef.current === loop) loopRef.current = null;
        setQuietRef.current = null;
        audioTrackRef.current = null;
      });
      setState((s) => ({
        ...s,
        phase: 'listening',
        // Still suspended after the resume attempts → say so instead of
        // sitting silent; the pointer/key listener above clears it.
        error: ctx.state === 'running' && playCtx.state === 'running' ? s.error : t().butler.audioStuck,
      }));
    })().catch(() => {
      if (!cancelled) setState((s) => ({ ...s, error: t().butler.audioStuck }));
    });

    return () => {
      cancelled = true;
      markDiagramReady();
      for (const dispose of cleanups.reverse()) dispose();
      analyserRef.current = null;
    };
  }, [markDiagramReady, captureGeneration, attachCamera, syncMic, audioTrackRef, loopRef, setQuietRef]);

  const dismissStage = useCallback(() => {
    markDiagramReady();
    setState((s) => ({ ...s, presentation: nextPresentation(s.presentation, { type: 'voice' }) }));
  }, [markDiagramReady]);

  const submitText = useCallback((text: string) => loopRef.current?.submitText(text), []);

  // Tapping an option answers the paused turn. The card comes down either way:
  // a `resolved: false` means the question already timed out or a second tap
  // raced the first, and leaving it up would offer taps that do nothing.
  const answerQuestion = useCallback((answer: QuestionnaireAnswer) => {
    setState((s) => ({ ...s, question: null }));
    void sendQuestionAnswer(answer);
  }, []);

  return {
    state,
    analyserRef,
    dismissStage,
    markDiagramReady,
    everywhereActive,
    micMuted,
    toggleMic,
    camera,
    toggleCamera,
    pickCamera: setCameraDeviceId,
    submitText,
    answerQuestion,
  };
}

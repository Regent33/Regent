// The Desktop call loop owns microphone capture, playback and interruptions.
import { earlySpeech } from '@/features/butler/data/earlySpeech';
import { sustainGate, voiceGate } from '@/features/butler/domain/vad';
import type {
  CallLoopController,
  CallLoopOptions,
  CallSinks,
  PlaybackSink,
} from '@/features/butler/data/callTypes';
import { handleBusyFrame } from '@/features/butler/data/bargeIn';
import { type TurnHandles, createVerifyTurn } from '@/features/butler/data/bargeVerify';
import { handleCaptureFrame, handleIdleFrame } from '@/features/butler/data/capture';
import { runTextTurn, runTurn } from '@/features/butler/data/callTurn';
import {
  PROCESSOR_SAMPLES,
  createLoopState,
  frameRms,
  recalibrateRoom,
  resetCapture,
  resetInterrupt,
} from '@/features/butler/data/loopState';

export type { CallLoopController, CallSinks, PlaybackSink } from '@/features/butler/data/callTypes';

export function startCallLoop(
  ctx: AudioContext,
  source: MediaStreamAudioSourceNode,
  node: AnalyserNode,
  playback: PlaybackSink,
  sinks: CallSinks,
  opts: CallLoopOptions = {},
): CallLoopController {
  // ponytail: ScriptProcessorNode is deprecated but works everywhere and needs
  // no separate worklet file; swap for an AudioWorklet if it ever drops.
  const proc = ctx.createScriptProcessor(PROCESSOR_SAMPLES, 1, 1);
  source.connect(proc);
  proc.connect(ctx.destination); // keeps the node pulling; it outputs silence

  const s = createLoopState(playback.node.fftSize);
  const preview = earlySpeech(opts.note && (() => opts.note?.(true) ?? ''));
  const turn: TurnHandles = { abort: null, verifyAbort: null };
  // What Regent is saying right now. The server's ASR judges a suspected
  // interruption without it, so it confidently transcribes his own voice from
  // the speakers. Held here, the client tells them apart (see isSelfEcho).
  let spokenReply = '';
  // The filler is the one thing Regent says that never arrives as reply text,
  // and it plays exactly while `spokenReply` is still empty — so without this
  // the veto had nothing to compare a filler echo against and killed the turn.
  // NOT cleared when a reply arrives: the mic hears it a moment later.
  let spokenFiller = '';
  const trackedSinks: CallSinks = {
    ...sinks,
    setQuestion: (q) => {
      if (q) s.waitingForAnswer = false;
      sinks.setQuestion(q);
    },
    setReply: (reply) => {
      if (reply.trim()) s.waitingForAnswer = false;
      spokenReply = reply;
      sinks.setReply(reply);
    },
    // A live model's words come here instead, whole each time.
    liveCaption: (heard, reply, complete) => {
      if (reply.trim()) s.waitingForAnswer = false;
      spokenReply = reply;
      sinks.liveCaption?.(heard, reply, complete);
    },
    setFiller: (filler) => {
      spokenFiller = filler;
      sinks.setFiller(filler);
    },
  };
  console.debug(`[butler] VAD loop started (ctx.state=${ctx.state})`);

  const stopTurn = () => {
    turn.abort?.abort();
    turn.abort = null;
    if (s.playing.src) {
      try {
        s.playing.src.stop(); // fires onended → resolves the awaiting playPcm
      } catch {
        // already stopped
      }
      s.playing.src = null;
    }
  };

  // Abandon a pending barge verification (mute, typed turn, dispose): the
  // suspect audio is discarded and the playing reply returns to full volume.
  const cancelVerify = () => {
    turn.verifyAbort?.abort();
    turn.verifyAbort = null;
    s.verify = null;
    playback.duck(false);
  };

  const verifyTurn = createVerifyTurn({
    sampleRate: ctx.sampleRate,
    s,
    turn,
    playback,
    sinks,
    trackedSinks,
    stopTurn,
    spoken: () => ({ reply: spokenReply, filler: spokenFiller }),
    note: opts.note,
  });

  const busyDeps = { playback, sinks, stopTurn, verifyTurn };

  const finishTurn = (generation: number) => {
    if (generation !== s.turnGen) return;
    // Words still being spoken stay in `s.verify`: the loop hears them out.
    s.busy = false;
    s.waitingForAnswer = false;
  };

  const beginVoiceTurn = (utterance: Float32Array[], rate?: number) => {
    resetInterrupt(s);
    s.busy = true;
    s.busyFrames = 0;
    s.replyAudible = false;
    s.waitingForAnswer = rate !== undefined;
    spokenReply = '';
    spokenFiller = '';
    turn.abort = new AbortController();
    const myGen = ++s.turnGen;
    const progress = () => {
      if (myGen === s.turnGen) s.busyFrames = 0;
    };
    void runTurn(utterance, rate ?? ctx.sampleRate, playback, trackedSinks, turn.abort.signal, s.playing, progress, opts.note?.())
      .then((outcome) => {
        // Keep the learned noise floor after a rejected utterance.
        if (myGen !== s.turnGen || outcome !== 'noise') return;
        // Nothing was said before them, so they don't continue anything.
        if (s.verify) s.verify.continues = false;
        else resetCapture(s);
      })
      .finally(() => finishTurn(myGen));
  };

  proc.onaudioprocess = (e) => {
    s.lastFrameAt = performance.now();
    const d = e.inputBuffer.getChannelData(0);
    const rms = frameRms(d);
    // Gates use room tone learned while idle. Never learn while `busy`:
    // residual TTS echo otherwise raises the floor throughout a long reply and
    // eventually puts barge-in above the caller's microphone level.
    const gate = voiceGate(s.noiseFloor);
    const sustain = sustainGate(s.noiseFloor);

    s.dbgPeak = Math.max(s.dbgPeak, rms);
    if (++s.dbgFrames >= 24) {
      console.debug(
        `[butler] peakRMS=${s.dbgPeak.toFixed(4)} gate=${gate.toFixed(4)} speaking=${s.speaking} busy=${s.busy}`,
      );
      s.dbgPeak = 0;
      s.dbgFrames = 0;
    }

    if (s.busy || s.verify) {
      handleBusyFrame(s, d, rms, busyDeps);
      return;
    }
    if (s.micMuted) {
      resetCapture(s);
      return;
    }
    if (!s.speaking) {
      handleIdleFrame(s, d, rms, gate);
      if (s.speaking) opts.onSpeech?.();
      return;
    }
    const utterance = handleCaptureFrame(s, d, rms, sustain, ctx.sampleRate, preview.allSaid);
    if (utterance) beginVoiceTurn(utterance);
    else if (s.speaking) preview(s.buf, ctx.sampleRate, rms);
  };

  const setMuted = (muted: boolean) => {
    s.micMuted = muted;
    cancelVerify();
    resetCapture(s);
    // The device or the room may have changed meanwhile.
    if (!muted) recalibrateRoom(s);
  };

  const submitText = (text: string) => {
    const typed = text.trim();
    if (typed === '') return;
    cancelVerify();
    stopTurn();
    resetCapture(s);
    s.busy = true;
    s.busyFrames = 0;
    s.replyAudible = false;
    s.waitingForAnswer = true;
    spokenReply = '';
    spokenFiller = '';
    turn.abort = new AbortController();
    const myGen = ++s.turnGen;
    const progress = () => {
      if (myGen === s.turnGen) s.busyFrames = 0;
    };
    void runTextTurn(typed, playback, trackedSinks, turn.abort.signal, s.playing, progress, opts.note?.()).finally(() => finishTurn(myGen));
  };

  const stop = () => {
    if (s.busy) {
      finishTurn(s.turnGen);
      s.turnGen++;
      sinks.setPhase('listening');
    }
    cancelVerify();
    stopTurn();
    resetCapture(s);
  };
  const submitAudio = (frames: Float32Array[], rate = ctx.sampleRate) => {
    stop();
    beginVoiceTurn(frames, rate);
  };

  const dispose = () => {
    if (s.disposed) return;
    s.disposed = true;
    cancelVerify();
    stopTurn();
    proc.onaudioprocess = null;
    try {
      source.disconnect(proc);
    } catch {
      // already disconnected by the enclosing audio-graph cleanup
    }
    try {
      proc.disconnect();
    } catch {
      // already disconnected
    }
  };

  return {
    processor: proc,
    submitText,
    submitAudio,
    stop,
    setMuted,
    lastAudioFrameAt: () => s.lastFrameAt,
    dispose,
  };
}

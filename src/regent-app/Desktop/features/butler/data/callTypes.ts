// Shared contracts for the Butler call loop (see callLoop.ts).
import type { ContentItem } from '@/features/butler/domain/content';
import type { CallPhase } from '@/features/butler/domain/phase';
import type { Questionnaire } from '@/shared/kernel/questionnaire';

export interface CallSinks {
  setPhase: (p: CallPhase) => void;
  setHeard: (s: string) => void;
  /** Cumulative, display-only live transcripts. Never interpreted as commands. */
  liveCaption?: (heard: string, reply: string, complete: boolean) => void;
  /** What the caller asked a live model, once it begins to answer: a place in
   * it opens the map. */
  liveAsked?: (heard: string) => void;
  /** A diagram for the page on a live call, inside the reply it came in. */
  setDrawn?: (reply: string) => void;
  /** The whole reply so far, as it streams: for the diagram in it and the
   * transcript, not the caption (see `setSpoken`). */
  setReply: (s: string) => void;
  /** What Regent has said aloud so far: each sentence goes up just after its
   * voice starts, so the voice comes first and the words follow (owner,
   * 2026-10-20). A turn that plays no audio gets its whole reply at its end. */
  setSpoken?: (s: string) => void;
  /** The filler line Regent is about to speak while the model thinks. Not shown
   * anywhere — it exists so the echo veto knows these words are his. */
  setFiller: (s: string) => void;
  setError: (s: string | null) => void;
  /** A structured question the agent asked mid-turn — the card goes on screen
   * while the voice server speaks the prompt. `null` takes it back down. The
   * mic is never closed for either: answering out loud stays available. */
  setQuestion: (q: Questionnaire | null) => void;
  /** Pictures, a video or a 3D model to put on screen now, as Regent talks. */
  setMedia?: (...items: ContentItem[]) => void;
  /** Holds the first voice chunk until a diagram is visibly ready. */
  waitForVisual: () => Promise<void>;
  /** Resolves an inline/artifact/fallback visual after the reply stream ends. */
  finalizeVisual: () => Promise<void>;
}

/** Where Regent's reply audio renders: a SEPARATE AudioContext from the mic's.
 * The mic context carries an echo-cancelled capture, which Windows opens as a
 * communications session — rendering through that same context put the reply
 * (and, via driver voice-call DSP, every other app's audio) onto the
 * phone-call processing path: muffled TTS, ducked music. A capture-free
 * context renders as plain media at full quality. */
export interface PlaybackSink {
  ctx: AudioContext;
  node: AnalyserNode;
  /** Where reply audio renders (a GainNode → destination), so a suspected
   *  barge can DUCK the voice while the server's ASR verifies it. */
  out: AudioNode;
  duck: (on: boolean) => void;
}

/** What Regent anywhere adds to a call loop; Butler passes none. */
export interface CallLoopOptions {
  /** Rides every turn: where the caller's pointer is (companion/domain/note).
   * `ahead`: for a turn that may not come, so nothing is used up. */
  readonly note?: (ahead?: boolean) => string;
  /** The caller has started talking (an onset, before the turn is sent). */
  readonly onSpeech?: () => void;
}

export interface CallLoopController {
  readonly processor: ScriptProcessorNode;
  readonly submitText: (text: string) => void;
  /** Something Regent says by himself (a job is over). False while he or they
   * talk: ask again later. */
  readonly tell: (text: string) => boolean;
  /** A recording made outside the loop (push-to-talk), sent as the next turn
   *  with the loop's barge-in watching its reply. Stops any reply playing. */
  /** `sameMic`: recorded as this call records, so it tells how loud they are. */
  readonly submitAudio: (frames: Float32Array[], sampleRate?: number, sameMic?: boolean) => void;
  /** Stop Regent now: the reply, its turn, any barge being verified. */
  readonly stop: () => void;
  readonly setMuted: (muted: boolean) => void;
  /** Monotonic timestamp of the newest mic callback (not AudioContext time). */
  readonly lastAudioFrameAt: () => number;
  readonly dispose: () => void;
}

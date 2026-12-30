// Records the mic while Ctrl + Alt is held: the owner's chosen microphone
// (the setting Butler uses), as raw frames for the voice server's WAV.
import { earlySpeech } from '@/features/butler/data/earlySpeech';
import { PROCESSOR_SAMPLES } from '@/features/butler/data/loopState';
import { t } from '@/shared/i18n/t';
import { openMic } from '@/shared/infrastructure/mic';
import { workAhead } from './ahead';

export interface Recording {
  /** Speech level now (RMS of the last frame), for the pill's meter. */
  readonly level: () => number;
  /** Stops the mic and hands over what was heard. */
  readonly stop: () => Heard;
  /** The same, once the word being said is over. */
  readonly end: () => Promise<Heard>;
}

interface Heard {
  frames: Float32Array[];
  sampleRate: number;
}

/** Fast speakers let go of the keys on their last syllable. */
const LAST_WORD_S = 0.2;

/** Told each block after the keys were let go; true when that is enough. */
export function lastWord(sampleRate: number) {
  let after = 0;
  return (block: Float32Array, still: boolean) => {
    after += block.length / sampleRate;
    return still || after >= LAST_WORD_S;
  };
}

/** The push-to-talk mic, one hold at a time. The mic takes a moment to open;
 * letting go or Esc in that moment used to leave it recording until the next
 * hold. `stop` now also cancels a mic still opening. */
export function holdMic(open: () => Promise<Recording> = startRecording) {
  let recording: Recording | null = null;
  let early: Promise<Recording> | null = null;
  let take = 0;
  const drop = () => {
    void early?.then((rec) => rec.stop()).catch(() => undefined);
    early = null;
  };
  return {
    level: () => recording?.level(),
    on: () => recording !== null,
    /** The keys went down. Whether they mean a question shows a moment later,
     * and that moment is recorded: `start` takes it over, `stop` drops it. */
    ready: () => {
      early ??= open();
      early.catch(() => undefined);
    },
    /** False when this hold ended before the mic opened; throws only for
     * the hold still under way. */
    start: async () => {
      const mine = ++take;
      const opening = early ?? open();
      early = null;
      const rec = await opening.catch((e: unknown) => {
        if (mine === take) throw e;
        return null;
      });
      if (!rec) return false;
      if (mine === take) recording = rec;
      else rec.stop();
      return mine === take;
    },
    stop: () => {
      take += 1;
      drop();
      const heard = recording?.stop();
      recording = null;
      return heard;
    },
    /** The keys were let go. */
    finish: async () => {
      take += 1;
      drop();
      const heard = recording?.end();
      recording = null;
      return heard;
    },
  };
}

export async function startRecording(note?: () => string): Promise<Recording> {
  const stream = await openMic();
  const ctx = new AudioContext();
  void ctx.resume().catch(() => undefined);
  const source = ctx.createMediaStreamSource(stream);
  // Letting go of the keys loses the block still being filled: a short one
  // takes less of the last word with it, and shows a pause sooner.
  const node = ctx.createScriptProcessor(PROCESSOR_SAMPLES, 1, 1);
  const preview = earlySpeech(note);
  const ahead = workAhead();
  const frames: Float32Array[] = [];
  let level = 0;
  let ending: ((block: Float32Array) => void) | null = null;
  node.onaudioprocess = (e) => {
    const data = new Float32Array(e.inputBuffer.getChannelData(0));
    frames.push(data);
    level = Math.sqrt(data.reduce((sum, v) => sum + v * v, 0) / data.length);
    preview(frames, ctx.sampleRate, level);
    ahead(frames, ctx.sampleRate, level);
    ending?.(data);
  };
  // Chromium only runs a ScriptProcessor that is connected; it outputs silence.
  source.connect(node);
  node.connect(ctx.destination);
  const stop = () => {
    node.disconnect();
    source.disconnect();
    for (const track of stream.getTracks()) track.stop();
    void ctx.close();
    return { frames, sampleRate: ctx.sampleRate };
  };
  return {
    level: () => level,
    stop,
    end: () => new Promise((resolve) => {
      const enough = lastWord(ctx.sampleRate);
      const done = () => {
        ending = null;
        window.clearTimeout(late);
        resolve(stop());
      };
      // A microphone that has gone gives no more blocks.
      const late = window.setTimeout(done, 1000 * LAST_WORD_S * 2);
      ending = (block) => { if (enough(block, preview.still())) done(); };
    }),
  };
}

/** Exact digital silence is different from a quiet but usable recording. */
export function microphoneWarning(frames: readonly Float32Array[]): string | null {
  if (frames.length === 0) return t().butler.companion.noAudio;
  return frames.some((frame) => frame.some((sample) => sample !== 0))
    ? null
    : t().butler.companion.noSignal;
}

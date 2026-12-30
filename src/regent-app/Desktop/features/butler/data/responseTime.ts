// From the last voiced capture frame to the first scheduled, non-silent
// answer sample. Output latency is an estimate supplied by the browser.
import { answerBand, answerTargetMs } from '../domain/answerWindow';
export type AnswerStarted = (audio: AudioBuffer, ctx: AudioContext, at: number, now?: number) => void;

function trailingQuietMs(frames: Float32Array[], rate: number): number | undefined {
  if (!(rate > 0)) return;
  let quiet = 0;
  for (let i = frames.length - 1; i >= 0; i--) {
    const frame = frames[i];
    let sum = 0;
    for (const value of frame) sum += value * value;
    if (sum > frame.length * 0.004 ** 2) return 1000 * quiet / rate;
    quiet += frame.length;
  }
}

function report(ms: number) {
  const band = answerBand(ms);
  console.debug('[voice] estimated answer start', { ms, targetMs: answerTargetMs, band, missed: band === 'late' });
}

export function answerTimer(
  frames?: Float32Array[], rate = 0, submitted = performance.now(), record = report,
): AnswerStarted {
  const quiet = frames ? trailingQuietMs(frames, rate) : 0;
  let done = false;
  return (audio, ctx, at, now = performance.now()) => {
    if (done || quiet === undefined || !audio.getChannelData || !audio.sampleRate) return;
    const onset = audio.getChannelData(0).findIndex(value => Math.abs(value) >= 0.004);
    if (onset < 0) return;
    const output = (ctx.baseLatency || 0) + (ctx.outputLatency || 0);
    const scheduled = Math.max(0, at - ctx.currentTime) + onset / audio.sampleRate;
    const ms = now - submitted + quiet + 1000 * (scheduled + output);
    if (!Number.isFinite(ms)) return;
    done = true;
    record(Math.round(ms));
  };
}

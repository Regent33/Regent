// A microphone that is open but sends nothing. A virtual device whose source
// is gone (a phone-as-webcam app that isn't connected, an idle "Stereo Mix")
// or a hardware mute switch delivers exact digital zeros: Butler sat in
// "listening" forever and dictation came back empty, with no clue why. A real
// microphone is never exactly zero: its noise floor alone is measurable even
// in a silent room (measured ~2.5e-5 RMS on the laptop array that was in use).

/** Below this peak, a block holds no signal at all, not just a quiet room. */
export const DEAD_PEAK = 1e-7;
/** Samples of 250 ms: three seconds of nothing while capture really ran. */
export const DEAD_SAMPLES = 12;

/** Pure: the next count of consecutive dead samples. Samples taken while
 * capture wasn't really running (suspended engine, muted track) don't count
 * either way, so a mute or a stall can never read as a dead device. */
export function nextDeadCount(count: number, peak: number, counting: boolean): number {
  if (!counting) return count;
  return peak < DEAD_PEAK ? count + 1 : 0;
}

/**
 * Watches `stream`'s audio and calls `onDead(deviceLabel)` once if it has sent
 * exact silence for three running seconds. Stops by itself when the track
 * ends, so callers only need the returned cleanup if they stop early.
 */
export function watchDeadInput(stream: MediaStream, onDead: (label: string) => void): () => void {
  const track = stream.getAudioTracks()[0];
  if (track === undefined || typeof AudioContext === 'undefined') return () => undefined;
  const ctx = new AudioContext();
  const analyser = ctx.createAnalyser();
  analyser.fftSize = 2048;
  ctx.createMediaStreamSource(stream).connect(analyser);
  void ctx.resume().catch(() => undefined);
  const buf = new Float32Array(analyser.fftSize);
  let dead = 0;
  const stop = () => {
    window.clearInterval(timer);
    void ctx.close().catch(() => undefined);
  };
  const timer = window.setInterval(() => {
    if (track.readyState === 'ended') return stop();
    analyser.getFloatTimeDomainData(buf);
    let peak = 0;
    for (const v of buf) peak = Math.max(peak, Math.abs(v));
    dead = nextDeadCount(dead, peak, ctx.state === 'running' && track.enabled && !track.muted);
    if (dead >= DEAD_SAMPLES) {
      stop();
      onDead(track.label || 'The microphone');
    }
  }, 250);
  return stop;
}

// Shared only by the microphone loop and response timing in Everywhere and Butler.
export const answerTargetMs = { preferred: 200, limit: 350 } as const;

export function answerBand(ms: number) {
  if (ms <= answerTargetMs.preferred) return 'fast';
  return ms <= answerTargetMs.limit ? 'in range' : 'late';
}

function energy(samples: Float32Array): number {
  let squared = 0;
  for (const sample of samples) squared += sample * sample;
  return squared / samples.length;
}

// A fast endpoint needs sustained speech, a falling final syllable and a
// clean tail. A few words followed by a thinking pause still get extra time.
// Use one exact frame boundary per pause. No waiting on a JS timer.
export function clearEnding(
  frames: readonly Float32Array[], rate: number, voiced: number, quiet: number,
): boolean {
  const size = frames.at(-1)?.length;
  if (!size || !quiet || !(rate > 0)) return false;
  const frameMs = 1000 * size / rate;
  if (voiced * frameMs < 800) return false;
  const first = Math.ceil(answerTargetMs.preferred / frameMs);
  const last = Math.floor(answerTargetMs.limit / frameMs);
  const count = voiced * frameMs >= 2500 ? first : last;
  if (first > last || quiet < count) return false;
  // VAD can count fricatives and the final weak syllable as quiet. Anchor
  // the window to the waveform, retaining the entire tail in the upload.
  const boundary = frames.length - count;
  if (boundary < 3) return false;
  const final = energy(frames[boundary - 1]);
  const before = Math.max(energy(frames[boundary - 2]), energy(frames[boundary - 3]));
  if (!(final >= 0.004 ** 2 && final * 4 <= before)) return false;
  let previous = final;
  for (let i = boundary; i < frames.length; i++) {
    const samples = frames[i];
    const level = energy(samples);
    if (samples.length !== size || level > 0.004 ** 2) return false;
    if (i >= frames.length - first) {
      // The final 200 ms must be quiet, even after a gradual release.
      if (level > 0.001 ** 2) return false;
      for (const sample of samples) if (Math.abs(sample) >= 0.005) return false;
    } else if (level > Math.max(0.001 ** 2, previous)) return false;
    previous = level;
  }
  return true;
}

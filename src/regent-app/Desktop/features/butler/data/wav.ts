// The sound the voice server expects: 16 kHz mono in a WAV file.

/** Downsample float frames to 16 kHz mono PCM16 and wrap in a WAV container. */
export function wavBytes(frames: Float32Array[], sampleRate: number): ArrayBuffer {
  const DST = 16000;
  let total = 0;
  for (const f of frames) total += f.length;
  const all = new Float32Array(total);
  let off = 0;
  for (const f of frames) {
    all.set(f, off);
    off += f.length;
  }
  const pcm = downsamplePcm16(all, sampleRate, DST);
  const len = pcm.length;
  const out = new ArrayBuffer(44 + len * 2);
  const dv = new DataView(out);
  const W = (o: number, s: string) => {
    for (let i = 0; i < s.length; i++) dv.setUint8(o + i, s.charCodeAt(i));
  };
  W(0, 'RIFF');
  dv.setUint32(4, 36 + len * 2, true);
  W(8, 'WAVE');
  W(12, 'fmt ');
  dv.setUint32(16, 16, true);
  dv.setUint16(20, 1, true);
  dv.setUint16(22, 1, true);
  dv.setUint32(24, DST, true);
  dv.setUint32(28, DST * 2, true);
  dv.setUint16(32, 2, true);
  dv.setUint16(34, 16, true);
  W(36, 'data');
  dv.setUint32(40, len * 2, true);
  for (let i = 0; i < len; i++) dv.setInt16(44 + i * 2, pcm[i], true);
  return out;
}

/** Box-filter resampling before decimation. The old nearest-sample path folded
 * ultrasonic/high-frequency mic noise into Whisper's speech band, degrading
 * recognition. Averaging each source interval is a cheap anti-alias filter. */
export function downsamplePcm16(
  input: Float32Array,
  sampleRate: number,
  targetRate = 16000,
): Int16Array {
  if (!(sampleRate > 0) || !(targetRate > 0) || input.length === 0) return new Int16Array();
  const ratio = sampleRate / targetRate;
  const len = Math.floor(input.length / ratio);
  const out = new Int16Array(len);
  for (let i = 0; i < len; i++) {
    const start = Math.min(input.length - 1, Math.floor(i * ratio));
    const end = Math.min(input.length, Math.max(start + 1, Math.floor((i + 1) * ratio)));
    let sum = 0;
    for (let j = start; j < end; j++) sum += input[j] ?? 0;
    const value = Math.max(-1, Math.min(1, sum / (end - start)));
    out[i] = Math.round(value < 0 ? value * 32768 : value * 32767);
  }
  return out;
}

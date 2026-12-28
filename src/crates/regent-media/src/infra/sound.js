// Sound the page makes itself. The renderer evaluates this once, after the
// page has loaded and before any frame, as `(<this>)(maxSeconds)`: it awaits
// window.__regentSound(), insists on an AudioBuffer no longer than maxSeconds
// at 48 kHz or less, and returns it as base64 16-bit stereo WAV. An
// OfflineAudioContext renders the same samples every time, so the soundtrack
// repeats exactly. Its Math.random draws are given back afterwards, so the
// frames draw what the preview and a PNG export draw (critic M2).
async (maxSeconds) => {
  const random = window.__regentRandomState;
  const kept = random ? random() : undefined;
  let buf;
  try {
    buf = await window.__regentSound();
  } finally {
    if (random) random(kept);
  }
  if (!(buf instanceof AudioBuffer)) {
    throw new Error('window.__regentSound must resolve to an AudioBuffer (OfflineAudioContext.startRendering())');
  }
  if (buf.duration > maxSeconds) {
    throw new Error(`window.__regentSound made ${buf.duration.toFixed(1)} s of sound; the limit is ${maxSeconds} s`);
  }
  // Chrome renders at up to 768 kHz: 120 s of that is a 1.4 GB string (I5).
  if (buf.sampleRate > 48000) {
    throw new Error(`window.__regentSound rendered at ${buf.sampleRate} Hz; use 48000 Hz or less`);
  }
  const frames = buf.length;
  const left = buf.getChannelData(0);
  const right = buf.getChannelData(buf.numberOfChannels > 1 ? 1 : 0);
  const out = new DataView(new ArrayBuffer(44 + frames * 4));
  const text = (at, s) => [...s].forEach((c, i) => out.setUint8(at + i, c.charCodeAt(0)));
  text(0, 'RIFF');
  out.setUint32(4, 36 + frames * 4, true);
  text(8, 'WAVEfmt ');
  out.setUint32(16, 16, true);
  out.setUint16(20, 1, true); // PCM
  out.setUint16(22, 2, true); // stereo
  out.setUint32(24, buf.sampleRate, true);
  out.setUint32(28, buf.sampleRate * 4, true);
  out.setUint16(32, 4, true);
  out.setUint16(34, 16, true);
  text(36, 'data');
  out.setUint32(40, frames * 4, true);
  const pcm = (v) => Math.round(Math.max(-1, Math.min(1, v)) * 32767);
  for (let i = 0, at = 44; i < frames; i++, at += 4) {
    out.setInt16(at, pcm(left[i]), true);
    out.setInt16(at + 2, pcm(right[i]), true);
  }
  // In slices: one String.fromCharCode over megabytes overflows the stack.
  const bytes = new Uint8Array(out.buffer);
  let bin = '';
  for (let i = 0; i < bytes.length; i += 0x8000) {
    bin += String.fromCharCode.apply(null, bytes.subarray(i, i + 0x8000));
  }
  return btoa(bin);
}

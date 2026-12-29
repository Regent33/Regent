export interface MotionSound {
  rate: number;
  channels: [Float32Array] | [Float32Array, Float32Array];
}

function validChannel(value: unknown, limit: number): value is Float32Array {
  if (!(value instanceof Float32Array) || !value.length || value.length > limit ||
      !(value.buffer instanceof ArrayBuffer) || value.byteLength !== value.buffer.byteLength) return false;
  for (let i = 0; i < value.length; i++) if (!Number.isFinite(value[i])) return false;
  return true;
}

export function readMotionSound(value: unknown): MotionSound | undefined {
  if (!value || typeof value !== 'object') return undefined;
  const { regent, rate, channels } = value as Record<string, unknown>;
  if (regent !== 'sound' || typeof rate !== 'number' || !Number.isInteger(rate) || rate < 8000 || rate > 48000) return undefined;
  if (!Array.isArray(channels) || (channels.length !== 1 && channels.length !== 2)) return undefined;
  const [left, right] = channels;
  if (!validChannel(left, rate * 120)) return undefined;
  if (channels.length === 1) return { rate, channels: [left] };
  if (!validChannel(right, left.length) || right.length !== left.length) return undefined;
  return { rate, channels: [left, right] };
}

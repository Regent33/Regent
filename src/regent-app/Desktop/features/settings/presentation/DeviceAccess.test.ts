import { expect, test } from 'bun:test';
import { probeInput } from './DeviceAccess';

test('each permission check opens only the requested device and releases it', async () => {
  for (const kind of ['camera', 'microphone'] as const) {
    let stopped = false;
    const track = { readyState: 'live', label: 'device', stop() { stopped = true; this.readyState = 'ended'; } };
    const mediaDevices = {
      getSupportedConstraints: () => ({}),
      enumerateDevices: async () => [],
      async getUserMedia(options?: MediaStreamConstraints) {
        expect(options?.[kind === 'camera' ? 'audio' : 'video']).toBeUndefined();
        return { getTracks: () => [track], getVideoTracks: () => [track], getAudioTracks: () => [track] } as unknown as MediaStream;
      },
    };
    (globalThis as { navigator?: unknown }).navigator = { mediaDevices };
    expect(await probeInput(kind)).toBe('device');
    expect(stopped).toBe(true);
  }
});

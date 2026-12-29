import { useEffect, useRef, useState } from 'react';
import { t } from '@/shared/i18n/t';
import type { Preview } from './usePreview';
import { readMotionSound, type MotionSound } from '../domain/motionSound';

// Play the project's offline mix alongside file-backed tracks. No URL or
// executable content from the sandboxed preview ever reaches the app.
export function useMotionSound(p: Preview) {
  const { frame, frameKey, playing, ms } = p;
  const [mixForFrame, setSound] = useState<{ key: string; data: MotionSound }>();
  const sound = mixForFrame?.key === frameKey ? mixForFrame.data : undefined;
  const [problem, setProblem] = useState<string>();
  const ctx = useRef<AudioContext | null>(null);
  const mix = useRef<AudioBuffer | null>(null);
  const voice = useRef<AudioBufferSourceNode | null>(null);
  const start = useRef(0);
  useEffect(() => {
    setSound(undefined);
    setProblem(undefined);
    let received = false;
    const onMessage = (event: MessageEvent) => {
      if (received || !frame.current || event.source !== frame.current.contentWindow) return;
      const read = readMotionSound(event.data);
      if (!read) return;
      received = true;
      setSound({ key: frameKey, data: read });
    };
    window.addEventListener('message', onMessage);
    return () => {
      window.removeEventListener('message', onMessage);
      voice.current?.stop();
      voice.current = null;
      mix.current = null;
      void ctx.current?.close();
      ctx.current = null;
    };
  }, [frame, frameKey]);

  useEffect(() => {
    const offset = ms / 1000;
    const stop = () => {
      voice.current?.stop();
      voice.current = null;
    };
    if (!playing || !sound || offset >= sound.channels[0].length / sound.rate) return stop();
    try {
      const ac = ctx.current ??= new AudioContext();
      if (!mix.current) {
        const buffer = ac.createBuffer(sound.channels.length, sound.channels[0].length, sound.rate);
        sound.channels.forEach((samples, i) => buffer.getChannelData(i).set(samples));
        mix.current = buffer;
      }
      if (voice.current && Math.abs(ac.currentTime - start.current - offset) < 0.2) return;
      stop();
      if (ac.state === 'suspended') void ac.resume().catch(() => setProblem(t().create.sound.blocked));
      const source = ac.createBufferSource();
      source.buffer = mix.current;
      source.connect(ac.destination);
      source.start(0, offset);
      voice.current = source;
      start.current = ac.currentTime - offset;
    } catch {
      stop();
      setProblem(t().create.sound.failed);
    }
  }, [playing, ms, sound]);
  return problem;
}

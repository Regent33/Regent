'use client';
// Regent's voice mark (viewmodels/voiceField) as an element. It follows your
// voice while he listens and his own while he speaks. The analyser arrives by
// ref, because a call makes it after the microphone is ready, without a render.
import { type RefObject, useEffect, useRef } from 'react';
import { voiceField } from '@/features/butler/viewmodels/voiceField';

export function VoiceDots({ canvas, analyserRef, speaking }: {
  canvas: RefObject<HTMLCanvasElement | null>;
  analyserRef: RefObject<AnalyserNode | null>;
  /** Brighter dots when Regent is the one speaking. */
  speaking: boolean;
}) {
  const his = useRef(speaking);
  his.current = speaking;
  useEffect(() => {
    if (canvas.current === null) return undefined;
    const bins = new Uint8Array(128);
    return voiceField(canvas.current, {
      bins: () => {
        const analyser = analyserRef.current;
        if (analyser === null) return undefined;
        analyser.getByteFrequencyData(bins);
        return bins;
      },
      speaking: () => his.current,
    });
  }, [canvas, analyserRef]);
  return <canvas ref={canvas} aria-hidden className="call-voice" />;
}

'use client';
// Regent's mouth and the rings on the paper during a call. They follow his voice
// while he speaks, run softly while he thinks, and while he listens yours sends
// them out from the microphone, so you see that he hears you.
import { type RefObject, useEffect } from 'react';
import { LETTER, lips, loudness } from '@/features/butler/domain/lips';
import type { CallPhase } from '@/features/butler/domain/phase';
import type { Speaking } from '@/features/butler/viewmodels/useSpokenWords';
import { paper } from '@/shared/ui/dots/paper';

const EVERY = 50;
/** Quieter than this is the room, not you. */
const HUSH = 0.05;

export function useMouth(
  phase: CallPhase,
  analyserRef: RefObject<AnalyserNode | null>,
  speaking: RefObject<Speaking>,
  mouth: () => readonly [number, number],
  /** Where your voice goes in; left out while the voice mark shows it. */
  ear?: () => readonly [number, number],
): void {
  useEffect(() => {
    if (phase === 'connecting' || (phase === 'listening' && ear === undefined)) return undefined;
    const rest = () => {
      paper.dots?.speak(undefined);
      paper.dots?.work(0);
    };
    if (phase === 'thinking') {
      paper.dots?.work(0.4, mouth());
      return rest;
    }
    const bins = new Uint8Array(128);
    const id = window.setInterval(() => {
      analyserRef.current?.getByteFrequencyData(bins);
      if (phase === 'listening') {
        const loud = loudness(bins);
        paper.dots?.work(loud > HUSH ? Math.min(0.8, 0.25 + loud * 1.6) : 0, ear?.());
        return;
      }
      const { text, began } = speaking.current;
      const at = Math.max(0, Math.floor((performance.now() - began) / LETTER));
      const open = lips(text, at) * Math.min(1, loudness(bins) * 2.4);
      paper.dots?.speak(open);
      paper.dots?.work(0.35 + 0.5 * open, mouth());
    }, EVERY);
    return () => {
      window.clearInterval(id);
      rest();
    };
  }, [phase, analyserRef, speaking, mouth, ear]);
}

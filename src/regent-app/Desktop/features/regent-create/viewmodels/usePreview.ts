'use client';
// The preview frame's behaviour: scale to fit, play/pause/loop/scrub on the
// virtual clock (by message, see previewClock.ts), the size presets, and the
// screen names a mockup reports. Nothing here reads the frame's content: the
// frame is a project's own page and is only ever sent clock messages.
import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { clampSize, SIZE_PRESETS, type ProjectDetail, type SizePresetId } from '@/features/regent-create/domain/project';
import { useFitBox } from './useFitBox';
import {
  type FrameEffect,
  type Seeker,
  advance,
  applyFrameMessage,
  createSeeker,
  readFrameMessage,
} from '@/features/regent-create/domain/previewClock';

export interface Preview {
  readonly frame: React.RefObject<HTMLIFrameElement | null>;
  /** The iframe's key: a new project or version, or a replay (a seek back
   * in time), mounts a fresh page with a fresh clock. */
  readonly frameKey: string;
  readonly box: React.RefObject<HTMLDivElement | null>;
  readonly size: { readonly width: number; readonly height: number };
  readonly scale: number;
  readonly ms: number;
  readonly durationMs: number;
  readonly playing: boolean;
  readonly loop: boolean;
  readonly preset: SizePresetId;
  readonly custom: { readonly width: number; readonly height: number };
  readonly screens: readonly string[];
  /** The screen on show, once the page has said what its screens are. */
  readonly screen: string | undefined;
  readonly problem: string | undefined;
  readonly toggle: () => void;
  readonly scrub: (ms: number) => void;
  readonly setLoop: (on: boolean) => void;
  readonly setPreset: (id: SizePresetId) => void;
  readonly setCustom: (width: number, height: number) => void;
  readonly showScreen: (name: string) => void;
}

/** The window's message handler: only the frame's own window is heard, and
 * what it says goes through the clock (a seek error frees the next seek, M3). */
export function frameListener(
  frameWindow: () => unknown,
  seeker: Seeker,
  nowMs: () => number,
  show: (effect: FrameEffect) => void,
): (event: { readonly source: unknown; readonly data: unknown }) => void {
  return (event) => {
    if (event.source === null || event.source !== frameWindow()) return;
    const message = readFrameMessage(event.data);
    if (message !== undefined) show(applyFrameMessage(message, seeker, nowMs()));
  };
}

export function usePreview(detail: ProjectDetail | undefined): Preview {
  const frame = useRef<HTMLIFrameElement>(null);
  const { box, scaleFor } = useFitBox();
  const [ms, setMs] = useState(0);
  const [playing, setPlaying] = useState(false);
  const [loop, setLoop] = useState(true);
  const [preset, setPreset] = useState<SizePresetId>('own');
  const [custom, setCustomSize] = useState({ width: 1280, height: 720 });
  const [screens, setScreens] = useState<readonly string[]>([]);
  const [screen, setScreen] = useState<string>();
  const [problem, setProblem] = useState<string>();
  const [replays, setReplays] = useState(0);
  const live = useRef({ ms: 0, loop: true, durationMs: 0 });

  const durationMs = detail?.kind === 'motion' && detail.durationS !== undefined ? detail.durationS * 1000 : 0;
  live.current = { ms, loop, durationMs };

  const post = useCallback((message: unknown) => frame.current?.contentWindow?.postMessage(message, '*'), []);
  const seeker = useMemo(() => createSeeker(post, () => setReplays((n) => n + 1)), [post]);

  // A different project, or a new version of it: the frame reloads (its key
  // changes), so the clock starts over.
  const identity = detail === undefined ? '' : `${detail.slug}@${detail.version}`;
  useEffect(() => {
    setMs(0);
    setPlaying(false);
    setScreens([]);
    setScreen(undefined);
    setProblem(undefined);
    seeker.reset();
  }, [identity, seeker]);

  useEffect(() => {
    const onMessage = frameListener(
      () => frame.current?.contentWindow,
      seeker,
      () => live.current.ms,
      (effect) => {
        if (effect.problem !== undefined) setProblem(effect.problem);
        if (effect.screen !== undefined) setScreen(effect.screen);
        if (effect.screens !== undefined) {
          setScreens(effect.screens);
          setScreen(effect.screens[0]);
        }
      },
    );
    window.addEventListener('message', onMessage);
    return () => window.removeEventListener('message', onMessage);
  }, [seeker]);

  // Play: real time drives the virtual clock, one seek per animation frame.
  useEffect(() => {
    if (!playing || durationMs <= 0) return;
    let last = performance.now();
    let id = requestAnimationFrame(function tick(now) {
      const step = advance(live.current.ms, now - last, durationMs, live.current.loop);
      last = now;
      live.current.ms = step.ms;
      setMs(step.ms);
      seeker.seek(step.ms);
      if (step.ended) setPlaying(false);
      else id = requestAnimationFrame(tick);
    });
    return () => cancelAnimationFrame(id);
  }, [playing, durationMs, seeker]);

  const preview = SIZE_PRESETS.find((p) => p.id === preset);
  const size =
    preset === 'custom'
      ? custom
      : preview !== undefined && preview.width > 0
        ? { width: preview.width, height: preview.height }
        : { width: detail?.width ?? 1920, height: detail?.height ?? 1080 };

  return {
    frame,
    frameKey: `${identity}#${replays}`,
    box,
    size,
    scale: scaleFor(size.width, size.height),
    ms,
    durationMs,
    playing,
    loop,
    preset,
    custom,
    screens,
    screen,
    problem,
    toggle: () => {
      if (!playing && durationMs > 0 && ms >= durationMs) {
        live.current.ms = 0;
        setMs(0);
        seeker.seek(0);
      }
      setPlaying(!playing);
    },
    scrub: (to) => {
      live.current.ms = to;
      setMs(to);
      seeker.seek(to);
    },
    setLoop,
    setPreset,
    setCustom: (width, height) => setCustomSize(clampSize(width, height)),
    showScreen: (name) => {
      setScreen(name);
      post({ regent: 'screen', name });
    },
  };
}

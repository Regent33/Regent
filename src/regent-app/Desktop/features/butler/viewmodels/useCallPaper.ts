'use client';
// A call on the dotted paper: puts a face or the voice, and the words, in
// their places (callLayout), keeps the paper free around them, and turns the
// paper when one of them changes.
import { useCallback, useEffect, useRef } from 'react';
import type { PresentationMode } from '@/features/butler/domain/presentation';
import { type CallLayout, callLayout, OVER_BAR } from '@/features/butler/viewmodels/callLayout';
import type { StageSize } from '@/features/butler/viewmodels/stageSize';
import { useAppearance } from '@/shared/state/appearance';
import { useCallFace } from '@/shared/state/callFace';
import { gridFor, type Words } from '@/shared/ui/dots/grid';
import { paper, usePaper } from '@/shared/ui/dots/paper';

export type Stage = PresentationMode['kind'];

/** Over a map, a diagram or a picture the words are captions. */
const CAPTION = { size: 15, height: 112 };
/** The first row under the line at the top. */
const UNDER_TOP = 60;
/** The words step up this far for each thing over the bar: the box you type in,
 * the files that wait. */
const ROW = 68;

const px = (n: number | undefined) => (n === undefined ? 'auto' : `${n}px`);

/** The boxes of what is said, yours and his. `up`: how far they are about to move. */
function lines(box: HTMLElement, up: number): Words[] {
  const range = document.createRange();
  const home = box.getBoundingClientRect();
  const [x, y] = [box.offsetLeft - home.left, box.offsetTop - up - home.top];
  return [...box.querySelectorAll<HTMLElement>('[data-line]')]
    .map((el) => (range.selectNodeContents(el), range.getBoundingClientRect()))
    .filter((r) => r.width > 0)
    .map((r) => [r.left + x - 8, r.top + y - 6, r.right + x + 8, r.bottom + y + 6]);
}

/** What a diagram covers, piece by piece: the paper comes up close to each. */
function drawn(within: Element, sheet: Element): Words[] {
  const home = sheet.getBoundingClientRect();
  return [...within.querySelectorAll('[data-drawing] g[data-piece], canvas[data-solid]')].map((el): Words => {
    const r = el.getBoundingClientRect();
    // A body in space never reaches the corners of its picture.
    const slim = el.tagName === 'CANVAS' ? Math.min(r.width, r.height) * 0.2 : 0;
    return [r.left - home.left + slim, r.top - home.top + slim, r.right - home.left - slim, r.bottom - home.top - slim];
  });
}

/** `rows`: how many things stand over the bar. `about` changes with anything
 * else that stands among the words. */
export function useCallPaper(stage: Stage, rows: number, about: string) {
  const root = useRef<HTMLDivElement>(null);
  const voice = useRef<HTMLCanvasElement>(null);
  const say = useRef<HTMLDivElement>(null);
  const layout = useRef<CallLayout | undefined>(undefined);
  const up = useRef(0);
  const look = useAppearance('call');
  const dots = useAppearance('dots');
  const who = useCallFace();
  /** Without dots there is no face to draw: the voice stands in. */
  const shows = stage === 'voice' && look === 'face' && dots !== 'off';

  /** Everything in its place. True when the words need smaller type to fit. */
  const settle = useCallback((): boolean => {
    const [sheet, box, field] = [paper.host, say.current, voice.current];
    if (sheet === undefined || box === null || field === null) return false;
    const [w, h] = [sheet.clientWidth, sheet.clientHeight];
    const now = callLayout(w, h, gridFor(w, h, 1).pitch, shows && paper.dots !== undefined ? who : undefined);
    layout.current = now;
    const at = stage === 'voice' ? now.voice : undefined;
    field.hidden = at === undefined;
    if (at !== undefined) Object.assign(field.style, { left: px(at.left), top: px(at.top), width: px(at.width), height: px(at.height) });

    const wide = Math.min(640, w * 0.84);
    const words: CallLayout['words'] = stage === 'voice' ? now.words : { ...CAPTION, left: (w - wide) / 2, width: wide };
    box.dataset.at = stage !== 'voice' ? 'caption' : now.beside ? 'beside' : 'under';
    up.current = words.top === undefined ? ROW * rows : 0;
    Object.assign(box.style, {
      left: px(words.left),
      width: px(words.width),
      top: px(words.top),
      bottom: words.top === undefined ? px(OVER_BAR) : 'auto',
      translate: `0 ${-up.current}px`,
    });
    let size = words.size;
    box.style.setProperty('--size', px(size));
    const full = box.offsetHeight > words.height;
    while (box.offsetHeight > words.height && size > 14) box.style.setProperty('--size', px((size -= 2)));
    // A question can be taller than any words: it begins higher then.
    if (words.top !== undefined) box.style.top = px(Math.max(UNDER_TOP, Math.min(words.top, h - OVER_BAR - box.offsetHeight)));
    return full;
  }, [stage, shows, rows, who]);

  usePaper('paper', () => {
    const [sheet, box] = [paper.host, say.current];
    if (sheet === undefined || box === null || root.current === null) return undefined;
    settle();
    const { middle, voice: v } = layout.current!;
    const free = paper.words(root.current);
    const said = lines(box, up.current);
    // The voice fades out at its ends, and the paper toward it as toward words.
    if (stage === 'voice' && v !== undefined) {
      said.push([v.left + v.width * 0.25, v.top + v.height * 0.4, v.left + v.width * 0.75, v.top + v.height * 0.6]);
    }
    if (stage === 'diagram') said.push(...drawn(root.current, sheet));
    return { picture: shows ? ('face' as const) : ('paper' as const), words: free, said, who, middle };
  }, 'call');
  useEffect(() => paper.turn(), [stage, shows, rows, about, who]);

  /** Where his words come from, on the paper. */
  const mouth = useCallback((): readonly [number, number] => layout.current?.mouth ?? [0, 0], []);
  /** Where yours go in: the bar with the microphone. */
  const ear = useCallback(
    (): readonly [number, number] => [(paper.host?.clientWidth ?? 0) / 2, (paper.host?.clientHeight ?? 0) - OVER_BAR / 2],
    [],
  );
  /** Where his words begin, while they stand beside him. */
  const wordsAt = useCallback(
    ({ width: w, height: h }: StageSize) => (stage === 'voice' ? callLayout(w, h, gridFor(w, h, 1).pitch, shows ? who : undefined).words.top : undefined),
    [stage, shows, who],
  );
  return { root, voice, say, layout, settle, mouth, ear, shows, wordsAt };
}

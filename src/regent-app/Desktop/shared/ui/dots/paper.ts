'use client';
// The one sheet of dotted paper all pages lie on. A page says which picture it
// wants (usePaper) and marks the words the dots must step aside for
// (`data-words`); a call can lay its own picture over the page's. Because the
// sheet stays, one picture turns into the next.
import { useEffect, useRef } from 'react';
import { appearance } from '@/shared/state/appearance';
import { isDark, onThemeChange } from '@/shared/state/theme';
import { dotsEngine, type DotsEngine } from './engine';
import { flatDots } from './flat';
import { gridFor, type Page, type Words } from './grid';
import { picture, type PictureName } from './pictures';

type Spot = readonly [number, number];
interface Wish {
  readonly picture: PictureName;
  /** Runs before each drawing: puts things in their place on the sheet, and says what must stay free. */
  readonly lay?: () => (Page & { readonly picture?: PictureName }) | undefined;
}

const wishes: { page?: Wish; call?: Wish } = {};
let host: HTMLElement | undefined;
let engine: DotsEngine | undefined;
let clicked: { at: Spot; when: number } | undefined;
/** While a panel glides: how wide the sheet will be when it stands. */
let gliding: number | undefined;
let frame = 0;

/** Room around words, in px. */
const [ASIDE, ABOVE] = [9, 3];
/** A change of page spreads out from a click this recent, in ms. */
const RECENT = 700;

/** By their place in the layout: a page still springing in is not measured mid-air. */
function marked(sheet: HTMLElement, within: Element = sheet): Words[] {
  return [...within.querySelectorAll<HTMLElement>('[data-words]')]
    .filter((el) => el.offsetWidth > 0)
    .map((el) => {
      let [x, y] = [0, 0];
      for (let at: Element | null = el; at instanceof HTMLElement && at !== sheet; at = at.offsetParent) {
        [x, y] = [x + at.offsetLeft, y + at.offsetTop];
      }
      return [x - ASIDE, y - ABOVE, x + el.offsetWidth + ASIDE, y + el.offsetHeight + ABOVE];
    });
}

function draw(from?: Spot): void {
  if (host === undefined || host.clientWidth === 0) return;
  const wish = wishes.call ?? wishes.page;
  const page = { words: marked(host), ...wish?.lay?.() };
  const name = appearance().dots === 'off' ? 'none' : (page.picture ?? wish?.picture ?? 'paper');
  const grid = gridFor(Math.max(host.clientWidth, gliding ?? 0), host.clientHeight, devicePixelRatio || 1);
  // The canvas stands on the sheet's middle; what was measured, on its edge.
  const out = (grid.width - host.clientWidth) / 2;
  const placed = out === 0 ? page : {
    ...page,
    words: page.words.map(([l, t, r, b]): Words => [l + out, t, r + out, b]),
    middle: page.middle === undefined ? undefined : page.middle + out,
  };
  engine?.show(picture(name, grid, !isDark(), placed), from && [from[0] + out, from[1]]);
}

export const paper = {
  /** To ring, ripple, follow and speak. Without a graphics card it only stands there. */
  get dots(): DotsEngine | undefined {
    return engine;
  },
  get host(): HTMLElement | undefined {
    return host;
  },
  /** The boxes of the marked words inside an element. */
  words: (within: Element): Words[] => (host === undefined ? [] : marked(host, within)),
  /** The middle of an element, on the sheet. */
  spot(el: Element): Spot {
    const [a, b] = [el.getBoundingClientRect(), host?.getBoundingClientRect() ?? { left: 0, top: 0 }];
    return [a.left + a.width / 2 - b.left, a.top + a.height / 2 - b.top];
  },
  /** Turn into what the page wants now, spreading out from `from`, else from the last click, else from below. */
  turn(from?: Spot): void {
    cancelAnimationFrame(frame);
    frame = requestAnimationFrame(() => {
      if (host === undefined) return;
      const [w, h] = [host.clientWidth, host.clientHeight];
      const click = clicked !== undefined && performance.now() - clicked.when < RECENT ? clicked.at : undefined;
      const [x, y] = from ?? click ?? [w / 2, h];
      draw([Math.min(w, Math.max(0, x)), Math.min(h, Math.max(0, y))]);
    });
  },
  /** Words moved or the sheet changed size: the same picture, laid out again. */
  fit(): void {
    if (gliding === undefined) draw();
  },
  /** A panel begins to glide and leaves the sheet `width` px wide, or, with
   * nothing, it stands. All dots are there from the first frame, and none are
   * laid out again on the way. A call lays itself out, so it goes on. */
  glide(width?: number): void {
    if (width === undefined && gliding === undefined) return;
    gliding = wishes.call === undefined ? width : undefined;
    draw();
  },
};

/** What a page wants behind it, for as long as it is there. */
export function usePaper(name: PictureName, lay?: Wish['lay'], slot: 'page' | 'call' = 'page'): void {
  const latest = useRef(lay);
  latest.current = lay;
  useEffect(() => {
    const wish: Wish = { picture: name, lay: () => latest.current?.() };
    wishes[slot] = wish;
    paper.turn();
    return () => {
      if (wishes[slot] === wish) wishes[slot] = undefined;
      paper.turn();
    };
  }, [name, slot]);
}

/** Presses on these are for them, not for the paper. */
const TAKEN = 'button,a,input,textarea,select,summary,label,p,li,pre,code,img,video,canvas,[role],[data-bubble]';

/** Covers `sheet` with dots until the returned function is called. */
export function layPaper(sheet: HTMLElement, still: boolean): () => void {
  const spot = (e: PointerEvent): Spot => {
    const b = sheet.getBoundingClientRect();
    return [e.clientX - b.left, e.clientY - b.top];
  };
  // A canvas gives out one drawing context in its life, so each start gets a new one.
  let canvas: HTMLCanvasElement;
  const fresh = () => {
    canvas = document.createElement('canvas');
    canvas.ariaHidden = 'true';
    canvas.className = 'pointer-events-none absolute inset-y-0 h-full';
    canvas.addEventListener('webglcontextlost', restart);
    sheet.prepend(canvas);
    return canvas;
  };
  const start = (flat = false) => {
    engine = flat ? undefined : dotsEngine(fresh(), still, () => {
      stop();
      start(true);
    });
    if (engine === undefined) {
      if (!flat) canvas.remove();
      engine = flatDots(fresh());
    }
    draw([sheet.clientWidth / 2, sheet.clientHeight]);
  };
  const stop = () => {
    canvas.removeEventListener('webglcontextlost', restart);
    engine?.stop();
    engine = undefined;
    canvas.remove();
  };
  // The graphics card drops its pictures when the driver restarts.
  const restart = () => {
    stop();
    start();
  };
  host = sheet;
  start();

  const gone = new AbortController();
  const on = { signal: gone.signal };
  sheet.addEventListener('pointermove', (e) => engine?.point(spot(e)), on);
  sheet.addEventListener('pointerleave', () => engine?.point(undefined), on);
  sheet.addEventListener('pointerdown', (e) => {
    if ((e.target as Element).closest(TAKEN) === null) engine?.pulse(spot(e));
  }, on);
  addEventListener('pointerdown', (e) => (clicked = { at: spot(e), when: performance.now() }), { ...on, capture: true });
  const sized = new ResizeObserver(() => paper.fit());
  sized.observe(sheet);
  // Words are as wide as their font, and on a first start that comes late.
  document.fonts.addEventListener('loadingdone', () => draw(), on);
  const themed = onThemeChange(() => paper.turn());
  return () => {
    gone.abort();
    sized.disconnect();
    themed();
    stop();
    if (host === sheet) host = undefined;
  };
}

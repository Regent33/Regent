// Regent virtual clock. Injected before any page script. Nothing in the page
// moves on real time: the renderer calls __regentSeek(ms) once per frame and
// the page sees exactly that moment.
(() => {
  if (window.__regentSeek) return;
  const EPOCH = 1767225600000; // 2026-01-01T00:00:00Z, so Date is repeatable
  const MAX_TIMERS_PER_SEEK = 10000;
  const realRaf = window.requestAnimationFrame.bind(window);
  // Real timers for the safety caps below: the virtual ones would never fire.
  const realSetTimeout = window.setTimeout.bind(window);
  const realClearTimeout = window.clearTimeout.bind(window);
  const RealDate = Date;
  let now = 0;
  let seq = 0;
  let rafSeq = 0;
  const timers = new Map(); // id -> {id, at, fn, args, every}
  let rafs = new Map(); // id -> callback
  const born = new WeakMap(); // animation or <video> -> virtual ms it was first seen

  Object.defineProperty(performance, 'now', { value: () => now, configurable: true });
  class VirtualDate extends RealDate {
    constructor(...a) {
      if (a.length === 0) super(EPOCH + now);
      else super(...a);
    }
    static now() {
      return EPOCH + now;
    }
  }
  window.Date = VirtualDate;

  // Math.random repeats: mulberry32 seeded from composition.json's `seed`
  // (the renderer sets __regentSeed first; 1 when nothing does).
  let seedState = Number.isInteger(window.__regentSeed) ? window.__regentSeed >>> 0 : 1;
  const mix = (s) => {
    let t = s;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return (t ^ (t >>> 14)) >>> 0;
  };
  Math.random = () => mix((seedState = (seedState + 0x6d2b79f5) >>> 0)) / 4294967296;
  // Read (no argument) or put back the draw state: page sound runs before
  // frame 0 in a video export only, and must not shift the frames' draws.
  window.__regentRandomState = (s) => (s === undefined ? seedState : (seedState = s >>> 0));
  // crypto.getRandomValues and randomUUID repeat too, from a stream of their own.
  let cryptoState = (seedState ^ 0x9e3779b9) >>> 0;
  crypto.getRandomValues = (arr) => {
    const bytes = new Uint8Array(arr.buffer, arr.byteOffset, arr.byteLength);
    for (let i = 0; i < bytes.length; i++) bytes[i] = mix((cryptoState = (cryptoState + 0x6d2b79f5) >>> 0)) & 255;
    return arr;
  };
  crypto.randomUUID = () => {
    const b = crypto.getRandomValues(new Uint8Array(16));
    b[6] = (b[6] & 15) | 64;
    b[8] = (b[8] & 63) | 128;
    const h = [...b].map((x) => x.toString(16).padStart(2, '0')).join('');
    return `${h.slice(0, 8)}-${h.slice(8, 12)}-${h.slice(12, 16)}-${h.slice(16, 20)}-${h.slice(20)}`;
  };

  // A canvas with no WebGL stays blank; say why instead of rendering nothing.
  const realGetContext = HTMLCanvasElement.prototype.getContext;
  let noWebgl = false;
  HTMLCanvasElement.prototype.getContext = function (type, ...rest) {
    const ctx = realGetContext.call(this, type, ...rest);
    if (!ctx && !noWebgl && /^(webgl2?|experimental-webgl)$/.test(type)) {
      noWebgl = true;
      reportError(new Error("this machine's browser has no WebGL, so this canvas stays blank"));
    }
    return ctx;
  };

  const addTimer = (fn, delay, args, every) => {
    if (typeof fn === 'string') {
      const src = fn;
      fn = () => (0, eval)(src);
    }
    const d = Math.max(0, Number(delay) || 0);
    const id = ++seq;
    timers.set(id, { id, at: now + (every ? Math.max(1, d) : d), fn, args, every: every ? Math.max(1, d) : 0 });
    return id;
  };
  window.setTimeout = (fn, delay, ...args) => addTimer(fn, delay, args, false);
  window.setInterval = (fn, delay, ...args) => addTimer(fn, delay, args, true);
  window.clearTimeout = window.clearInterval = (id) => void timers.delete(id);
  window.requestAnimationFrame = (cb) => {
    const id = ++rafSeq;
    rafs.set(id, cb);
    return id;
  };
  window.cancelAnimationFrame = (id) => void rafs.delete(id);

  // reportError is delivered asynchronously over CDP. Also reject the seek
  // that ran the failing callback so an export cannot finish ahead of it.
  let failure;
  const recordFailure = (e) => {
    failure ??= e instanceof Error ? e : new Error(String(e));
    reportError(e);
  };
  const guard = (fn) => {
    try {
      fn();
    } catch (e) {
      recordFailure(e);
    }
  };

  const videos = () => [...document.querySelectorAll('video')];

  // Everything not seen before began at `at`. Called with the moment the clock
  // stood at when it was made: 0 for what the page builds while loading, a
  // timer's own time for what that timer starts. So a first seek straight to
  // 5 s (scrubbing the preview) shows a load-time animation 5 s in, not at 0.
  function stamp(at) {
    for (const a of document.getAnimations()) if (!born.has(a)) born.set(a, at);
    for (const v of videos()) if (!born.has(v)) born.set(v, at);
  }

  // Timers due by `ms`, in time order.
  async function runTimers(ms) {
    for (let n = 0; n < MAX_TIMERS_PER_SEEK; n++) {
      let next = null;
      for (const t of timers.values()) {
        if (t.at <= ms && (!next || t.at < next.at || (t.at === next.at && t.id < next.id))) next = t;
      }
      if (!next) break;
      const at = next.at;
      now = Math.max(now, at);
      if (next.every) next.at += next.every;
      else timers.delete(next.id);
      guard(() => next.fn(...next.args));
      await null; // let promise continuations run before the next timer
      stamp(at);
    }
  }

  function settleAnimations(ms) {
    for (const a of document.getAnimations()) {
      // One that follows the scrolling has no time to be set to.
      if (a.timeline && a.timeline !== document.timeline) continue;
      a.pause();
      a.currentTime = ms - born.get(a);
    }
  }

  // Resolves true when one of `types` fires on `el`, false after `cap` ms.
  const once = (el, types, cap) =>
    new Promise((resolve) => {
      const done = (fired) => {
        realClearTimeout(timer);
        for (const t of types) el.removeEventListener(t, onEvent);
        resolve(fired);
      };
      const onEvent = () => done(true);
      const timer = realSetTimeout(() => done(false), cap);
      for (const t of types) el.addEventListener(t, onEvent);
    });

  const label = (v) =>
    v.currentSrc || v.getAttribute('src') || (v.id ? '#' + v.id : 'number ' + (videos().indexOf(v) + 1));
  const cannotLoad = (v) => `<video> ${label(v)} cannot load (blocked, missing or not a video)`;

  // After the load event: waits (real time) for every <video>'s metadata and
  // returns what is wrong with each one that will never have it.
  window.__regentVideoProblems = async () => {
    const problems = [];
    for (const v of videos()) {
      if (!v.getAttribute('src') && !v.querySelector('source')) {
        problems.push(`<video> ${label(v)} has no source`);
        continue;
      }
      // A <source> child reports its error on itself, so poll. NO_SOURCE is
      // also briefly true while a new src is being selected, so it only counts
      // once it has held for a quiet 250 ms.
      while (v.readyState < 1 && !v.error) {
        const fired = await once(v, ['loadedmetadata', 'error'], 250);
        if (!fired && v.networkState === HTMLMediaElement.NETWORK_NO_SOURCE) break;
      }
      if (v.readyState < 1) problems.push(cannotLoad(v));
    }
    return problems;
  };

  // A video that cannot load or seek fails the frame instead of costing 2 s
  // of real time on every frame and rendering blank.
  async function settleVideos(ms) {
    for (const v of videos()) {
      v.pause();
      if (v.readyState < 1 && !v.error) await once(v, ['loadedmetadata', 'error'], 2000);
      if (v.readyState < 1) throw new Error(cannotLoad(v));
      // data-from is the in-point, data-rate the speed (0.25 to 4), and
      // data-start the timeline second the in-point plays at (Regent.show sets
      // it to when it shows the clip; else the clip starts when first seen).
      // Before it the in-point holds. The extra 1 ms keeps float rounding off
      // the previous frame.
      const from = Math.max(0, Number(v.dataset.from) || 0);
      const rate = Math.min(4, Math.max(0.25, Number(v.dataset.rate) || 1));
      const start = Number(v.dataset.start);
      const at = v.dataset.start !== undefined && Number.isFinite(start) ? start * 1000 : born.get(v);
      let t = (rate * Math.max(0, ms - at)) / 1000;
      if (v.loop && v.duration > from) t %= v.duration - from;
      t += from + 0.001;
      if (Math.abs(v.currentTime - t) < 0.0005) continue;
      const seeked = once(v, ['seeked'], 2000);
      v.currentTime = t;
      if (!(await seeked)) throw new Error(`<video> ${label(v)} did not seek to ${t.toFixed(3)} s in 2 s`);
    }
  }

  window.__regentSeek = async (ms, capture = false) => {
    stamp(now); // made since the last seek, while the clock stood still
    await runTimers(ms);
    now = ms;
    const due = rafs;
    rafs = new Map();
    for (const cb of due.values()) guard(() => cb(ms));
    stamp(ms); // made by this frame's callbacks
    settleAnimations(ms);
    await settleVideos(ms);
    // A function gets seconds (any library: anime.js, Lottie, three.js...);
    // an object with GSAP's shape still gets pause() then seek(seconds).
    for (const tl of window.__regentTimelines || []) {
      try {
        if (typeof tl === 'function') await tl(ms / 1000);
        else {
          tl.pause();
          tl.seek(ms / 1000);
        }
      } catch (e) {
        recordFailure(e);
      }
    }
    if (failure) throw failure;
    // Page.captureScreenshot synchronizes with the compositor. A live
    // preview still needs its second animation frame before it acknowledges.
    await new Promise((r) => capture ? realRaf(r) : realRaf(() => realRaf(r)));
  };
})();

// Regent Create kit: small helpers every project gets (kit/regent.js).
// Everything here runs on standard browser animation (element.animate) and the
// page clock, which the renderer drives frame by frame, so what plays in the
// preview is exactly what is exported. Times are in seconds.
(() => {
  const EASE = {
    out: 'cubic-bezier(.2,.8,.2,1)',
    in: 'cubic-bezier(.6,0,.9,.4)',
    inOut: 'cubic-bezier(.7,0,.2,1)',
    back: 'cubic-bezier(.3,1.5,.5,1)',
    linear: 'linear',
  };
  const list = (target) =>
    typeof target === 'string'
      ? [...document.querySelectorAll(target)]
      : target instanceof Element
        ? [target]
        : [...(target || [])];

  // Regent.animate('.card', {opacity: [0, 1], transform: ['translateY(40px)', 'none']},
  //                {at: 0.5, for: 0.8, ease: 'out', stagger: 0.1})
  // `at` is when it starts, `for` how long it runs, `stagger` the gap between
  // one matched element and the next. The end state holds.
  function animate(target, keyframes, o = {}) {
    return list(target).map((el, i) =>
      el.animate(keyframes, {
        delay: ((o.at || 0) + i * (o.stagger || 0)) * 1000,
        duration: (o.for ?? 0.7) * 1000,
        easing: EASE[o.ease] || o.ease || EASE.out,
        iterations: o.repeat ?? 1,
        direction: o.direction || 'normal',
        fill: 'both',
      }),
    );
  }

  // Regent.show('#scene2', 3, 6): there from 3 s to 6 s (to the end when `to`
  // is left out), as a hard cut. A fourth number fades it in and out over so
  // many seconds, through whatever is behind it. For a dissolve keep this scene
  // that much longer and give the next one the number, and no end.
  // A <video> it shows (or holds) starts playing then: its data-from plays at
  // `from`, so a sound track with start_s = from and from_s = data-from stays
  // in step. A data-start the page set itself wins.
  function show(target, from, to, fade = 0) {
    for (const el of list(target)) {
      for (const v of el.matches('video') ? [el] : el.querySelectorAll('video')) {
        if (v.dataset.start === undefined) v.dataset.start = String(from);
      }
      el.animate([{ opacity: 0 }, { opacity: 1 }], {
        delay: from * 1000,
        duration: fade * 1000,
        fill: 'both',
      });
      if (to !== undefined) {
        el.animate([{ opacity: 1 }, { opacity: 0 }], {
          delay: (to - fade) * 1000,
          duration: fade * 1000,
          fill: 'forwards',
        });
      }
    }
  }

  // Regent.split('h1', 'word') wraps each word (or 'char') in a span and
  // returns the spans, ready for animate(..., {stagger}).
  function split(target, by = 'word') {
    const parts = [];
    for (const el of list(target)) {
      const text = el.textContent;
      el.setAttribute('aria-label', text);
      el.textContent = '';
      const pieces = by === 'char' ? [...text] : text.split(/(\s+)/);
      for (const piece of pieces) {
        if (piece === '') continue;
        if (/^\s+$/.test(piece)) {
          el.append(document.createTextNode(piece));
          continue;
        }
        const span = document.createElement('span');
        span.className = 'r-part';
        span.setAttribute('aria-hidden', 'true');
        span.textContent = piece;
        el.append(span);
        parts.push(span);
      }
    }
    return parts;
  }

  // Regent.count('#n', 0, 1200, {at: 1, for: 2, format: (v) => v.toLocaleString()})
  // counts a number up (or down) in the element's text.
  function count(target, from, to, o = {}) {
    const start = (o.at || 0) * 1000;
    const length = (o.for ?? 1.5) * 1000;
    const format = o.format || ((v) => String(Math.round(v)));
    const els = list(target);
    const frame = () => {
      const t = Math.min(1, Math.max(0, (performance.now() - start) / length));
      const eased = 1 - (1 - t) ** 3;
      for (const el of els) el.textContent = format(from + (to - from) * eased);
      // Never stops: scrubbing the preview backwards must count back down.
      requestAnimationFrame(frame);
    };
    frame();
  }

  // Regent.at(2.5, () => document.body.classList.add('night')) runs once at 2.5 s.
  // It is not undone when the preview is scrubbed back; prefer animate and show.
  const at = (seconds, run) => setTimeout(run, seconds * 1000);

  window.Regent = { animate, show, split, count, at, ease: EASE };
})();

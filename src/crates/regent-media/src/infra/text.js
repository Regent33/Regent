// Every piece of text on the page at this moment: its words, how large its
// letters are and the part of its box that shows, in composition pixels. Left
// out: what is (nearly) see-through, outside the frame or cut off by its own
// box, and what the page marks as decoration with aria-hidden. Regent.split
// hides its parts that way too, and those are words: .r-part.
(() => {
  const found = [];
  const range = document.createRange();
  const nodes = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
  for (let node; (node = nodes.nextNode()); ) {
    const own = node.parentElement;
    if (!node.data.trim() || own.closest('[aria-hidden="true"]:not(.r-part)')) continue;
    range.selectNodeContents(node);
    const r = range.getBoundingClientRect();
    let [left, top, right, bottom] = [r.left, r.top, r.right, r.bottom];
    const clip = (b) => {
      [left, top] = [Math.max(left, b.left), Math.max(top, b.top)];
      [right, bottom] = [Math.min(right, b.right), Math.min(bottom, b.bottom)];
    };
    clip({ left: 0, top: 0, right: innerWidth, bottom: innerHeight });
    let seen = 1;
    let scale = 1;
    for (let el = own; el; el = el.parentElement) {
      const s = getComputedStyle(el);
      seen *= s.visibility === 'visible' ? s.opacity : 0;
      const m = new DOMMatrix(s.transform === 'none' ? '' : s.transform);
      scale *= Math.sqrt(Math.abs(m.a * m.d - m.b * m.c)) * (parseFloat(s.scale) || 1);
      if (s.overflow !== 'visible' && s.display !== 'inline') clip(el.getBoundingClientRect());
    }
    // An SVG scales its text by its viewBox too.
    const svg = own.getScreenCTM?.();
    if (svg) scale = Math.sqrt(Math.abs(svg.a * svg.d - svg.b * svg.c));
    if (seen < 0.9 || right - left < 1 || bottom - top < 1) continue;
    const words = own.closest('[aria-label]')?.getAttribute('aria-label') || node.data;
    const px = parseFloat(getComputedStyle(own).fontSize) * scale;
    found.push({ words: words.trim().replace(/\s+/g, ' ').slice(0, 40), px, left, top, right, bottom });
  }
  return found;
})()

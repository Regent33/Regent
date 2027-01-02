// Put into a page that is tried out (`try_page.rs`), before its own scripts.
(() => {
  const said = [];
  const real = console.error;
  console.error = (...what) => {
    if (said.length < 50) said.push(what.map((one) => String(one?.stack ?? one).slice(0, 300)).join(' '));
    real.apply(console, what);
  };
  const seen = (el) => el.checkVisibility?.({ visibilityProperty: true }) ?? el.offsetParent !== null;
  const names = (el) =>
    [el.getAttribute('aria-label'), el.innerText, el.value, el.placeholder, el.title, el.getAttribute('alt'),
     el.labels?.[0]?.innerText].map((name) => name?.replace(/\s+/g, ' ').trim().toLowerCase()).filter(Boolean);
  const CONTROLS = 'button,a,input,select,textarea,summary,label,[role],[onclick],[tabindex],[contenteditable]';
  // A control by what it says, else anything by what it says, else a CSS selector.
  const find = (asked) => {
    const want = asked.replace(/\s+/g, ' ').trim().toLowerCase();
    const among = (list, fits) => [...list].filter((el) => seen(el) && names(el).some(fits)).sort(
      (a, b) => (a.innerText ?? '').length - (b.innerText ?? '').length)[0];
    const all = document.querySelectorAll('body *');
    let byRule;
    try { byRule = [...document.querySelectorAll(asked)].find(seen); } catch { /* not a selector */ }
    return among(document.querySelectorAll(CONTROLS), (name) => name === want) ?? byRule
      ?? among(all, (name) => name === want) ?? among(all, (name) => name.includes(want));
  };
  Object.defineProperty(window, '__regentTry', { value: {
    said: () => said.splice(0),
    place: (asked) => {
      const el = find(asked);
      if (!el) return { missing: [...document.querySelectorAll(CONTROLS)].filter(seen).map((one) => names(one)[0])
        .filter(Boolean).slice(0, 25) };
      el.scrollIntoView({ block: 'nearest', inline: 'nearest' });
      const box = el.getBoundingClientRect();
      const [x, y] = [box.x + box.width / 2, box.y + box.height / 2];
      const top = document.elementFromPoint(x, y);
      const covered = top && !el.contains(top) && !top.contains(el) && (top.id || names(top)[0] || top.tagName);
      return { x, y, covered: covered ? String(covered).slice(0, 60) : undefined };
    },
    // Two frames after what was just done, the page has drawn it.
    drawn: () => new Promise((done) => {
      const late = setTimeout(done, 1000);
      requestAnimationFrame(() => requestAnimationFrame(() => (clearTimeout(late), done())));
    }),
    text: () => (document.body?.innerText ?? '').replace(/\n{3,}/g, '\n\n').slice(0, 1500),
  } });
})();

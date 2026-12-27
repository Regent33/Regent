// Clicks a prototype's controls, one after another, and says which do nothing.
// Runs once in the page after its poster, on the renderer's clock. "Something"
// is anything a person could notice: the page changes or scrolls, a field
// changes, focus moves, or a timer or animation starts. Resolves to
// {dead: [names], thrown: ["name: message"], reload: [names], dialogs: bool}.
(async () => {
  const MOST = 120;
  const out = { dead: [], thrown: [], reload: [], dialogs: false };
  if (document.querySelector('canvas')) return out; // what it draws can't be read here
  let happened = false;
  let thrown;
  const mark = () => (happened = true);
  for (const name of ['setTimeout', 'setInterval', 'requestAnimationFrame']) {
    const real = window[name];
    window[name] = (...args) => (mark(), real(...args));
  }
  const animate = Element.prototype.animate;
  Element.prototype.animate = function (...args) {
    mark();
    return animate.apply(this, args);
  };
  // A real one would hold this page for ever, and the App's preview opens none.
  for (const name of ['alert', 'confirm', 'prompt']) window[name] = () => (mark(), (out.dialogs = true));
  window.open = () => (mark(), null);
  window.print = mark;
  let reloads = false;
  addEventListener('submit', (e) => {
    if (e.defaultPrevented) mark();
    else reloads = true;
    e.preventDefault();
  });
  addEventListener('invalid', mark, true);
  addEventListener('error', (e) => ((thrown = e.message), e.preventDefault()));
  addEventListener('unhandledrejection', (e) => ((thrown = String(e.reason?.message ?? e.reason)), e.preventDefault()));
  // Leaving the page would end the check.
  addEventListener('click', (e) => e.target.closest?.('a[href]:not([href^="#"])') && e.preventDefault());

  const seen = new MutationObserver(mark);
  seen.observe(document, { subtree: true, childList: true, attributes: true, characterData: true });
  const turn = () =>
    new Promise((done) => {
      const c = new MessageChannel();
      c.port1.onmessage = done;
      c.port2.postMessage(0);
    });
  const fields = () => [...document.querySelectorAll('input,select,textarea')].map((f) => `${f.value}${f.checked}`).join('|');
  const state = () => `${scrollX},${scrollY}|${fields()}`;
  const nameOf = (el) =>
    (el.getAttribute('aria-label') || el.innerText || el.title || el.value || el.id || el.tagName.toLowerCase())
      .replace(/\s+/g, ' ')
      .trim()
      .slice(0, 40);
  // A page that draws itself again makes new elements, so they go by name.
  const keyOf = (el) => `${el.tagName}|${nameOf(el)}|${el.closest('[data-screen]')?.getAttribute('data-screen')}`;
  const here = (el) => el.matches('[aria-current]:not([aria-current="false"]),[aria-selected="true"],[aria-pressed="true"],.active,.current,.selected');
  const target = (el) => {
    const href = el.getAttribute('href');
    return href?.length > 1 && href[0] === '#' && document.getElementById(decodeURIComponent(href.slice(1)));
  };
  const controls = () =>
    [...document.querySelectorAll('button,a[href^="#"],[role="button"],[role="tab"],[role="switch"],[onclick],input[type="submit"]')].filter(
      (el) => !el.disabled && el.checkVisibility({ visibilityProperty: true }) && !target(el),
    );
  const tryOut = async (el) => {
    await turn();
    happened = reloads = false;
    thrown = undefined;
    const before = state();
    const focus = document.activeElement;
    for (const type of ['pointerdown', 'mousedown', 'pointerup', 'mouseup']) {
      el.dispatchEvent(new (type[0] === 'p' ? PointerEvent : MouseEvent)(type, { bubbles: true, cancelable: true }));
    }
    el.click();
    await turn();
    await turn();
    return happened || state() !== before || document.activeElement !== focus;
  };
  const done = new Set();
  const quiet = new Map(); // key -> name: tried once, nothing happened
  while (done.size < MOST) {
    const el = controls().find((c) => !done.has(keyOf(c)));
    if (!el) break;
    const [key, name] = [keyOf(el), nameOf(el)];
    done.add(key);
    const current = here(el);
    const works = await tryOut(el);
    if (thrown) out.thrown.push(`${name}: ${thrown}`);
    else if (reloads) out.reload.push(name);
    else if (!works && !current) quiet.set(key, name);
  }
  // The tab already open does nothing either: ask again after the rest ran.
  for (const el of controls().filter((c) => quiet.has(keyOf(c)))) if (await tryOut(el)) quiet.delete(keyOf(el));
  out.dead = [...quiet.values()];
  return out;
})()

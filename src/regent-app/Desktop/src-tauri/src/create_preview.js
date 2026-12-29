// Regent Create preview: added first when the Create page loads a project with
// ?clock=1. A motion or a mockup gets the virtual clock before it: the page
// above drives that by message, so the preview shows exactly what an export
// renders at the same moment. A prototype has no such clock and runs by itself.
//   in:  {regent:"seek", ms}   move the page to that moment
//        {regent:"pause"}      accepted; the page stops sending seeks
//        {regent:"screen", name}  scroll a mockup or prototype screen into view
//   out: {regent:"ready", screens:[names]} once the page has loaded
//        {regent:"seeked", ms}  after each seek has painted
//        {regent:"at", screen}  the screen a prototype shows now
//        {regent:"error", message}
(() => {
  const tell = (message) => parent.postMessage(message, '*');
  // The frame's origin is nobody's, so the browser refuses to store anything
  // for it. A page that remembers a cart keeps it here until it is closed.
  for (const name of ['localStorage', 'sessionStorage']) {
    try {
      void window[name];
    } catch {
      const kept = new Map();
      const value = {
        getItem: (k) => kept.get(String(k)) ?? null,
        setItem: (k, v) => void kept.set(String(k), String(v)),
        removeItem: (k) => void kept.delete(String(k)),
        clear: () => kept.clear(),
        key: (i) => [...kept.keys()][i] ?? null,
        get length() {
          return kept.size;
        },
      };
      Object.defineProperty(window, name, { value, configurable: true });
    }
  }
  const screens = () => [...document.querySelectorAll('section[data-screen]')];
  addEventListener('message', (event) => {
    const data = event.data;
    if (event.source !== parent || !data || typeof data.regent !== 'string') return;
    if (data.regent === 'seek') {
      const ms = Number(data.ms);
      if (!Number.isFinite(ms) || ms < 0) return;
      Promise.resolve(window.__regentSeek?.(ms)).then(
        () => tell({ regent: 'seeked', ms }),
        (e) => tell({ regent: 'error', message: String((e && e.message) || e) }),
      );
    } else if (data.regent === 'screen') {
      const target = screens().find((s) => s.getAttribute('data-screen') === data.name);
      if (target) target.scrollIntoView({ block: 'start' });
    }
  });
  async function sound() {
    if (typeof window.__regentSound !== 'function') return;
    const random = window.__regentRandomState;
    const seed = random?.();
    try {
      const audio = await window.__regentSound();
      if (!(audio instanceof AudioBuffer) || audio.duration > 120 || audio.sampleRate > 48000) {
        throw new Error('Expected an AudioBuffer up to 120 seconds at 48 kHz or less.');
      }
      const channels = [audio.getChannelData(0).slice()];
      if (audio.numberOfChannels > 1) channels.push(audio.getChannelData(1).slice());
      parent.postMessage({ regent: 'sound', rate: audio.sampleRate, channels }, '*', channels.map(c => c.buffer));
    } catch (e) {
      tell({ regent: 'error', message: 'Sound preview failed. ' + String(e?.message || e) });
    } finally {
      if (random) random(seed);
    }
  }
  // Without the clock nothing else would tell of an error or of where a click led.
  const follow = () => {
    const seen = new IntersectionObserver(
      (all) => {
        const now = all.find((e) => e.isIntersecting)?.target;
        if (now) tell({ regent: 'at', screen: now.getAttribute('data-screen') || '' });
      },
      { threshold: 0.6 },
    );
    for (const s of screens()) seen.observe(s);
  };
  if (!window.__regentSeek) {
    addEventListener('error', (e) => tell({ regent: 'error', message: e.message }));
    addEventListener('unhandledrejection', (e) => tell({ regent: 'error', message: String(e.reason?.message ?? e.reason) }));
  }
  const ready = () => {
    tell({ regent: 'ready', screens: screens().map((s) => s.getAttribute('data-screen') || '') });
    if (!window.__regentSeek) follow();
    void sound();
  };
  if (document.readyState === 'complete') ready();
  else addEventListener('load', ready);
})();

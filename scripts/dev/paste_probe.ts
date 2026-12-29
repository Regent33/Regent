// The CDP half of paste_fixtures.ts: a minimal DevTools client for the app's
// WebView2 page, and the functions it runs INSIDE that page. Those are sent
// as their own source text (`fn.toString()`), so each must be self-contained:
// no imports, no outer variables.

/** What the in-page functions hang on `window` (types only — erased before
 * the source is serialized). */
interface ProbeWindow {
  __pasteChunks: string[];
  __pasteProbe?: { imageGets: number; restore: () => void };
  __TAURI_INTERNALS__: { invoke: (cmd: string, args?: { method?: string }, options?: unknown) => unknown };
}

export interface Pasted {
  readonly kind?: 'thumb' | 'name-chip' | 'timeout';
  readonly error?: string;
  readonly chipMs?: number;
  readonly paintMs?: number;
  readonly ratio?: number;
  readonly title?: string | null;
  /** A name chip that says "No preview" (a format the webview cannot show). */
  readonly noPreview?: boolean;
}

export interface Sent {
  readonly kind: 'picture' | 'error-card' | 'file-chip' | 'timeout';
  /** The first <img>'s box ratio, before it has decoded. */
  readonly reserved?: number;
  /** The loading placeholder's box ratio, when a frame caught it. */
  readonly placeholder?: number;
  readonly loaded?: number;
  /** The loaded picture's box height in px. */
  readonly height?: number;
  readonly ms?: number;
  readonly imageGets: number;
}

// ---- CDP ------------------------------------------------------------------

/** `target`: a URL substring picking the window, when the app has several. */
export async function connect(port: string, target?: string) {
  const targets = (await (await fetch(`http://127.0.0.1:${port}/json/list`)).json()) as {
    type: string;
    url: string;
    webSocketDebuggerUrl: string;
  }[];
  const page = targets.find(
    (t) => t.type === 'page' && !t.url.startsWith('devtools:') && (target === undefined || t.url.includes(target)),
  );
  if (page === undefined) throw new Error(`no page target on CDP port ${port}`);
  const ws = new WebSocket(page.webSocketDebuggerUrl);
  await new Promise((resolve, reject) => {
    ws.onopen = resolve;
    ws.onerror = reject;
  });
  let next = 0;
  // biome-ignore lint/suspicious/noExplicitAny: CDP replies are untyped JSON.
  const pending = new Map<number, (msg: { result?: any; error?: unknown }) => void>();
  ws.onmessage = (event) => {
    const msg = JSON.parse(String(event.data));
    pending.get(msg.id)?.(msg);
    pending.delete(msg.id);
  };
  const send = (method: string, params: object = {}) =>
    // biome-ignore lint/suspicious/noExplicitAny: CDP replies are untyped JSON.
    new Promise<any>((resolve, reject) => {
      const id = ++next;
      pending.set(id, (msg) => (msg.error ? reject(new Error(JSON.stringify(msg.error))) : resolve(msg.result)));
      ws.send(JSON.stringify({ id, method, params }));
    });
  /** Run `fn(...fnArgs)` in the page and return its (JSON) value. */
  // biome-ignore lint/suspicious/noExplicitAny: any page function, any arguments.
  const call = async <T>(fn: (...a: any[]) => unknown, ...fnArgs: unknown[]): Promise<T> => {
    const expression = `(${fn.toString()})(...${JSON.stringify(fnArgs)})`;
    const out = await send('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true });
    if (out.exceptionDetails) throw new Error(JSON.stringify(out.exceptionDetails));
    return out.result.value as T;
  };
  return { send, call, close: () => ws.close() };
}

// ---- In-page functions (serialized with toString — keep them self-contained)

/** Count `image.get` round trips: every deacon call goes through this hook. */
export function installCounter(): void {
  const w = window as unknown as ProbeWindow;
  if (w.__pasteProbe) return;
  const internals = w.__TAURI_INTERNALS__;
  const original = internals.invoke;
  const probe = {
    imageGets: 0,
    // Put the app's own invoke back: the patch must not outlive the probe.
    restore: () => {
      internals.invoke = original;
      delete w.__pasteProbe;
    },
  };
  w.__pasteProbe = probe;
  internals.invoke = function (this: unknown, cmd, a, o) {
    if (cmd === 'deacon_request' && a?.method === 'image.get') probe.imageGets++;
    return original.call(this, cmd, a, o);
  };
}

/** Undo `installCounter`: the app's `invoke` is its own again. */
export function removeCounter(): void {
  (window as unknown as ProbeWindow).__pasteProbe?.restore();
}

export async function paste(name: string, mime: string, timeoutMs: number): Promise<Pasted> {
  const w = window as unknown as ProbeWindow;
  const bin = atob(w.__pasteChunks.join(''));
  w.__pasteChunks = [];
  const bytes = new Uint8Array(bin.length);
  for (let i = 0; i < bin.length; i++) bytes[i] = bin.charCodeAt(i);
  const transfer = new DataTransfer();
  transfer.items.add(new File([bytes], name, { type: mime }));
  const area = document.querySelector('textarea');
  if (area === null) return { error: 'no composer textarea on this page' };
  area.focus();
  const frame = () => new Promise((r) => requestAnimationFrame(r));
  const t0 = performance.now();
  area.dispatchEvent(new ClipboardEvent('paste', { clipboardData: transfer, bubbles: true, cancelable: true }));
  let chipMs: number | undefined;
  while (performance.now() - t0 < timeoutMs) {
    await frame();
    // Chips are titled with the plain file name (the staging id is hidden).
    const chip = document.querySelector(`span[title="${name}"]`);
    if (chip === null) continue;
    chipMs ??= performance.now() - t0;
    const img = chip.querySelector('img');
    if (img?.complete && img.naturalWidth > 0) {
      await frame();
      const box = img.getBoundingClientRect();
      return { kind: 'thumb', chipMs, paintMs: performance.now() - t0, ratio: box.width / box.height, title: chip.getAttribute('title') };
    }
    if (chip.querySelector('.truncate')) {
      const noPreview = (chip.textContent ?? '').includes('No preview');
      return { kind: 'name-chip', chipMs, title: chip.getAttribute('title'), noPreview };
    }
  }
  return { kind: 'timeout', chipMs };
}

export async function sendAndMeasure(title: string, timeoutMs: number): Promise<Sent> {
  const probe = (window as unknown as ProbeWindow).__pasteProbe ?? { imageGets: 0 };
  let placeholder: number | undefined;
  const before = probe.imageGets;
  const frame = () => new Promise((r) => requestAnimationFrame(r));
  const area = document.querySelector('textarea');
  area?.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true, cancelable: true }));
  const t0 = performance.now();
  let reserved: number | undefined;
  while (performance.now() - t0 < timeoutMs) {
    await frame();
    // The newest row with this name: an earlier run may have left others.
    const li = [...document.querySelectorAll(`li[title="${title}"]`)].at(-1) ?? null;
    if (li === null) continue;
    if (li.querySelector('code')) return { kind: 'error-card', imageGets: probe.imageGets - before };
    const img = li.querySelector('img');
    if (img === null) {
      // The loading slot: its box is what a late picture must not change.
      const slot = li.querySelector('[role="status"]');
      if (slot !== null && placeholder === undefined) {
        const slotBox = slot.getBoundingClientRect();
        placeholder = slotBox.width / slotBox.height;
      }
      if (li.querySelector('svg')) return { kind: 'file-chip', imageGets: probe.imageGets - before };
      continue;
    }
    const box = img.getBoundingClientRect();
    reserved ??= box.width / box.height;
    if (img.complete && img.naturalWidth > 0) {
      return {
        kind: 'picture',
        reserved,
        placeholder,
        loaded: box.width / box.height,
        height: box.height,
        ms: performance.now() - t0,
        imageGets: probe.imageGets - before,
      };
    }
  }
  return { kind: 'timeout', reserved, placeholder, imageGets: probe.imageGets - before };
}

/** Stamp a theme the way the app does (data-theme on <html>), wait two
 * frames for it to paint, and return the previous value to restore. */
export async function setTheme(theme: string | null): Promise<string | null> {
  const root = document.documentElement;
  const was = root.getAttribute('data-theme');
  if (theme === null) root.removeAttribute('data-theme');
  else root.setAttribute('data-theme', theme);
  for (let i = 0; i < 2; i++) await new Promise((r) => requestAnimationFrame(r));
  return was;
}

export function removeChip(title: string): void {
  document.querySelector(`span[title="${title}"] button`)?.dispatchEvent(new MouseEvent('click', { bubbles: true }));
}

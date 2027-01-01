// Walks through a window made of a web page (Regent Setup, Regent's App), as a
// person would: finds a button by its words and clicks where it is.
//   bun screens.ts <debugging port> click "Set up Regent" wait "Continue" shot 01.png
//   wait "words" [seconds]   until they are on the page      gone "words"
//   click "words"            where "words": its middle, for tools that only have a mouse
//   type "words"  replace "words" (all of the field one is in)  press Tab  shot <file>    say: all the words on the page
//   size 880x620            the window's, for a browser that shows a preview
const [port, ...todo] = process.argv.slice(2);
const sleep = (ms: number) => new Promise((done) => setTimeout(done, ms));

async function page(): Promise<string> {
  for (let i = 0; i < 120; i++) {
    const all = await fetch(`http://127.0.0.1:${port}/json`).then((r) => r.json(), () => []);
    const main = all.find((t: { type: string; url: string }) => t.type === "page" && /localhost|tauri/.test(t.url));
    if (main) return main.webSocketDebuggerUrl;
    await sleep(500);
  }
  throw new Error("no window to look into");
}

const socket = new WebSocket(await page());
await new Promise((open) => (socket.onopen = open));
let last = 0;
const waiting = new Map<number, (answer: any) => void>();
socket.onmessage = ({ data }) => {
  const answer = JSON.parse(String(data));
  waiting.get(answer.id)?.(answer);
  waiting.delete(answer.id);
};
const ask = (method: string, params = {}) =>
  new Promise<any>((done) => {
    waiting.set(++last, done);
    socket.send(JSON.stringify({ id: last, method, params }));
  });
const run = async (expression: string) => (await ask("Runtime.evaluate", { expression, returnByValue: true })).result?.result?.value;

/** The middle of the smallest thing one can press that says this. */
const middle = (words: string) =>
  run(`(() => {
    const says = (e) => (e.innerText || e.ariaLabel || '').trim();
    const seen = [...document.querySelectorAll('button,a,[role=button],[role=switch],input,label')]
      .filter((e) => e.offsetWidth && !e.disabled && (says(e) + ' ' + (e.ariaLabel ?? '')).includes(${JSON.stringify(words)}))
      .sort((a, b) => says(a).length - says(b).length)[0];
    if (!seen) return null;
    const b = seen.getBoundingClientRect();
    return [Math.round(b.left + b.width / 2), Math.round(b.top + b.height / 2)];
  })()`);
const there = (words: string) => run(`document.body.innerText.includes(${JSON.stringify(words)})`);
const until = async (what: string, seconds: number, right: () => Promise<boolean>) => {
  for (let i = 0; i < seconds * 4; i++) {
    if (await right()) return;
    await sleep(250);
  }
  console.log(await run("document.body.innerText"));
  throw new Error(`${what}: not after ${seconds} seconds`);
};
const mouse = (type: string, [x, y]: [number, number]) =>
  ask("Input.dispatchMouseEvent", { type, x, y, button: "left", clickCount: 1 });

for (let at = 0; at < todo.length; ) {
  const what = todo[at++]!;
  const more = what === "say" ? "" : todo[at++]!;
  if (what === "wait" || what === "gone") {
    const seconds = /^\d+$/.test(todo[at] ?? "") ? Number(todo[at++]) : 30;
    await until(`${what} "${more}"`, seconds, async () => (await there(more)) === (what === "wait"));
  } else if (what === "click") {
    await until(`click "${more}"`, 20, async () => (await middle(more)) != null);
    await sleep(700); // screens slide in
    const spot = await middle(more);
    for (const type of ["mouseMoved", "mousePressed", "mouseReleased"]) await mouse(type, spot);
  } else if (what === "where") console.log(more, JSON.stringify(await middle(more)));
  else if (what === "replace") {
    await run("document.activeElement.select()");
    await ask("Input.insertText", { text: more });
  } else if (what === "type") await ask("Input.insertText", { text: more });
  else if (what === "press") {
    const number = { Tab: 9, Enter: 13, Escape: 27 }[more];
    const button = { key: more, code: more, windowsVirtualKeyCode: number, ...(more === "Enter" && { text: "\r" }) };
    await ask("Input.dispatchKeyEvent", { type: more === "Enter" ? "keyDown" : "rawKeyDown", ...button });
    await ask("Input.dispatchKeyEvent", { type: "keyUp", ...button });
  } else if (what === "shot") {
    await sleep(1200);
    const { result } = await ask("Page.captureScreenshot", { format: "png" });
    await Bun.write(more, Buffer.from(result.data, "base64"));
  } else if (what === "size") {
    const [width, height] = more.split("x").map(Number);
    await ask("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: 1, mobile: false });
    await sleep(800);
  } else if (what === "say") console.log(await run("document.body.innerText"));
  else throw new Error(`"${what}" is nothing I can do`);
}
process.exit(0);

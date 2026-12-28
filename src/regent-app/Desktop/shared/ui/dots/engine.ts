'use client';
// The dots behind the pages, drawn by the graphics card. Each cell of one grid
// holds a dot that grows or shrinks from what it was to what the next picture
// needs, so any picture can turn into any other. Everything that moves (the
// change, the pointer, the eyes, the wave while Regent works) happens in the
// shader (shader.ts); this file only sends sizes when the picture changes, and stops
// drawing when nothing moves.
import { paperStep, type Picture } from './grid';
import { UNIFORMS, dotsProgram, drawnAt, noCard } from './shader';

const TURN_MS = 900;

export interface DotsEngine {
  /** Turn into `next`, starting from the point `from` and spreading out. With no
   * `from` only the room changed: whatever is turning goes on turning. */
  show(next: Picture, from?: readonly [number, number]): void;
  /** The pointer, or undefined when it left. The eyes follow it. */
  point(at: readonly [number, number] | undefined): void;
  /** Look somewhere else than the pointer (the text being typed). */
  watch(at: readonly [number, number] | undefined): void;
  /** How busy, 0 to 1: rings run out from `source`. A voice can drive it. */
  work(level: number, source?: readonly [number, number]): void;
  /** His mouth: 0 closed, 1 as drawn, a bit more for a loud "a". Undefined: back to his smile. */
  speak(open: number | undefined): void;
  /** The hand pulls the paper along (the knowledge graph). */
  move(dx: number, dy: number): void;
  /** One ring that runs out over the page, from a click or a sent message. */
  pulse(from: readonly [number, number]): void;
  stop(): void;
}

/** `blank`: the card takes everything and shows nothing (GitHub's Macs). */
export function dotsEngine(canvas: HTMLCanvasElement, still: boolean, blank: () => void): DotsEngine | undefined {
  const gl = canvas.getContext('webgl', { premultipliedAlpha: true, antialias: false, powerPreference: 'low-power' });
  if (gl === null) return noCard('this window has no WebGL');
  const program = dotsProgram(gl);
  if (program === undefined) return undefined;
  gl.useProgram(program);
  gl.enable(gl.BLEND);
  gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
  const at = Object.fromEntries(UNIFORMS.map((name) => [name, gl.getUniformLocation(program, name)])) as Record<
    (typeof UNIFORMS)[number], WebGLUniformLocation | null>;
  const buffer = gl.createBuffer();
  gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
  ['spot', 'was', 'will', 'wait', 'lens'].forEach((name, i) => {
    const spot = gl.getAttribLocation(program, name);
    gl.enableVertexAttribArray(spot);
    gl.vertexAttribPointer(spot, i === 0 ? 2 : 1, gl.FLOAT, false, 24, i === 0 ? 0 : 4 + i * 4);
  });

  let picture: Picture | undefined;
  let shift: [number, number] = [0, 0];
  let cells = new Float32Array(0); // x, y, was, will, wait, lens for each cell
  let began = 0;
  let turn = 1;
  let frame = 0;
  let last = 0;
  let mouse: readonly [number, number] | undefined;
  let watched: readonly [number, number] | undefined;
  const now = { near: 0, work: 0, x: 0, y: 0, lid: 1, mx: -999, my: -999, clock: 0, open: 1 };
  let mouth: number | undefined;
  let working = 0;
  let source: readonly [number, number] | undefined;
  let rang = { at: [0, 0] as readonly [number, number], when: -9e9 };
  let eyes: [number, number] = [0, 0];
  let eyeAt: NonNullable<Picture['eyes']> = [[0, 0], [0, 0]];
  let blinkAt = performance.now() + 3200;
  // The first whole picture is looked at once, and must come at all.
  const looked = window.setInterval(() => {
    if (picture !== undefined && !document.hidden) givesUp('no picture came');
  }, 4000);
  const givesUp = (why: string) => {
    clearInterval(looked);
    noCard(`${why} (${gl.isContextLost() ? 'its context is lost' : gl.getParameter(gl.RENDERER)}, error ${gl.getError()})`);
    blank();
  };
  let seen = false;
  /** Whether the biggest dot is where it should be. */
  const shows = () => {
    let big = 0;
    for (let o = 0; o < cells.length; o += 6) if (cells[o + 3]! > cells[big + 3]! && cells[o + 5] === 0) big = o;
    if (!(cells[big + 3]! > 0.5)) return true;
    const [x, y] = [(cells[big]! + shift[0]) * canvas.width, (cells[big + 1]! + shift[1]) * canvas.height];
    return drawnAt(gl, Math.round(x / picture!.grid.width), canvas.height - Math.round(y / picture!.grid.height));
  };

  const eased = (i: number) => {
    const k = Math.min(1, Math.max(0, (turn - cells[i + 4]! * 0.55) / 0.45));
    return cells[i + 2]! + (cells[i + 3]! - cells[i + 2]!) * (1 - (1 - k) ** 3);
  };

  const draw = (time: number) => {
    frame = 0;
    if (picture === undefined) return;
    const { grid } = picture;
    const dt = Math.min(50, time - (last || time - 16));
    last = time;
    const toward = (from: number, to: number, ms: number) => to + (from - to) * Math.exp(-dt / ms);
    turn = still ? 1 : Math.min(1, (time - began) / TURN_MS);
    now.near = toward(now.near, mouse === undefined || still ? 0 : 1, 110);
    now.work = toward(now.work, still ? 0 : working, 150);
    if (picture.mouth !== undefined && !still && (mouth !== undefined || Math.abs(now.open - 1) > 0.002)) {
      now.open = toward(now.open, mouth ?? 1, 52);
      if (mouth === undefined && Math.abs(now.open - 1) < 0.01) now.open = 1;
      const sizes = picture.mouth.sizes(now.open);
      picture.mouth.cells.forEach((cell, i) => (cells[cell * 6 + 2] = cells[cell * 6 + 3] = sizes[i]!));
      const [first, last] = [picture.mouth.cells[0]! * 6, (picture.mouth.cells.at(-1)! + 1) * 6];
      gl.bufferSubData(gl.ARRAY_BUFFER, first * 4, cells.subarray(first, last));
    }
    now.clock += (dt / 1000) * Math.min(1, now.work * 2);
    if (mouse !== undefined) [now.mx, now.my] = [toward(now.mx, mouse[0], 45), toward(now.my, mouse[1], 45)];
    // The eyes: toward the text being typed, else the pointer, else as drawn.
    const target = still ? undefined : (watched ?? mouse);
    let [x, y] = [1.6, -0.4];
    if (target !== undefined && picture.eyes !== undefined) {
      const [a, b] = picture.eyes;
      const [dx, dy] = [target[0] - (a[0] + b[0]) / 2, target[1] - (a[1] + b[1]) / 2];
      const far = Math.hypot(dx, dy) + 90;
      [x, y] = [(dx / far) * 3.3, (dy / far) * 2.1];
    }
    [now.x, now.y] = [toward(now.x, x, 70), toward(now.y, y, 70)];
    const shut = time - blinkAt;
    if (shut > 240) blinkAt = time + 2600 + Math.random() * 4200;
    now.lid = shut > 0 && shut < 240 ? Math.abs(shut / 120 - 1) : 1;

    const [w, h] = [Math.round(grid.width * grid.dpr), Math.round(grid.height * grid.dpr)];
    if (canvas.width !== w || canvas.height !== h) {
      [canvas.width, canvas.height] = [w, h];
      // On the sheet's middle, as every picture: a sheet that grows never stretches the dots.
      Object.assign(canvas.style, { width: `${grid.width}px`, left: `calc(50% - ${grid.width / 2}px)` });
    }
    gl.viewport(0, 0, w, h);
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT);
    gl.uniform2f(at.shift, ...shift);
    gl.uniform2f(at.size, grid.width, grid.height);
    gl.uniform2f(at.mouse, now.mx, now.my);
    gl.uniform2f(at.look, now.x, now.y);
    gl.uniform2f(at.eyeA, ...eyeAt[0]);
    gl.uniform2f(at.eyeB, ...eyeAt[1]);
    gl.uniform2f(at.source, ...(source ?? ([grid.width / 2, grid.height - 60] as const)));
    gl.uniform2f(at.eyes, ...eyes);
    const age = still ? 1 : Math.min(1, (time - rang.when) / 1000);
    gl.uniform3f(at.pulse, rang.at[0], rang.at[1], age);
    gl.uniform1f(at.dpr, grid.dpr);
    gl.uniform1f(at.pitch, grid.pitch);
    gl.uniform1f(at.turn, turn);
    gl.uniform1f(at.near, now.near);
    gl.uniform1f(at.work, now.work);
    gl.uniform1f(at.clock, now.clock);
    gl.uniform1f(at.lid, now.lid);
    gl.uniform1f(at.ink, picture.ink ? 1 : 0);
    gl.uniform3f(at.color, ...picture.color);
    gl.drawArrays(gl.POINTS, 0, cells.length / 6);
    if (!seen && turn === 1) {
      seen = true;
      clearInterval(looked);
      if (!shows()) return givesUp('it draws nothing');
    }

    const moving = turn < 1 || age < 1 || now.work > 0.004 || working > 0 || now.open !== 1 || mouth !== undefined || Math.abs(now.near - (mouse && !still ? 1 : 0)) > 0.004 ||
      Math.abs(now.x - x) + Math.abs(now.y - y) > 0.01 || shut > 0 ||
      (mouse !== undefined && Math.abs(now.mx - mouse[0]) + Math.abs(now.my - mouse[1]) > 0.3);
    if (moving && !still) go();
    else last = 0;
  };
  const go = () => {
    if (frame === 0 && !document.hidden) frame = requestAnimationFrame(draw);
  };
  const blinking = still ? 0 : window.setInterval(() => {
    if (picture?.eyes === undefined || document.hidden || frame !== 0 || turn < 1) return;
    if (performance.now() > blinkAt) {
      blinkAt = performance.now();
      go();
    }
  }, 700);
  document.addEventListener('visibilitychange', go);

  return {
    show(next, from) {
      const { cols, rows, pitch, left, top, width, height } = next.grid;
      // Every picture stands on the middle column, so a wider page keeps its dots.
      const old = picture !== undefined && picture.grid.rows === rows && picture.grid.pitch === pitch ? picture : undefined;
      const aside = old === undefined ? 0 : (old.grid.cols >> 1) - (cols >> 1);
      const goOn = from === undefined;
      const [fx, fy] = from ?? [width / 2, height];
      // The eyes stay where they were until the old picture is gone.
      if (!goOn || picture === undefined) eyes = [Number((old ?? picture ?? next).eyes !== undefined), Number(next.eyes !== undefined)];
      // Laid out again with a face it didn't have: he had no eyes (2026-12-27).
      else eyes[1] = Number(next.eyes !== undefined);
      eyeAt = next.eyes ?? eyeAt;
      const lens = next.lens;
      const fresh = new Float32Array(cols * rows * 6);
      const far = Math.hypot(Math.max(fx, width - fx), Math.max(fy, height - fy));
      for (let j = 0, n = 0; j < rows; j++) {
        for (let i = 0; i < cols; i++, n++) {
          const [x, y] = [left + (i + 0.5) * pitch, top + (j + 0.5) * pitch];
          const o = old === undefined || i + aside < 0 || i + aside >= old.grid.cols ? -1 : (j * old.grid.cols + i + aside) * 6;
          const size = next.radii[n]!;
          const was = o >= 0 ? (goOn ? cells[o + 2]! : eased(o)) : picture === undefined ? 0 : size;
          const wait = goOn && o >= 0 ? cells[o + 4]! : Math.hypot(x - fx, y - fy) / far;
          fresh.set([x, y, was, size, wait, lens?.[n] || (o >= 0 ? cells[o + 5]! : 0)], n * 6);
        }
      }
      cells = fresh;
      picture = next;
      shift = [0, 0];
      if (!goOn) [began, turn] = [performance.now(), 0];
      gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
      gl.bufferData(gl.ARRAY_BUFFER, cells, gl.DYNAMIC_DRAW);
      go();
    },
    point(to) {
      if (to !== undefined && mouse === undefined) [now.mx, now.my] = to;
      mouse = to;
      go();
    },
    speak(open) {
      mouth = open;
      go();
    },
    watch(to) {
      watched = to;
      go();
    },
    work(level, from) {
      working = level;
      source = from;
      go();
    },
    move(dx, dy) {
      if (picture === undefined) return;
      // The pattern repeats, so half a step to either side is far enough.
      const step = paperStep(picture.grid) * picture.grid.pitch;
      shift = [shift[0] + dx, shift[1] + dy].map((v) => v - Math.round(v / step) * step) as [number, number];
      go();
    },
    pulse(from) {
      rang = { at: from, when: performance.now() };
      go();
    },
    stop() {
      cancelAnimationFrame(frame);
      window.clearInterval(blinking);
      window.clearInterval(looked);
      document.removeEventListener('visibilitychange', go);
      gl.getExtension('WEBGL_lose_context')?.loseContext();
    },
  };
}

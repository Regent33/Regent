// A scene you can turn, with the mouse or the arrow keys. Until it is touched it
// sways a little, so one sees that it is a body.
import { colorsOf, whileInSight } from '../alive';
import type { Scene } from './scene';
import { type Look, paint } from './view';

const STEP: Record<string, readonly [number, number]> = { ArrowLeft: [-0.16, 0], ArrowRight: [0.16, 0], ArrowUp: [0, -0.12], ArrowDown: [0, 0.12] };
/** Between two pictures, in ms: while it only sways, and while it is turned. */
const [CALM, LIVELY] = [32, 8];

export interface Living {
  /** The same scene, grown or changed. */
  update(next: Scene): void;
  zoom(k: number): void;
  stop(): void;
}

export function live(canvas: HTMLCanvasElement, first: Scene, still: boolean): Living {
  let scene = first;
  const look: Look = { yaw: scene.yaw, pitch: scene.pitch };
  const speed = { yaw: 0, pitch: 0 };
  let held: number | undefined;
  let [touched, dirty, near] = [false, true, 1];
  let [last, start] = [0, 0];
  const colors = colorsOf(canvas, () => (dirty = true));
  const tick = (now: number) => {
    start ||= now;
    const t = (now - start) / 1000;
    const swell = still ? 1 : Math.min(1, t / 0.9);
    const rolls = Math.abs(speed.yaw) + Math.abs(speed.pitch) > 0.01;
    const quick = held !== undefined || rolls || swell < 1;
    const moves = !still && (!touched || scene.move !== undefined);
    if (!dirty && !quick && !moves) return;
    if (!dirty && now - last < (quick ? LIVELY : CALM)) return;
    const dt = Math.min(0.05, (now - last) / 1000);
    [last, dirty] = [now, false];
    if (held === undefined) {
      look.yaw += speed.yaw * dt;
      look.pitch += speed.pitch * dt;
      const slow = Math.exp(-dt * 3.2);
      speed.yaw *= slow;
      speed.pitch *= slow;
      if (!touched && !still) look.yaw = scene.yaw + 0.32 * Math.sin(t * 0.42);
    }
    look.pitch = Math.max(-1.45, Math.min(1.45, look.pitch));
    paint(canvas, scene.move === undefined ? scene : { ...scene, ...scene.move(still ? 0 : t) }, look, colors.now, swell, near);
  };
  const sight = whileInSight(canvas, tick);
  const down = (e: PointerEvent) => {
    held = e.pointerId;
    touched = true;
    speed.yaw = speed.pitch = 0;
    canvas.setPointerCapture(e.pointerId);
    e.stopPropagation();
  };
  const drag = (e: PointerEvent) => {
    if (held !== e.pointerId) return;
    const [a, b] = [e.movementX * 0.0085, e.movementY * 0.0085];
    look.yaw += a;
    look.pitch += b;
    speed.yaw = speed.yaw * 0.6 + a * 24;
    speed.pitch = speed.pitch * 0.6 + b * 24;
    dirty = true;
  };
  const up = (e: PointerEvent) => {
    if (held !== e.pointerId) return;
    held = undefined;
    if (still) speed.yaw = speed.pitch = 0;
  };
  const press = (e: KeyboardEvent) => {
    const { key: name } = e;
    const step = STEP[name];
    if (name === 'Home') Object.assign(look, { yaw: scene.yaw, pitch: scene.pitch });
    else if (step !== undefined) Object.assign(look, { yaw: look.yaw + step[0], pitch: look.pitch + step[1] });
    else return;
    e.preventDefault();
    e.stopPropagation();
    speed.yaw = speed.pitch = 0;
    touched = dirty = true;
  };
  const ears = [['pointerdown', down], ['pointermove', drag], ['pointerup', up], ['pointercancel', up], ['keydown', press]] as unknown as readonly [string, EventListener][];
  for (const [name, does] of ears) canvas.addEventListener(name, does);
  const sized = new ResizeObserver(() => (dirty = true));
  sized.observe(canvas);
  return {
    update: (next) => { scene = next; dirty = true; },
    zoom: (k) => { near = k; dirty = true; },
    stop() {
      sight();
      sized.disconnect();
      colors.stop();
      for (const [name, does] of ears) canvas.removeEventListener(name, does);
    },
  };
}

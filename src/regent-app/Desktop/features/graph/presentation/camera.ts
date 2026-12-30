// Pan/zoom camera math for the graph canvas — pure, no DOM. The transform is
// `screen = world * k + offset`; `offset` is the pan in CSS px, `k` the zoom.
// Kept separate from GraphCanvas so the screen↔world round-trip is unit-tested.

export interface Camera {
  readonly x: number;
  readonly y: number;
  readonly k: number;
}

export const K_MIN = 0.08;
export const K_MAX = 5;

export const clampK = (k: number): number => Math.min(K_MAX, Math.max(K_MIN, k));

export interface Point {
  readonly x: number;
  readonly y: number;
}

export function screenToWorld(cam: Camera, sx: number, sy: number): Point {
  return { x: (sx - cam.x) / cam.k, y: (sy - cam.y) / cam.k };
}

export function worldToScreen(cam: Camera, wx: number, wy: number): Point {
  return { x: wx * cam.k + cam.x, y: wy * cam.k + cam.y };
}

/** Zoom by `factor` while keeping the world point under (sx,sy) pinned to the
 * cursor — the standard zoom-toward-pointer behaviour. */
export function zoomAt(cam: Camera, sx: number, sy: number, factor: number): Camera {
  const k = clampK(cam.k * factor);
  const world = screenToWorld(cam, sx, sy);
  return { k, x: sx - world.x * k, y: sy - world.y * k };
}

/** Space along each side the picture should stay out of: the title above, a
 * panel to the right. */
export interface Insets {
  readonly top: number;
  readonly right: number;
  readonly bottom: number;
  readonly left: number;
}

/** Centre of the part of a w by h view the insets leave free. */
export function freeCenter(w: number, h: number, inset: Insets): Point {
  return { x: (inset.left + w - inset.right) / 2, y: (inset.top + h - inset.bottom) / 2 };
}

/** Frame a set of world points in the free part of a w by h view. Never closer
 * than `maxK`, so five memories do not fill the page with five huge dots. */
export function fitToContent(
  points: readonly Point[],
  w: number,
  h: number,
  inset: Insets,
  maxK: number,
): Camera {
  const at = freeCenter(w, h, inset);
  let minX = Infinity, minY = Infinity, maxX = -Infinity, maxY = -Infinity;
  for (const p of points) {
    if (p.x < minX) minX = p.x;
    if (p.y < minY) minY = p.y;
    if (p.x > maxX) maxX = p.x;
    if (p.y > maxY) maxY = p.y;
  }
  if (minX > maxX) return { k: 1, x: at.x, y: at.y };
  const kx = (w - inset.left - inset.right) / Math.max(1, maxX - minX);
  const ky = (h - inset.top - inset.bottom) / Math.max(1, maxY - minY);
  const k = clampK(Math.min(kx, ky, maxK));
  return { k, x: at.x - ((minX + maxX) / 2) * k, y: at.y - ((minY + maxY) / 2) * k };
}

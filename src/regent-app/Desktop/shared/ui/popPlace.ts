// Which way a pop-up opens: the side it asks for, unless it would be cut off
// there and the other side has more room.

export type Side = 'down' | 'up';

/** `height` with its gap, and the room over and under what it stands on, in px. */
export function placeFor(side: Side, height: number, above: number, below: number): { readonly side: Side; readonly room: number } {
  const [here, there] = side === 'up' ? [above, below] : [below, above];
  if (height <= here || here >= there) return { side, room: here };
  return { side: side === 'up' ? 'down' : 'up', room: there };
}

/** The edge to line up with: the one asked for, unless `width` is cut off there
 * and not at the other. `toRight` is the room from the left edge on, `toLeft`
 * that from the right edge back, in px. */
export function edgeFor(edge: 'left' | 'right', width: number, toRight: number, toLeft: number): 'left' | 'right' {
  const [here, there] = edge === 'left' ? [toRight, toLeft] : [toLeft, toRight];
  if (width <= here || width > there) return edge;
  return edge === 'left' ? 'right' : 'left';
}

interface Box {
  readonly top: number;
  readonly right: number;
  readonly bottom: number;
  readonly left: number;
}

/** The part of the window `el` can be seen in: whatever cuts it off, cuts it off here. */
export function seenIn(el: Element): Box {
  let seen: Box = { top: 0, right: window.innerWidth, bottom: window.innerHeight, left: 0 };
  for (let at = el.parentElement; at !== null && at !== document.body; at = at.parentElement) {
    if (getComputedStyle(at).overflowY === 'visible') continue;
    const box = at.getBoundingClientRect();
    seen = {
      top: Math.max(seen.top, box.top),
      right: Math.min(seen.right, box.right),
      bottom: Math.min(seen.bottom, box.bottom),
      left: Math.max(seen.left, box.left),
    };
  }
  return seen;
}

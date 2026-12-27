// Which way a pop-up opens: the side it asks for, unless it would be cut off
// there and the other side has more room.

export type Side = 'down' | 'up';

/** `height` with its gap, and the room over and under what it stands on, in px. */
export function placeFor(side: Side, height: number, above: number, below: number): { readonly side: Side; readonly room: number } {
  const [here, there] = side === 'up' ? [above, below] : [below, above];
  if (height <= here || here >= there) return { side, room: here };
  return { side: side === 'up' ? 'down' : 'up', room: there };
}

/** The part of the window `el` can be seen in: whatever cuts it off, cuts it off here. */
export function seenIn(el: Element): { readonly top: number; readonly bottom: number } {
  let [top, bottom] = [0, window.innerHeight];
  for (let at = el.parentElement; at !== null && at !== document.body; at = at.parentElement) {
    if (getComputedStyle(at).overflowY === 'visible') continue;
    const box = at.getBoundingClientRect();
    [top, bottom] = [Math.max(top, box.top), Math.min(bottom, box.bottom)];
  }
  return { top, bottom };
}

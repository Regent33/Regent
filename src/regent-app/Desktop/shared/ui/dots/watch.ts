// Regent's eyes go to the end of what you type, and back to the pointer when
// you stop for a moment.
import { paper } from './paper';

const AWAY = 2200;
let pen: CanvasRenderingContext2D | null | undefined;
let waiting = 0;

export function watchTyping(field: HTMLInputElement | HTMLTextAreaElement): void {
  if (paper.dots === undefined || paper.host === undefined) return;
  pen ??= document.createElement('canvas').getContext('2d');
  if (pen === null) return;
  pen.font = getComputedStyle(field).font;
  const [a, b] = [field.getBoundingClientRect(), paper.host.getBoundingClientRect()];
  const room = Math.max(1, a.width - 20);
  // A long line goes on in the next one.
  const along = pen.measureText(field.value.split('\n').at(-1) ?? '').width % room;
  paper.dots.watch([a.left - b.left + 10 + along, a.top - b.top + a.height / 2]);
  window.clearTimeout(waiting);
  waiting = window.setTimeout(lookUp, AWAY);
}

export function lookUp(): void {
  window.clearTimeout(waiting);
  paper.dots?.watch(undefined);
}

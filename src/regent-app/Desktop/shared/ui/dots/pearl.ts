'use client';
// REGENT on dark paper, in the very colours the light dots have at that place
// (the sheen in shader.ts), so the word and the dots are one print.

/** A picture this much smaller is enough for colours that change so slowly. */
const STEP = 4;

export function pearl(mark: HTMLElement, paper: HTMLElement): void {
  if (mark.offsetWidth === 0) return;
  const [a, b] = [mark.getBoundingClientRect(), paper.getBoundingClientRect()];
  const canvas = document.createElement('canvas');
  [canvas.width, canvas.height] = [Math.ceil(a.width / STEP), Math.ceil(a.height / STEP)];
  const g = canvas.getContext('2d');
  if (g === null) return;
  const image = g.createImageData(canvas.width, canvas.height);
  for (let i = 0; i < canvas.width * canvas.height; i++) {
    const x = a.left - b.left + (i % canvas.width) * STEP;
    const y = a.top - b.top + Math.floor(i / canvas.width) * STEP;
    const sheen = [Math.sin(x / 61 + y / 97), Math.sin(y / 53 + 2), Math.sin(x / 83 - y / 47 + 4)];
    [0.925, 0.914, 0.882].forEach((c, k) => (image.data[i * 4 + k] = (c + sheen[k]! * 0.035) * 255));
    image.data[i * 4 + 3] = 255;
  }
  g.putImageData(image, 0, 0);
  // On the root: --mark, which uses it, is set there.
  document.documentElement.style.setProperty('--pearl', `url(${canvas.toDataURL()})`);
}

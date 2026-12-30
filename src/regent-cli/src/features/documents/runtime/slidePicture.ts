// How a picture lies in its box on a slide.

/** A PNG that fills a `w` by `h` box in its own proportions, the rest cut off.
 * PowerPoint gets the crop worked out from the picture's own shape, so that is
 * what `w` and `h` must say; given the box twice, it stretched every photo. */
export function filling(base64: string, w: number, h: number) {
  // The size stands at a fixed place in every PNG.
  const head = Buffer.from(base64.slice(0, 32), "base64");
  const [wide, tall] = head.length >= 24 ? [head.readUInt32BE(16), head.readUInt32BE(20)] : [0, 0];
  const own = wide > 0 && tall > 0 ? (w * tall) / wide : h;
  return {
    data: `data:image/png;base64,${base64}`,
    w,
    h: own,
    sizing: { type: "cover" as const, w, h },
  };
}

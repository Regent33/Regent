// The small copy of a picture that a live AI model gets to see: a JPEG that
// fits every provider's limit and is quick to send. The file itself goes to
// Regent as it is.
const LONGEST = 1024;
/** What the voice server takes (Alibaba's limit is the smallest). */
const MOST = 190 * 1024;

/** `undefined`: the App can't read it as a picture. */
export async function lookCopy(file: Blob): Promise<Blob | undefined> {
  const bitmap = await createImageBitmap(file).catch(() => undefined);
  if (bitmap === undefined) return undefined;
  try {
    for (const [longest, quality] of [[LONGEST, 0.82], [LONGEST, 0.6], [720, 0.6], [480, 0.5]] as const) {
      const k = Math.min(1, longest / Math.max(bitmap.width, bitmap.height));
      const canvas = new OffscreenCanvas(Math.max(1, Math.round(bitmap.width * k)), Math.max(1, Math.round(bitmap.height * k)));
      const paint = canvas.getContext('2d');
      if (paint === null) return undefined;
      // A JPEG has no transparency: what is see-through would turn black.
      paint.fillStyle = '#ffffff';
      paint.fillRect(0, 0, canvas.width, canvas.height);
      paint.drawImage(bitmap, 0, 0, canvas.width, canvas.height);
      const copy = await canvas.convertToBlob({ type: 'image/jpeg', quality });
      if (copy.size <= MOST) return copy;
    }
    return undefined;
  } finally {
    bitmap.close();
  }
}

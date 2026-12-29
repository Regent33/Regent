// Which piece of a diagram Regent is talking about right now.
import type { Print } from './print/press';

const words = (s: string) => s.toLowerCase().normalize('NFKD').replace(/[^\p{L}\p{N}\s]/gu, ' ').split(/\s+/).filter((w) => w.length > 2 || /\d/.test(w));
/** "oceans" and "ocean", "drying" and "dry" are the same thing here. */
const stem = (w: string) => w.replace(/(?:ing|ies|ed|es|s)$/, '');

/** The piece whose own words were said last, in the latest dozen words. */
export function pieceSaid(print: Print, said: string): number | undefined {
  const heard = words(said).slice(-12).map(stem);
  let [best, at] = [undefined as number | undefined, -1];
  print.pieces.forEach((p, i) => {
    for (const { text } of p.texts) {
      const own = words(text).map(stem);
      if (own.length === 0) continue;
      const found = own.map((w) => heard.lastIndexOf(w));
      const hits = found.filter((k) => k >= 0).length;
      // All of a short name, most of a long one.
      if (hits < Math.max(1, Math.ceil(own.length * 0.6))) continue;
      const last = Math.max(...found);
      if (last > at) [best, at] = [i, last];
    }
  });
  return best;
}

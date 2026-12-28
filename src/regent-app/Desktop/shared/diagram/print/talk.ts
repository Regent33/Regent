// Who says what to whom, one line below the other.
import { bezier, width, wrap } from './lines';
import { clamp, Sheet, type Tone } from './press';

/** Who says what to whom, from top to bottom. */
export function sequence(messages: readonly { from: string; to: string; text?: string }[]): Sheet {
  const sheet = new Sheet();
  const who = [...new Set(messages.flatMap((m) => [m.from, m.to]))];
  const lines = who.map((w) => wrap(w, 130, 17, 2, 620));
  const colW = Math.max(
    190,
    ...messages.map((m) => {
      const far = Math.abs(who.indexOf(m.from) - who.indexOf(m.to)) || 1;
      return Math.min(260, (width(m.text ?? '', 15) / 1.6 + 60) / far);
    }),
  );
  const x = (w: string) => who.indexOf(w) * colW;
  const heights: number[] = [];
  let y = 78;
  const texts = messages.map((m) => {
    const far = Math.max(1, Math.abs(who.indexOf(m.from) - who.indexOf(m.to)));
    const t = m.text === undefined ? [] : wrap(m.text, m.from === m.to ? 130 : far * colW - 56, 15, 3);
    y += 26 + t.length * 18;
    heights.push(y);
    y += 14;
    return t;
  });
  const floor = y + 24;
  sheet.part(() =>
    who.forEach((w, i) => {
      const h = lines[i].length * 21 + 22;
      for (let py = 48; py <= floor; py += 8) sheet.dot(x(w), py, 0.2 * (1 - clamp((py - floor + 60) / 60)), 'soft');
      sheet.chip(x(w), 0, Math.max(...lines[i].map((l) => width(l, 17, 620))) + 38, h, i === 0 ? { fill: 'ink' } : {});
      sheet.lines(x(w), 0, lines[i], { tone: i === 0 ? 'paper' : 'ink', weight: 620, clear: false });
    }),
  );
  messages.forEach((m, i) =>
    sheet.part(() => {
      const [a, b, at] = [x(m.from), x(m.to), heights[i]];
      const tone: Tone = i === messages.length - 1 ? 'sea' : 'ink';
      if (a === b) {
        sheet.row(bezier([a + 8, at - 16], [a + 66, at - 22], [a + 66, at + 14], [a + 10, at + 6]), { arrow: true, tone });
        sheet.lines(a + 66, at - 4, texts[i], { size: 15, anchor: 'start' }, 1.2);
        return;
      }
      const d = Math.sign(b - a);
      sheet.dot(a, at, 1.2, tone);
      sheet.row(
        [
          [a + d * 12, at],
          [b - d * 8, at],
        ],
        { arrow: true, tone, size: 0.42 },
      );
      texts[i].forEach((l, k) => sheet.text((a + b) / 2, at - 16 - (texts[i].length - 1 - k) * 18, l, { size: 15 }));
    }),
  );
  return sheet;
}

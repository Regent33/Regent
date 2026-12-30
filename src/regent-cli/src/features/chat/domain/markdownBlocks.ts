// An answer's markdown, cut into the blocks the chat draws. Pure.

export interface Block {
  readonly kind: "text" | "table" | "code";
  readonly lines: string[];
  /** What a fence says its code is written in. */
  readonly lang?: string;
}

interface Fence {
  readonly indent: number;
  readonly mark: string;
  readonly lang: string;
}

/** The start of fenced code. Backticks further on make it code within a line. */
function openFence(line: string): Fence | undefined {
  const m = /^(\s*)(`{3,}|~{3,})\s*([^\s`]*)[^`]*$/.exec(line);
  return m ? { indent: m[1]?.length ?? 0, mark: m[2] ?? "", lang: m[3] ?? "" } : undefined;
}

const closes = (line: string, { mark }: Fence): boolean => {
  const end = line.trim();
  return end.length >= mark.length && end === (mark[0] ?? "").repeat(end.length);
};

const isRow = (l: string): boolean => /^\s*\|.*\|\s*$/.test(l);
const isSep = (l: string): boolean => /^\s*\|?[\s:|-]+\|?\s*$/.test(l) && l.includes("-");

export function parseBlocks(text: string): Block[] {
  const lines = text.split("\n");
  const at = (n: number): string => lines[n] ?? "";
  const startsTable = (n: number): boolean =>
    isRow(at(n)) && n + 1 < lines.length && isSep(at(n + 1));
  const blocks: Block[] = [];
  let i = 0;
  while (i < lines.length) {
    const fence = openFence(at(i));
    const block: Block = fence
      ? { kind: "code", lines: [], ...(fence.lang ? { lang: fence.lang } : {}) }
      : { kind: startsTable(i) ? "table" : "text", lines: [at(i)] };
    blocks.push(block);
    i += 1;
    if (fence) {
      const indent = new RegExp(`^\\s{0,${fence.indent}}`);
      for (; i < lines.length && !closes(at(i), fence); i++) {
        block.lines.push(at(i).replace(indent, ""));
      }
      i += 1; // the closing fence
    } else if (block.kind === "table") {
      block.lines.push(at(i)); // the rule under the headings
      for (i += 1; i < lines.length && isRow(at(i)); i++) block.lines.push(at(i));
    } else {
      for (; i < lines.length && !startsTable(i) && !openFence(at(i)); i++) {
        block.lines.push(at(i));
      }
    }
  }
  return blocks;
}

/** A line of a list: its number as it was written, or a bullet. */
export function listItem(line: string): { indent: string; mark: string; text: string } | undefined {
  const m = /^(\s*)([-*+]|\d+[.)])\s+(.*)$/.exec(line);
  if (!m) return undefined;
  const mark = m[2] ?? "";
  return { indent: m[1] ?? "", mark: /\d/.test(mark) ? mark : "•", text: m[3] ?? "" };
}

/** The last `n` lines: they are drawn again and again while an answer comes in,
 * and more than the window holds would spill copies of it into the scrollback.
 * A cut inside fenced code keeps the fence, or its end would look like a start. */
export function tailLines(text: string, n: number): string {
  const lines = text.split("\n");
  if (lines.length <= n) return text;
  let open: { fence: Fence; line: string } | undefined;
  for (const line of lines.slice(0, -n)) {
    const fence = openFence(line);
    if (open) open = closes(line, open.fence) ? undefined : open;
    else if (fence) open = { fence, line };
  }
  return [...(open ? [open.line] : []), ...lines.slice(-n)].join("\n");
}

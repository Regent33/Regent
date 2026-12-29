import { type Block, listItem, parseBlocks } from "@features/chat/domain/markdownBlocks.ts";
import { spaceEmoji } from "@features/chat/domain/thinking.ts";
import { linkPaths } from "@features/files/data/localPaths.ts";
import { palette } from "@shared/ui/tokens/theme.ts";
import { useTerminalSize } from "@shared/ui/useTerminalSize.ts";
// Lightweight markdown rendering for assistant output: inline **bold**,
// *italic*, `code`; headings (#…), bullet/numbered lists; fenced code; and
// GitHub-style tables (aligned + ruled). Keeps raw markup from leaking into the terminal.
// Existing file paths become OSC 8 links where the terminal supports them.
import { Box, Text } from "ink";

// ── inline spans ─────────────────────────────────────────────────────────────
interface Span {
  readonly text: string;
  readonly bold?: boolean;
  readonly italic?: boolean;
  readonly code?: boolean;
}

// `_` emphasis never starts or ends inside a word (CommonMark): otherwise
// `C:\my_dir\a_b.txt` lost its underscores and split into unlinkable pieces.
export function parseInline(text: string): Span[] {
  const re =
    /(`[^`]+`|\[[^\]]+\]\(https?:[^)\s]+\)|\*\*[^*]+\*\*|(?<![\w\\/.])__[^_]+__(?![\w\\/.])|\*[^*\s][^*]*\*|(?<![\w\\/.])_[^_\s][^_]*_(?![\w\\/.]))/g;
  const spans: Span[] = [];
  let last = 0;
  let m: RegExpExecArray | null = re.exec(text);
  while (m !== null) {
    if (m.index > last) spans.push({ text: text.slice(last, m.index) });
    const t = m[0];
    if (t.startsWith("`")) spans.push({ text: t.slice(1, -1), code: true });
    else if (t.startsWith("["))
      spans.push({
        text: t.replace(/^\[(.+)\]\((.+)\)$/, (_, words, url) =>
          words === url ? url : `${words} (${url})`,
        ),
      });
    else if (t.startsWith("**") || t.startsWith("__"))
      spans.push({ text: t.slice(2, -2), bold: true });
    else spans.push({ text: t.slice(1, -1), italic: true });
    last = m.index + t.length;
    m = re.exec(text);
  }
  if (last < text.length) spans.push({ text: text.slice(last) });
  return spans.length > 0 ? spans : [{ text }];
}

const stripInline = (text: string): string =>
  parseInline(text)
    .map((s) => s.text)
    .join("");

function spans(text: string, color: string) {
  return parseInline(text).map((s, i) => (
    <Text
      key={`${i}-${s.text}`}
      bold={Boolean(s.bold)}
      italic={Boolean(s.italic)}
      color={s.code ? palette.teal : color}
    >
      {linkPaths(s.text, Boolean(s.code))}
    </Text>
  ));
}

function TextLine({ line: raw }: { readonly line: string }) {
  const line = spaceEmoji(raw);
  const heading = /^(#{1,6})\s+(.*)$/.exec(line);
  if (heading) {
    return (
      <Text bold color={palette.teal}>
        {spans(heading[2] ?? "", palette.teal)}
      </Text>
    );
  }
  const quote = /^>\s?(.*)$/.exec(line);
  if (quote) {
    return (
      <Text color={palette.grey}>
        {"│ "}
        {spans(quote[1] ?? "", palette.grey)}
      </Text>
    );
  }
  const list = listItem(line);
  if (list) {
    return (
      <Text color={palette.white}>
        {`${list.indent}  ${list.mark} `}
        {spans(list.text, palette.white)}
      </Text>
    );
  }
  if (line.trim() === "") return <Text> </Text>;
  return <Text color={palette.white}>{spans(line, palette.white)}</Text>;
}

// ── fenced code ──────────────────────────────────────────────────────────────
// Set in from the text, with no frame: copied from the terminal, it is only code.
function Code({ block }: { readonly block: Block }) {
  return (
    <Box flexDirection="column" paddingLeft={4}>
      {block.lang ? <Text color={palette.grey}>{block.lang}</Text> : null}
      <Text color={palette.teal}>{block.lines.join("\n") || " "}</Text>
    </Box>
  );
}

// ── tables ───────────────────────────────────────────────────────────────────
function cells(row: string): string[] {
  return row
    .trim()
    .replace(/^\||\|$/g, "")
    .split("|")
    .map((c) => stripInline(c.trim()));
}

/** Between two columns. */
const GAP = 2;

/** The widest column gives way first, until all of them fit in `room`. */
export function fitColumns(widths: readonly number[], room: number): number[] {
  const fit = [...widths];
  const total = () => fit.reduce((a, b) => a + b, GAP * (fit.length - 1));
  while (total() > room) {
    const widest = fit.indexOf(Math.max(...fit));
    if ((fit[widest] ?? 0) <= 4) break;
    fit[widest] = (fit[widest] ?? 0) - 1;
  }
  return fit;
}

function Table({ lines }: { readonly lines: string[] }) {
  const { columns } = useTerminalSize();
  const header = cells(lines[0] ?? "");
  const rows = lines.slice(2).map(cells);
  const widths = fitColumns(
    header.map((h, c) =>
      Math.max(...[h, ...rows.map((r) => r[c] ?? "")].map((v) => Bun.stringWidth(v))),
    ),
    // The frame of an answer and its margins.
    columns - 8,
  );
  // A long cell goes on below itself, inside its own column.
  const row = (cs: readonly string[], color: string, bold = false) =>
    widths.map((w, c) => (
      <Box key={c} width={w} flexShrink={0}>
        <Text bold={bold} color={color}>
          {cs[c] ?? ""}
        </Text>
      </Box>
    ));
  return (
    <Box flexDirection="column" marginY={1}>
      <Box columnGap={GAP}>{row(header, palette.teal, true)}</Box>
      <Text color={palette.tealDim}>{widths.map((w) => "─".repeat(w)).join(" ".repeat(GAP))}</Text>
      {rows.map((r, i) => (
        <Box key={`${r.join("|")}-${i}`} columnGap={GAP}>
          {row(r, palette.white)}
        </Box>
      ))}
    </Box>
  );
}

export function MarkdownText({ text }: { readonly text: string }) {
  return (
    <Box flexDirection="column">
      {parseBlocks(text).map((b, n) =>
        b.kind === "table" ? (
          <Table key={n} lines={b.lines} />
        ) : b.kind === "code" ? (
          <Code key={n} block={b} />
        ) : (
          <Box key={n} flexDirection="column">
            {b.lines.map((l, i) => (
              <TextLine key={i} line={l} />
            ))}
          </Box>
        ),
      )}
    </Box>
  );
}

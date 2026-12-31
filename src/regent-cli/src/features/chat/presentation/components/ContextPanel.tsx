import { short } from "@features/insights/domain/usageReport.ts";
import { palette } from "@shared/ui/tokens/theme.ts";
import { toolWords } from "@shared/utils/toolWords.ts";
// The window of `/context`, drawn. Its keys are in useContextPanel.
import { Box, Text } from "ink";
import {
  type Budget,
  biggest,
  contextParts,
  type Entry,
  percent,
} from "../../../../../../shared/contracts/contextShare.ts";
import { modelName } from "../../../../../../shared/contracts/modelName.ts";

const PARTS: Readonly<Record<string, string>> = {
  results: "What tools gave back",
  regent: "Regent's answers and steps",
  you: "Your messages",
  tools: "Tools he can use",
  instructions: "Regent's instructions",
  persona: "Who Regent is, and about you",
  memory: "Memory",
  skills: "List of skills",
  free: "Free",
  kept: "Kept free for shortening",
};
const NAME = 34;
const MOST = 8;

interface Line {
  readonly name: string;
  readonly tokens: number;
  readonly share?: number;
  readonly color?: string;
}
interface Section {
  readonly id: string;
  readonly name: string;
  readonly sum: string;
  readonly lines: readonly Line[];
}

const colorOf = (part: { id: string; color?: string }) =>
  part.color ?? (part.id === "kept" ? palette.grey : palette.faint);

/** What can be folded: only what has something in it. */
export function sectionsOf(budget: Budget): readonly Section[] {
  const parts = budget.tool_defs === null ? [] : contextParts(budget);
  const all = parts.map((part) => ({
    ...part,
    name: PARTS[part.id] ?? part.id,
    color: colorOf(part),
  }));
  const list = (id: string, name: string, entries: readonly Entry[] = []): Section => ({
    id,
    name,
    sum: short(entries.reduce((sum, e) => sum + e.est_tokens, 0)),
    lines: biggest(entries, (n) => `${n} others`, MOST).map((e) => ({
      name: e.name,
      tokens: e.est_tokens,
    })),
  });
  return [
    { id: "all", name: "What fills it", sum: "Tokens", lines: all },
    list(
      "tools",
      "Biggest tools",
      budget.tools?.map((t) => ({ ...t, name: toolWords(t.name) })),
    ),
    list("memory", "Memory", budget.lists?.memory),
    list("skills", "Skills", budget.lists?.skills),
  ].filter((section) => section.lines.length > 0);
}

/** So many cells for each part, `wide` in all; what is over goes to the biggest. */
export function cells(shares: readonly number[], wide: number): readonly number[] {
  const each = shares.map((share) => Math.max(1, Math.floor(share * wide)));
  const big = shares.indexOf(Math.max(...shares));
  const over = wide - each.reduce((sum, n) => sum + n, 0);
  return each.map((n, i) => (i === big ? Math.max(1, n + over) : n));
}

const pad = (text: string, to: number) =>
  text.length > to ? `${text.slice(0, to - 1)}…` : text.padEnd(to);

export function ContextPanel({
  budget,
  model,
  at,
  open,
  shortening,
}: {
  readonly budget: Budget;
  readonly model: string;
  readonly at: number;
  readonly open: string;
  readonly shortening: boolean;
}) {
  const { used = 0, max = 0, compact_at } = budget;
  const sections = sectionsOf(budget);
  const parts = budget.tool_defs === null ? [] : contextParts(budget);
  const wide = Math.min(64, (process.stdout.columns ?? 80) - 6);
  const size = cells(
    parts.map((part) => part.share),
    wide,
  );
  return (
    <Box flexDirection="column" marginBottom={1} paddingLeft={1}>
      <Text>
        <Text bold color={palette.white}>
          Context usage
        </Text>
        <Text color={palette.grey}>{`   ${modelName(model)}`}</Text>
      </Text>
      <Text bold color={palette.white}>
        {`${used.toLocaleString()} / ${max.toLocaleString()} tokens (${Math.round((used / max) * 100)}%)`}
        {shortening ? <Text color={palette.tealBright}>{"   shortening…"}</Text> : null}
      </Text>
      <Text>
        {parts.map((part, i) => (
          <Text key={part.id} color={colorOf(part)}>
            {"█".repeat(size[i] ?? 0)}
          </Text>
        ))}
      </Text>
      <Box flexDirection="column" marginTop={1}>
        {sections.map((section, i) => (
          <Box key={section.id} flexDirection="column">
            <Text wrap="truncate">
              <Text color={palette.tealBright}>{i === at ? "❯ " : "  "}</Text>
              <Text color={palette.grey}>{open === section.id ? "▾ " : "▸ "}</Text>
              <Text bold color={palette.white}>
                {pad(section.name, NAME)}
              </Text>
              <Text color={palette.grey}>{section.sum.padStart(9)}</Text>
            </Text>
            {open === section.id
              ? section.lines.map((line, n) => (
                  <Text key={n} wrap="truncate">
                    <Text color={line.color ?? palette.grey}>
                      {line.color ? "    ■ " : "      "}
                    </Text>
                    <Text color={palette.silver}>{pad(line.name, NAME - 2)}</Text>
                    <Text color={palette.grey}>
                      {short(line.tokens).padStart(9)}
                      {line.share === undefined ? "" : percent(line.share).padStart(9)}
                    </Text>
                  </Text>
                ))
              : null}
          </Box>
        ))}
      </Box>
      <Box flexDirection="column" marginTop={1}>
        {parts.length === 0 ? (
          <Text color={palette.grey}>The tools and messages show once the answer is done.</Text>
        ) : compact_at ? (
          <Text
            color={palette.grey}
          >{`At ${short(compact_at)} Regent shortens the older part.`}</Text>
        ) : null}
        <Text color={palette.grey}>↑ ↓ move · Enter fold · c compact · Esc close</Text>
      </Box>
    </Box>
  );
}

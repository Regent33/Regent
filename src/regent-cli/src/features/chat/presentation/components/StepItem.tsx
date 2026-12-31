import { COPY } from "@app/config/brand.ts";
import type { Running } from "@features/chat/domain/chatState.ts";
import { type Step, short } from "@features/chat/domain/steps.ts";
import type { StepEnd } from "@features/chat/domain/transcriptEntry.ts";
import { Spinner } from "@shared/ui/components/Spinner.tsx";
import { palette } from "@shared/ui/tokens/theme.ts";
// One step: how it went, what he did, on what, how long it took, and the first
// lines it changed.
import { Box, Text } from "ink";
import type { ReactNode } from "react";

const INK = { "+": palette.added, "-": palette.removed, " ": palette.grey };
/** So wide is what he did, so what it was on stands below each other. */
const WHAT = 20;

/** `0.4s`, `21s`, `3m 10s`. */
export function took(ms: number): string {
  const seconds = Math.max(0, ms) / 1000;
  if (seconds < 10) return `${seconds.toFixed(1)}s`;
  const whole = Math.round(seconds);
  return whole < 60 ? `${whole}s` : `${Math.floor(whole / 60)}m ${whole % 60}s`;
}

function StepLine({
  mark,
  tool,
  on,
  adds = 0,
  dels = 0,
  whole,
  ms,
}: Step & { mark: ReactNode; tool: string; ms?: number | undefined }) {
  return (
    <Box paddingLeft={2} justifyContent="space-between" width={(process.stdout.columns ?? 80) - 3}>
      <Text wrap="truncate-end">
        {mark}
        <Text color={palette.silver}>{` ${tool.padEnd(WHAT)}`}</Text>
        {on ? <Text color={palette.grey}> {short(on, process.cwd())}</Text> : null}
        {adds > 0 ? <Text color={palette.added}> +{adds}</Text> : null}
        {dels > 0 ? <Text color={palette.removed}> −{dels}</Text> : null}
        {whole ? <Text color={palette.grey}> the whole file</Text> : null}
      </Text>
      {ms === undefined || ms < 100 ? null : (
        <Box flexShrink={0} marginLeft={2}>
          <Text color={palette.faint}>{took(ms)}</Text>
        </Box>
      )}
    </Box>
  );
}

const MARK = {
  done: <Text color={palette.added}>✓</Text>,
  failed: <Text color={palette.removed}>✗</Text>,
  cut: <Text color={palette.grey}>■</Text>,
};

export function StepItem({
  end,
  lines = [],
  more = 0,
  ...step
}: Step & { tool: string; end?: StepEnd; ms?: number }) {
  return (
    <Box flexDirection="column">
      <StepLine {...step} mark={MARK[end ?? "done"]} />
      {lines.map((line, i) => (
        <Text key={i} color={INK[line.sign]} wrap="truncate-end">
          {`${" ".repeat(WHAT + 5)}${line.sign} ${line.text}`}
        </Text>
      ))}
      {more > 0 ? (
        <Text color={palette.grey}>{`${" ".repeat(WHAT + 5)}${COPY.moreLines(more)}`}</Text>
      ) : null}
    </Box>
  );
}

/** What he is doing right now. Many at once would push the chat out of sight. */
export function RunningSteps({ steps, now }: { steps: readonly Running[]; now: number }) {
  const shown = steps.slice(-4);
  return (
    <Box flexDirection="column">
      {shown.map(({ began, ...step }, i) => (
        <StepLine
          key={`${step.raw}${i}`}
          {...step}
          mark={<Spinner />}
          ms={began === undefined || now - began < 1000 ? undefined : now - began}
        />
      ))}
      {steps.length > shown.length ? (
        <Text color={palette.grey}>{`    and ${steps.length - shown.length} more`}</Text>
      ) : null}
    </Box>
  );
}

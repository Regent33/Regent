import { COPY } from "@app/config/brand.ts";
import { type Step, short } from "@features/chat/domain/steps.ts";
import { palette } from "@shared/ui/tokens/theme.ts";
// One step: the tool, what it works on, and the first lines it writes.
import { Box, Text } from "ink";

const INK = { "+": palette.added, "-": palette.removed, " ": palette.grey };

export function StepItem({
  tool,
  on,
  adds = 0,
  dels = 0,
  whole,
  lines = [],
  more = 0,
}: Step & { tool: string }) {
  return (
    <Box flexDirection="column">
      <Text wrap="truncate-end">
        <Text color={palette.tealDim}> {on ? `⚙ ${tool}` : COPY.toolRunning(tool)}</Text>
        {on ? <Text color={palette.grey}> {short(on, process.cwd())}</Text> : null}
        {adds > 0 ? <Text color={palette.added}> +{adds}</Text> : null}
        {dels > 0 ? <Text color={palette.removed}> −{dels}</Text> : null}
        {whole ? <Text color={palette.grey}> the whole file</Text> : null}
      </Text>
      {lines.map((line, i) => (
        <Text key={i} color={INK[line.sign]} wrap="truncate-end">
          {`   ${line.sign} ${line.text}`}
        </Text>
      ))}
      {more > 0 ? <Text color={palette.grey}> {COPY.moreLines(more)}</Text> : null}
    </Box>
  );
}

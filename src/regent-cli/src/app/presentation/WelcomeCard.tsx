import { BRAND, COPY } from "@app/config/brand.ts";
import { MAX_ROWS, truncate, type WelcomePanel } from "@app/presentation/WelcomePanel.tsx";
import { Panel } from "@shared/ui/components/Panel.tsx";
import { displayModel } from "@shared/ui/displayModel.ts";
import { palette } from "@shared/ui/tokens/theme.ts";
// The welcome for a window the full panel doesn't fit in: who answers, where,
// and how to find the rest. The panel pushed its own top, and the logo, out of
// sight in an ordinary 80x24 window.
import { Text } from "ink";
import type { ComponentProps } from "react";

/** What of the greeting a window of `rows` holds together with the input line:
 * the logo, and how many rows each section of the panel gets. 0: the panel
 * doesn't fit, so the small card takes its place. */
export function greetingSize(rows: number): { logo: boolean; perSection: number } {
  // The king with its three lines needs 40. Around the sections there are 29:
  // logo 8, panel 4, their headings 9, welcome 2, status and input 6.
  const perSection = rows < 40 ? 0 : Math.min(MAX_ROWS, Math.floor((rows - 29) / 3));
  return { logo: rows >= 24, perSection };
}

export function WelcomeCard(props: ComponentProps<typeof WelcomePanel>) {
  const { model, cwd, sessionId, skills, tools } = props;
  const width = (process.stdout.columns ?? 80) - 2;
  const room = width - 14;
  const rows: [string, string][] = [
    [COPY.modelLabel, displayModel(model)],
    [COPY.folderLabel, cwd],
    [COPY.sessionLabel, sessionId],
    [COPY.canLabel, COPY.canDo(skills.length, tools.length)],
  ];
  return (
    <Panel title={`${BRAND.name} v${BRAND.version}`} width={width}>
      {rows.map(([name, value]) => (
        <Text key={name} wrap="truncate">
          <Text color={palette.teal}>{name.padEnd(9)}</Text>
          <Text color={palette.white}>{truncate(value, room)}</Text>
        </Text>
      ))}
      <Text wrap="truncate" color={palette.grey}>
        {COPY.commandsTip}
      </Text>
    </Panel>
  );
}

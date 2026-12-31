import { BRAND, COPY } from "@app/config/brand.ts";
import { type Greeting, truncate } from "@app/presentation/WelcomePanel.tsx";
import { Panel } from "@shared/ui/components/Panel.tsx";
import { palette } from "@shared/ui/tokens/theme.ts";
// The welcome for a window the full panel doesn't fit in: who answers, where,
// and how to find the rest. The panel pushed its own top, and the logo, out of
// sight in an ordinary 80x24 window.
import { Text } from "ink";
import { modelName } from "../../../../shared/contracts/modelName.ts";

/** What of the greeting a window holds together with the message box. The panel is
 * 27 rows with its frame, the name 8, the status and the box 5. */
export function greetingSize(rows: number, columns: number): { logo: boolean; panel: boolean } {
  const panel = rows >= 33 && columns >= 76;
  return { logo: rows >= (panel ? 40 : 24), panel };
}

export function WelcomeCard({ model, cwd, branch, skills, tools, recent }: Greeting) {
  const width = (process.stdout.columns ?? 80) - 2;
  const room = width - 14;
  const rows: [string, string][] = [
    [COPY.modelLabel, modelName(model)],
    [COPY.folderLabel, branch ? `${cwd} on ${branch}` : cwd],
    [COPY.canLabel, COPY.canDo(skills.length, tools.length)],
    ...recent.map((chat, i): [string, string] => [
      i === 0 ? COPY.goOnLabel : "",
      `${i + 1} ${chat.name}, ${chat.when}`,
    ]),
  ];
  return (
    <Panel title={`${BRAND.name} v${BRAND.version}`} width={width}>
      {rows.map(([name, value], i) => (
        <Text key={i} wrap="truncate">
          <Text color={palette.teal}>{name.padEnd(9)}</Text>
          <Text color={palette.white}>
            {recent.length > 0 && i > 2 ? value : truncate(value, room)}
          </Text>
        </Text>
      ))}
      <Text wrap="truncate" color={palette.grey}>
        {recent.length > 0 ? COPY.goOnTip(recent.length) : COPY.commandsTip}
      </Text>
    </Panel>
  );
}

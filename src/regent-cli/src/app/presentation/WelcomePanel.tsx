import { BRAND, COPY } from "@app/config/brand.ts";
import { COMMANDS, present, type Row, SKILLS, TOOLS } from "@app/config/welcomeLists.ts";
import type { SkillInfo, ToolInfo } from "@app/presentation/useBootstrap.ts";
import type { Setting } from "@features/chat/presentation/useSetting.ts";
import type { GoOn } from "@features/sessions/data/goOn.ts";
import { KING_ART } from "@shared/ui/brand/kingArt.generated.ts";
import { PixelArt } from "@shared/ui/brand/PixelArt.tsx";
import { Panel } from "@shared/ui/components/Panel.tsx";
import { palette } from "@shared/ui/tokens/theme.ts";
// The bordered welcome: what you were doing, then Skills / Tools / Commands in
// plain words on the left; on the right the kneeling king, and below him who
// answers and where.
import { Box, Text } from "ink";
import type { ReactNode } from "react";
import { modelName } from "../../../../shared/contracts/modelName.ts";

export interface Greeting {
  readonly model: string;
  readonly cwd: string;
  readonly branch: string;
  readonly setting: Setting;
  readonly skills: readonly SkillInfo[];
  readonly tools: readonly ToolInfo[];
  readonly recent: readonly GoOn[];
}

export function WelcomePanel(props: Greeting) {
  const { model, cwd, branch, setting, skills, tools, recent } = props;
  // Sized once at launch width (minus the greeting's paddingX), matching the
  // input frame. The greeting commits to native scrollback, so — per the resize
  // model — it intentionally does not reflow afterwards.
  const width = (process.stdout.columns ?? 80) - 2;
  // The art is a rectangle; measure the WIDEST row, not row 0, or a ragged
  // regeneration would silently under-reserve and wrap the mark.
  const kingWidth = KING_ART.reduce((w, row) => Math.max(w, row.length), 0) || 30;
  const room = leftColumnBudget(width, kingWidth);
  const names = (all: readonly { readonly name: string }[]) => all.map((one) => one.name);
  const commands = COMMANDS.map(([name, items]): Row => [name, items.map(([word]) => word)]);
  const how = [setting.effort, setting.auto ? "Auto mode" : ""].filter(Boolean).join("   ");

  return (
    <Panel title={`${BRAND.name} v${BRAND.version}`} width={width}>
      {/* Two columns spanning the panel: text hugs the left border, the king
          mark hugs the right, and the gap sits between them. */}
      <Box marginTop={1} justifyContent="space-between" alignItems="flex-start">
        <Box flexDirection="column" flexShrink={1} marginRight={4}>
          {recent.length > 0 ? (
            <Section heading="Go on with">
              {recent.map((chat, i) => (
                <RecentLine key={chat.id} no={i + 1} chat={chat} room={room} />
              ))}
            </Section>
          ) : null}
          <Section heading="Skills" count={skills.length}>
            <Lines rows={present(SKILLS, names(skills), "yours")} room={room} />
          </Section>
          <Section heading="Tools" count={tools.length}>
            <Lines rows={present(TOOLS, names(tools))} room={room} />
          </Section>
          <Section heading="Commands">
            <Lines rows={commands} room={room} />
          </Section>
          <Text wrap="truncate" color={palette.grey}>
            <Text color={palette.faint}>tip: </Text>
            {recent.length > 0 ? COPY.goOnTip(recent.length) : COPY.commandsTip}
          </Text>
        </Box>
        {/* flexShrink=0 + explicit width keeps the art's exact shape no matter
            how tall the text column grows. */}
        <Box flexDirection="column" flexShrink={0} width={kingWidth} alignItems="center">
          <PixelArt rows={KING_ART} />
          {/* Every line is BOTH cut and wrap-disabled: a 40-character id used to
              wrap and break the panel's balance. `truncate` keeps the TAIL, the
              telling half of a model id and of a path. */}
          <Box marginTop={1} flexDirection="column" alignItems="center">
            <Text bold wrap="truncate" color={palette.white}>
              {truncate(modelName(model), kingWidth)}
            </Text>
            {how ? (
              <Text wrap="truncate" color={palette.teal}>
                {how}
              </Text>
            ) : null}
            <Text wrap="truncate" color={palette.grey}>
              {truncate(cwd, kingWidth)}
            </Text>
            {branch ? (
              <Text wrap="truncate" color={palette.teal}>
                on {truncate(branch, kingWidth - 3)}
              </Text>
            ) : null}
          </Box>
        </Box>
      </Box>
    </Panel>
  );
}

function RecentLine({ no, chat, room }: { no: number; chat: GoOn; room: number }) {
  const name = Math.min(34, Math.floor(room * 0.5));
  const cut = chat.name.length > name ? `${chat.name.slice(0, name - 1)}…` : chat.name;
  return (
    <Text wrap="truncate">
      <Text color={palette.tealBright}>{` ${no} `}</Text>
      <Text color={palette.silver}>{cut.padEnd(name + 2)}</Text>
      <Text color={palette.grey}>{chat.when}</Text>
    </Text>
  );
}

function Section({
  heading,
  count,
  children,
}: {
  heading: string;
  count?: number;
  children: ReactNode;
}) {
  return (
    <Box flexDirection="column" marginBottom={1}>
      <Text>
        <Text bold color={palette.teal}>
          {heading}
        </Text>
        {count === undefined ? null : <Text color={palette.faint}>{`  ${count}`}</Text>}
      </Text>
      {children}
    </Box>
  );
}

const Lines = ({ rows, room }: { rows: readonly Row[]; room: number }) =>
  rows.map(([name, items]) => (
    <CategoryLine key={name} category={name} items={items} maxChars={room} />
  ));

// Columns the left text column really has, derived from the layout rather than
// guessed. Panel draws a border (2) and pads by 1 each side (2), and the text
// column keeps marginRight={4} clear of the right-pinned art:
//
//   panel width │ border+padding │ left text … gap 4 … │ king mark │
//
// The old value was `width - kingWidth - 16` — 8 columns tighter than the real
// space, which read as safe but was not, because it budgeted only the ITEMS on
// a line while the line also prints "<category>: " in front of them and " …"
// behind. A category name longer than six characters therefore overran the
// column and Ink wrapped it, shoving the art out of shape. `maxChars` is now
// the budget for the WHOLE rendered line, and this is the honest figure.
export function leftColumnBudget(width: number, kingWidth: number): number {
  const PANEL_CHROME = 4; // border (2) + paddingX (1 each side)
  const COLUMN_GAP = 4; // marginRight on the text column
  return Math.max(24, width - PANEL_CHROME - COLUMN_GAP - kingWidth);
}

/**
 * Fit `category: a, b, c …` into `maxChars` columns TOTAL, including the label
 * and the ellipsis. Returns the two pieces so the caller can colour them
 * separately; `label.length + body.length` is never more than `maxChars`.
 *
 * A single item wider than the whole budget is truncated rather than emitted
 * intact — one 90-character tool name used to blow the line open on its own,
 * because the loop always admitted the first item unconditionally.
 */
export function fitCategory(
  category: string,
  items: readonly string[],
  maxChars: number,
): { label: string; body: string } {
  const label = `${category}: `;
  const ELLIPSIS = " …";
  // Room for the items themselves, keeping space for the ellipsis in case not
  // everything fits. Never negative, so a tiny terminal degrades rather than throws.
  const room = Math.max(0, maxChars - label.length);
  const roomIfTruncated = Math.max(0, room - ELLIPSIS.length);

  const acc: string[] = [];
  for (const item of items.slice(0, MAX_ITEMS)) {
    const next = acc.length === 0 ? item : `${acc.join(", ")}, ${item}`;
    // Everything so far plus this one still fits with room for a trailing "…"
    // if more follow. Checked against the composed string, not a running total,
    // so separators cannot be miscounted.
    if (next.length > roomIfTruncated && acc.length > 0) break;
    acc.push(item);
  }

  if (acc.length === 0) {
    // Nothing fits — show as much of the first item as the column allows.
    const first = items[0] ?? "";
    return { label, body: first.slice(0, roomIfTruncated) + (first ? ELLIPSIS : "") };
  }
  const shown = acc.join(", ");
  const complete = acc.length === items.length;
  if (complete && shown.length <= room) return { label, body: shown };
  return { label, body: shown.slice(0, roomIfTruncated) + ELLIPSIS };
}

const MAX_ITEMS = 12;

// `category: a, b, c …`, fitted to `maxChars` by `fitCategory` above. The
// wrapping is disabled explicitly: Ink would otherwise reflow an over-long line
// into the gap beside the art, which is the failure this is here to prevent —
// and if the fit is ever wrong, a clipped line is a far better symptom than a
// mangled one.
function CategoryLine({
  category,
  items,
  maxChars,
}: {
  category: string;
  items: readonly string[];
  maxChars: number;
}) {
  const { label, body } = fitCategory(category, items, maxChars);
  return (
    <Text wrap="truncate">
      <Text color={palette.tealDim}>{label}</Text>
      <Text color={palette.grey}>{body}</Text>
    </Text>
  );
}

export function truncate(s: string, max: number): string {
  return s.length > max ? `…${s.slice(s.length - max + 1)}` : s;
}

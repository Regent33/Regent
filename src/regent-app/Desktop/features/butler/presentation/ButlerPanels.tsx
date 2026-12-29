'use client';
// Butler's text panels: Conversation, Results and Insights, side by side in
// their own columns. (Pictures and videos have their own card: MediaLayer.)
import type { CaptionEntry, LinkCard } from '@/features/butler/domain/phase';
import type { ButlerWindow, WindowsApi } from '@/features/butler/viewmodels/useWindows';
import { ConversationLog } from '@/features/butler/presentation/ConversationLog';
import { FloatingWindow } from '@/features/butler/presentation/FloatingWindow';
import { InsightsWindow } from '@/features/butler/presentation/InsightsWindow';
import { ResultsWindow } from '@/features/butler/presentation/ResultsWindow';
import { stageSize } from '@/features/butler/viewmodels/stageSize';
import { t } from '@/shared/i18n/t';

/** The panels' widths, left to right, and the media card's place in the pile. */
export const PANELS = { conversation: 300, results: 360, insights: 300, media: 0 };
type Panel = 'conversation' | 'results' | 'insights';

export const panelTitle = (id: string): string => t().butler.windows[id as Panel];

/** How far the open panels reach from the left. One dragged to the right half
 * is out of the media card's way already. */
export const panelReach = (open: readonly ButlerWindow[]): number =>
  Math.max(0, ...open.filter((w) => w.x < stageSize().width / 2).map((w) => w.x + PANELS[w.id as Panel]));

export function ButlerPanels({ open, api, log, links }: {
  open: readonly ButlerWindow[];
  api: Pick<WindowsApi, 'toggle' | 'focus' | 'move'>;
  log: readonly CaptionEntry[];
  links: readonly LinkCard[];
}) {
  const inside = {
    conversation: <ConversationLog log={log} />,
    results: <ResultsWindow links={links} />,
    insights: <InsightsWindow />,
  };
  return open.map((w) => (
    <FloatingWindow
      key={w.id}
      title={panelTitle(w.id)}
      closeLabel={t().butler.windows.closeWindow}
      x={w.x}
      y={w.y}
      z={w.z}
      width={PANELS[w.id as Panel]}
      onFocus={() => api.focus(w.id)}
      onClose={() => api.toggle(w.id)}
      onMove={(x, y) => api.move(w.id, x, y)}
    >
      {inside[w.id as Panel]}
    </FloatingWindow>
  ));
}

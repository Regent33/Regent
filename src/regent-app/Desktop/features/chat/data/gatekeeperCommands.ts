// `/gatekeeper` and `/why` in chat (Gatekeeper plan step 2.6): whether Jev is
// on and healthy, and the latest decision it made. Turning it on needs its
// consent notice, so that stays in Settings → Gatekeeper (Jev); turning it
// off is always one word.
import { type Row, call, rows, str } from '@/features/chat/data/commandRpc';
import { t } from '@/shared/i18n/t';

/** A mode's name; one the App doesn't know shows as it is. */
const modeName = (mode: string): string => {
  const w = t().commands.jev;
  return ({ off: w.off, shadow: w.shadow, on: w.on } as Record<string, string>)[mode] ?? mode;
};

/** One question's answer: the pick and how sure, or a yes/no likelihood. */
function answerText(id: string, a: Row): string {
  const w = t().commands.jev;
  const sure = typeof a.confidence === 'number' ? ` (${w.sure(Math.round(a.confidence * 100))})` : '';
  if (typeof a.noul === 'number') return `- ${id}: ${w.yes(Math.round(a.noul * 100))}`;
  const pick = a.choice ?? a.score;
  return `- ${id}: ${String(pick ?? '?')}${sure}`;
}

export const GATEKEEPER_HANDLERS: Record<string, (args: string) => Promise<string>> = {
  gatekeeper: async (args) => {
    const w = t().commands.jev;
    if (args.trim().toLowerCase() === 'off') {
      await call('gatekeeper.set', { mode: 'off' });
      return w.nowOff;
    }
    const s = (await call('gatekeeper.status')) as Row;
    const route = rows(s.backends)[0] ?? {};
    const today = (s.today ?? {}) as Row;
    const consent = s.consent === true ? '' : ` · ${w.noConsent}`;
    return [
      `**${t().settings.sections.gatekeeper}**: ${modeName(str(s.mode))}${consent}`,
      `${w.route}: ${str(route.kind)} · ${str(route.model)}${route.has_key === true ? '' : ` · ${w.noKey}`}`,
      w.today(Number(today.decisions ?? 0), Number(today.fallbacks ?? 0)),
      '',
      w.how,
    ].join('\n');
  },
  why: async () => {
    const v = (await call('gatekeeper.why')) as Row;
    const d = v.decision as Row | null | undefined;
    const w = t().commands.jev;
    if (!d) return w.nothingYet;
    const answers = Object.entries((d.answers ?? {}) as Record<string, Row>).map(([id, a]) => answerText(id, a));
    const outcome = d.fallback ? w.fellBack(str(d.fallback)) : w.would(str(d.action) || w.act);
    return [
      `**${w.latest}**: ${str(d.kind).replace(/_/g, ' ')} → ${outcome}`,
      `${str(d.model_answered) || str(d.backend)} · ${String(d.latency_ms ?? '?')} ms · ${w.watching}`,
      ...answers,
    ].join('\n');
  },
};

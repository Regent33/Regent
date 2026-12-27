'use client';
// Insights window content — the visual usage explainer on real `insights.get`
// data: token bars (input vs output) + core counters.
import { t } from '@/shared/i18n/t';
import { ErrorState } from '@/shared/ui/ErrorState';
import { Loader } from '@/shared/ui/Loader';
import { type Insights, useInsights } from '@/features/butler/viewmodels/useInsights';

const compact = (n: number): string =>
  new Intl.NumberFormat('en', { notation: 'compact', maximumFractionDigits: 1 }).format(n);

/** `value` is null when no call said how many: unknown, not zero. */
function Bar({ label, value, max }: { label: string; value: number | null; max: number }) {
  const pct = value === null || max === 0 ? 0 : Math.max(2, Math.round((value / max) * 100));
  return (
    <div>
      <div className="flex justify-between text-[11px] text-text-tertiary">
        <span>{label}</span>
        <span className="tabular-nums">{value === null ? t().butler.windows.notReported : compact(value)}</span>
      </div>
      <div className="sea mt-1 h-1.5 rounded-xs" style={{ width: `${pct}%` }} />
    </div>
  );
}

export function InsightsWindow() {
  const { insights, loading, error } = useInsights();

  if (loading) {
    return (
      <div className="flex justify-center py-3">
        <Loader />
      </div>
    );
  }
  if (error !== undefined) return <ErrorState compact description={error} />;
  if (insights === undefined) {
    return <p className="text-xs text-text-tertiary">{t().butler.windows.insightsEmpty}</p>;
  }
  return <Usage insights={insights} />;
}

export function Usage({ insights }: { insights: Insights }) {
  const s = t().butler.windows;
  const missing = insights.unreportedUsageCalls;
  const unknown = missing > 0 && insights.inputTokens + insights.outputTokens === 0;
  const max = Math.max(insights.inputTokens, insights.outputTokens);
  return (
    <div className="flex flex-col gap-3">
      <div className="flex gap-4 text-center">
        {(
          [
            [s.sessions, insights.sessions],
            [s.turns, insights.turns],
            [s.messages, insights.messages],
          ] as const
        ).map(([label, value]) => (
          <div key={label} className="flex-1">
            <p className="text-base font-semibold tabular-nums text-text-primary">{compact(value)}</p>
            <p className="text-xs text-text-tertiary">{label}</p>
          </div>
        ))}
      </div>
      <Bar label={s.tokensIn} value={unknown ? null : insights.inputTokens} max={max} />
      <Bar label={s.tokensOut} value={unknown ? null : insights.outputTokens} max={max} />
      <p className="text-[11px] text-text-tertiary">
        {s.apiCalls}: {compact(insights.apiCalls)}
      </p>
      {missing > 0 && !unknown && (
        <p className="text-[11px] text-text-secondary">
          {`${s.usageIncomplete}: ${missing.toLocaleString()}`}
        </p>
      )}
      {insights.legacyUsageUnverified && (
        <p className="text-[11px] text-text-secondary">{s.legacyUsageUnverified}</p>
      )}
    </div>
  );
}

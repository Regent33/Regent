// `regent usage` (today and the last 7 days, with prices) and `regent insights`
// (everything since the first chat, and where it went).
import { out, printError } from "@app/cli/runtime.ts";
import {
  type Insights,
  insightsReport,
  type Usage,
  usageReport,
} from "@features/insights/domain/usageReport.ts";
import type { IRpcClient } from "@shared/kernel/contracts.ts";

async function show<T>(client: IRpcClient, method: string, report: (found: T) => string) {
  const res = await client.call<T>(method, {}, 15_000);
  if (res.ok) out(report(res.value));
  else printError(res.error.message);
  return res.ok ? 0 : 1;
}

export const insightsCommand = (client: IRpcClient) =>
  show<Insights>(client, "insights.get", insightsReport);

export const usageCommand = (client: IRpcClient) => show<Usage>(client, "usage.get", usageReport);

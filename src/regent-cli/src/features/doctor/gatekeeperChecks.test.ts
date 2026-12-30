import { describe, expect, test } from "bun:test";
import type { Backend, Status } from "@features/gatekeeper/domain/status.ts";
import { gatekeeperChecks } from "./gatekeeperChecks.ts";

const route = (over: Partial<Backend> = {}): Backend => ({
  kind: "openrouter",
  model: "typesafe/jev-1.13",
  api_key_env: "GATEKEEPER_OPENROUTER_API_KEY",
  base_url: "",
  has_key: true,
  breaker: "closed",
  ...over,
});
const status = (over: Partial<Status> = {}): Status => ({
  mode: "shadow",
  consent: true,
  kill_switch: false,
  backends: [route(), route({ kind: "typesafe", model: "jev-1.13.0" })],
  spent_today_usd: 0,
  daily_budget_usd: 0.5,
  today: { decisions: 0, fallbacks: 0 },
  warnings: [],
  consent_notice: "",
  ...over,
});
const sev = (s: Status) => gatekeeperChecks(s).map((c) => c.severity);

describe("gatekeeperChecks", () => {
  test("off is a single ok line", () => {
    expect(gatekeeperChecks(status({ mode: "off", consent: false }))).toEqual([
      { severity: "ok", detail: "off (opt-in: `regent gatekeeper shadow`)" },
    ]);
  });

  test("a healthy shadow setup is all ok", () => {
    expect(sev(status())).toEqual(["ok"]);
  });

  test("no key anywhere fails; a keyless primary only warns", () => {
    const none = status({
      backends: [route({ has_key: false }), route({ kind: "typesafe", has_key: false })],
    });
    expect(sev(none)).toContain("fail");
    const half = status({ backends: [route({ has_key: false }), route({ kind: "typesafe" })] });
    expect(sev(half)).toEqual(["ok", "warn"]);
  });

  // An invalid section runs off, but it is not the owner's "off": say what
  // is wrong and how to clear it (critic round 2 #18).
  test("an invalid section fails with why and the fix", () => {
    const checks = gatekeeperChecks(
      status({ mode: "off", consent: false, invalid: "mode shadow needs consent" }),
    );
    expect(checks.map((c) => c.severity)).toEqual(["fail"]);
    expect(checks[0]?.detail).toContain("mode shadow needs consent");
    expect(checks[0]?.detail).toContain("regent config unset gatekeeper");
  });

  test("custom host, open breaker, alias, drift, kill switch and spent budget each warn", () => {
    const checks = gatekeeperChecks(
      status({
        kill_switch: true,
        backends: [route({ base_url: "https://proxy.example/v1", breaker: "open" })],
        warnings: ["openrouter: '~typesafe/jev-latest' is an alias"],
        model_drift: "jev-1.14.0",
        spent_today_usd: 0.5,
      }),
    );
    expect(checks.filter((c) => c.severity === "warn")).toHaveLength(6);
    expect(checks.map((c) => c.detail).join(" ")).toContain("proxy.example");
  });
});

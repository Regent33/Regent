import { expect, test } from "bun:test";
import { insightsReport, price, type Sum, usageReport } from "./usageReport.ts";

const words = (text: string) => text.replace(/[│─╭╮╰╯├┤┬┴┼]/g, " ").replace(/ +/g, " ");
const sum = (name: string, more: Partial<Sum> = {}): Sum => ({
  name,
  calls: 2,
  input: 10_000,
  cached: 9_000,
  output: 500,
  priced: 2,
  cost: 0.05,
  ...more,
});
const plan = sum("gpt-6.1-terra", { cost: 0 });
const other = sum("claude-haiku-5-5", { priced: 0, cost: 0 });

test("a price is told, free, partly known, or not told", () => {
  expect(price(sum("m"))).toBe("$0.05");
  expect(price(sum("m", { cost: 0.0004 }))).toBe("$0.0004");
  expect(price(plan)).toBe("$0");
  expect(price(sum("m", { calls: 3 }))).toBe("$0.05+");
  expect(price(other)).toBe("not told");
  expect(price(sum("m", { calls: 0, priced: 0 }))).toBe("");
});

test("this chat, today and the week stand above models and kinds of work", () => {
  const week = {
    models: [sum("z-ai/glm-5.3"), plan, other],
    kinds: [sum("deacon"), sum("telegram")],
  };
  const text = words(
    usageReport({
      chat: { models: [plan], kinds: [], ever: { input: 60_000, output: 900 } },
      today: { models: [plan], kinds: [] },
      week: { ...week, days: [sum("2026-12-30"), sum("2026-12-29")] },
      plan: true,
    }),
  );
  expect(text).toContain("This chat 2 10.0K 90% 500 $0");
  expect(text).toContain("Last 7 days 6 30.0K 90% 1.5K $0.05+");
  expect(text).toContain("Chats 2");
  expect(text).toContain("Telegram 2");
  expect(text).toContain("2026-12-29 2");
  expect(text).toContain("read 50.0K more before");
  expect(text).toContain("$0: a free model");
  expect(text).toContain("chatgpt.com/settings/usage");
});

test("a new Regent has nothing to show but zeros, and no plan is mentioned", () => {
  const none = { models: [], kinds: [] };
  const text = words(usageReport({ today: none, week: { ...none, days: [] }, plan: false }));
  expect(text).toContain("Today 0 0 0");
  expect(text).not.toContain("ChatGPT");
  expect(text).not.toContain("By model");
});

test("insights say where everything went, also from an engine that only has the sums", () => {
  const sums = { sessions: 3, turns: 10, turns_ok: 9, api_calls: 40, messages: 80 };
  const all = { ...sums, input_tokens: 9_000, output_tokens: 1_000 };
  expect(insightsReport(all)).toContain("10 (1 went wrong)");
  const row = (name: string) => ({ name, sessions: 2, input: 4_500, output: 500 });
  const text = words(
    insightsReport({
      ...all,
      kinds: [row("code")],
      models: [row("")],
      chats: [row("Trip to Rome")],
      tools: [{ name: "read_file", calls: 1_234 }],
    }),
  );
  expect(text).toContain("Coding 2 4.5K 500 50%");
  expect(text).toContain("not noted 2");
  expect(text).toContain("Trip to Rome");
  expect(text).toContain("Read a file 1,234");
});

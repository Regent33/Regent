import { describe, expect, test } from "bun:test";
import { keyMigrationChecks, parseKeyMigrations } from "./keyMigrationChecks.ts";

describe("keyMigrationChecks", () => {
  test("no entries, no lines", () => {
    expect(keyMigrationChecks([])).toEqual([]);
  });

  test("one warning per entry, naming the vars and the way to move it", () => {
    const lines = keyMigrationChecks([
      {
        from: "REGENT_API_KEY",
        to: "GROQ_API_KEY",
        provider: "groq",
        reason: "Your groq calls used the generic key REGENT_API_KEY; move it to GROQ_API_KEY",
        rebind: false,
      },
      {
        from: "REGENT_API_KEY",
        to: "MISTRAL_API_KEY",
        provider: "mistral",
        reason: "r2",
        rebind: false,
      },
    ]);
    expect(lines).toHaveLength(2);
    expect(lines[0]?.severity).toBe("warn");
    expect(lines[0]?.detail).toContain("GROQ_API_KEY");
    expect(lines[0]?.detail).not.toContain("Settings");
    expect(lines[1]?.detail).toContain("regent keys set MISTRAL_API_KEY");
  });

  // Setting `to` alone leaves a rebind row's provider reading the generic var,
  // still sending it another provider's key; only Move points it at `to`. A
  // CLI-only owner gets the same Move as `regent keys move` (B2).
  test("a rebind row offers `regent keys move`, never `regent keys set` alone", () => {
    const [line] = keyMigrationChecks([
      { from: "REGENT_API_KEY", to: "GROQ_API_KEY", provider: "groq", reason: "r", rebind: true },
    ]);
    expect(line?.detail).toBe("r (`regent keys move REGENT_API_KEY GROQ_API_KEY`)");
    expect(line?.detail).not.toContain("regent keys set");
  });

  test("rebind is read from the reply and defaults to false", () => {
    const rows = parseKeyMigrations([
      { from: "REGENT_API_KEY", to: "GROQ_API_KEY", provider: "groq", reason: "r", rebind: true },
      { from: "REGENT_API_KEY", to: "MISTRAL_API_KEY", provider: "mistral", reason: "r" },
    ]);
    expect(rows.map((r) => r.rebind)).toEqual([true, false]);
  });
});

describe("parseKeyMigrations", () => {
  test("a reply that is not a list yields nothing", () => {
    expect(parseKeyMigrations({ nope: true })).toEqual([]);
    expect(parseKeyMigrations(null)).toEqual([]);
    expect(parseKeyMigrations("x")).toEqual([]);
  });

  test("malformed rows are skipped and a missing reason is spelled out", () => {
    const rows = parseKeyMigrations([
      null,
      { from: 1, to: "A" },
      { from: "REGENT_API_KEY", to: "GROQ_API_KEY", provider: "groq" },
    ]);
    expect(rows).toEqual([
      {
        from: "REGENT_API_KEY",
        to: "GROQ_API_KEY",
        provider: "groq",
        reason: "groq: move REGENT_API_KEY to GROQ_API_KEY",
        rebind: false,
      },
    ]);
  });
});

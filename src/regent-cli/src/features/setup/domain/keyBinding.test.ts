// Which host a key may go to: the rules in setupKeyVar and borrowGenericKey.
import { describe, expect, test } from "bun:test";
import { setupKeyVar, shellKeyVerdict } from "./writeSetup";

describe("key binding follows the host", () => {
  test("a gateway binding does not follow the provider back to its own host (N1)", () => {
    // openai was bound to REGENT_API_KEY for gw.example; a blank base URL is
    // api.openai.com, and the gateway's key must not be sent there.
    expect(setupKeyVar("openai", "REGENT_API_KEY", false, "")).toBe("OPENAI_API_KEY");
    expect(setupKeyVar("groq", "REGENT_API_KEY", false, "")).toBe("GROQ_API_KEY");
    // Still on a foreign host: the generic binding is right.
    expect(setupKeyVar("openai", "REGENT_API_KEY", false, "https://gw.example/v1")).toBe(
      "REGENT_API_KEY",
    );
    // Keyless local servers have no own var to move to.
    expect(setupKeyVar("lmstudio", "REGENT_API_KEY", false, "")).toBe("REGENT_API_KEY");
  });

  test("a slot binding counts as the provider's own var (N2)", () => {
    const gw = "https://gw.example/v1";
    expect(setupKeyVar("openai", "OPENAI_API_KEY_2", true, gw)).toBe("REGENT_API_KEY");
    expect(setupKeyVar("openai", "OPENAI_API_KEY_8", false, gw)).toBe("REGENT_API_KEY");
    // On its own host a slot binding is kept; _1, _9 and other providers' slots are not slots.
    expect(setupKeyVar("openai", "OPENAI_API_KEY_2", false, "")).toBe("OPENAI_API_KEY_2");
    expect(setupKeyVar("openai", "OPENAI_API_KEY_9", false, gw)).toBe("OPENAI_API_KEY_9");
    expect(setupKeyVar("openai", "GROQ_API_KEY_2", false, gw)).toBe("GROQ_API_KEY_2");
  });

  describe("a shell REGENT_API_KEY on a custom host (B1)", () => {
    const gw = "https://gw.example/v1";
    const shell = { REGENT_API_KEY: "shell-key" };
    const never = () => {
      throw new Error("must not ask");
    };

    test("nothing exported: nothing to decide, the typed key (if any) is kept", () => {
      expect(shellKeyVerdict("typed", gw, true, never, {})).toEqual({ ok: true, key: "typed" });
      expect(shellKeyVerdict("", gw, false, never, { REGENT_API_KEY: "" })).toEqual({
        ok: true,
        key: "",
      });
    });

    test("an explicit key equal to the shell value is accepted without asking", () => {
      expect(shellKeyVerdict("shell-key", gw, false, never, shell)).toEqual({
        ok: true,
        key: "shell-key",
      });
    });

    test("an explicit key that differs would be shadowed: refused, without asking", () => {
      expect(shellKeyVerdict("other", gw, true, never, shell)).toEqual({ ok: false });
    });

    test("interactive: yes uses the shell value (and names the host), no refuses", () => {
      const asked: string[] = [];
      const answer = (yes: boolean) => (q: string) => {
        asked.push(q);
        return yes;
      };
      expect(shellKeyVerdict("", gw, true, answer(true), shell)).toEqual({
        ok: true,
        key: "shell-key",
      });
      expect(asked[0]).toContain("gw.example");
      expect(shellKeyVerdict("", gw, true, answer(false), shell)).toEqual({ ok: false });
    });

    test("not interactive and no explicit key: refused, without asking", () => {
      expect(shellKeyVerdict("", gw, false, never, shell)).toEqual({ ok: false });
    });
  });
});

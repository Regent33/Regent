import { describe, expect, test } from "bun:test";
import { isSettableKey, MANAGED_KEYS } from "./keyCatalog.ts";

const label = (name: string) => MANAGED_KEYS.find((row) => row.env === name)?.label;

// Mirrors the deacon's env.list rows: keys sit under their own provider, and
// the generic ones belong to a custom endpoint or to nobody.
describe("key catalog", () => {
  test("the generic search key is gone", () => {
    expect(label("REGENT_SEARCH_API_KEY")).toBeUndefined();
    expect(isSettableKey("REGENT_SEARCH_API_KEY")).toBe(false);
  });

  test("the speech key is the custom speech endpoint's", () => {
    expect(label("REGENT_SPEECH_API_KEY")).toBe("Custom speech endpoint key");
  });

  test("vision and image keys are custom-endpoint keys, not generic fallbacks", () => {
    expect(label("REGENT_VISION_API_KEY")).toBe("Custom vision endpoint key");
    expect(label("REGENT_IMAGE_API_KEY")).toBe("Custom image endpoint key");
  });

  test("no row is worded as a generic fallback", () => {
    const generic = MANAGED_KEYS.filter((row) => /generic|fall(s)? back/i.test(row.label));
    expect(generic.map((row) => row.env)).toEqual([]);
  });

  test("the model key REGENT_API_KEY is never a catalog row", () => {
    expect(label("REGENT_API_KEY")).toBeUndefined();
  });
});

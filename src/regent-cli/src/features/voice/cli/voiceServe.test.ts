import { describe, expect, test } from "bun:test";
import { voiceModelSelection } from "./voiceServe.ts";

describe("Butler model routing", () => {
  test("follows chat's provider/model pair and never carries the legacy base URL across providers", () => {
    expect(
      voiceModelSelection({
        model: { default: "legacy-model", base_url: "https://legacy.example/v1" },
        agents_defaults: { primary: { provider: "openrouter", model: "openai/gpt-next" } },
        speech: { call: { fast_model: "" } },
      }),
    ).toEqual({ model: "openrouter/openai/gpt-next" });
  });

  test("an explicit voice-only fast model remains the intentional override", () => {
    expect(
      voiceModelSelection({
        agents_defaults: { primary: { provider: "nvidia", model: "nvidia/main" } },
        speech: { call: { fast_model: "ollama/qwen-local" } },
      }),
    ).toEqual({ model: "ollama/qwen-local" });
  });
});

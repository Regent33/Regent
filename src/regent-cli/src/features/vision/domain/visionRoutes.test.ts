import { expect, test } from "bun:test";
import { describe, withRoute } from "./visionRoutes.ts";

const providers = ["openrouter", "ollama"];

test("each route reads as its provider and model, or what it follows", () => {
  expect(describe({ provider: "openrouter", model: "z-ai/glm-5.3-flash" }, "vision")).toBe(
    "openrouter · z-ai/glm-5.3-flash",
  );
  expect(describe({ provider: "auto" }, "vision")).toBe("auto (the chat model)");
  expect(describe({}, "point")).toBe("same as vision");
  expect(describe({ point_model: "grounder" }, "point")).toBe("vision's provider · grounder");
  expect(describe({ point_provider: "ollama", point_model: "qwen" }, "point")).toBe(
    "ollama · qwen",
  );
});

test("setting one route keeps the other and everything else", () => {
  const v = { input_mode: "auto", provider: "openrouter", model: "glm", download_timeout: 30 };
  const r = withRoute(v, "point", "ollama", "qwen3-vl", providers);
  expect(r).toEqual({
    ok: true,
    value: { ...v, point_provider: "ollama", point_model: "qwen3-vl" },
  });
});

test("auto and same put a route back to following", () => {
  const v = { provider: "openrouter", model: "glm", point_provider: "ollama", point_model: "q" };
  expect(withRoute(v, "point", "same", undefined, providers)).toEqual({
    ok: true,
    value: { ...v, point_provider: "", point_model: "" },
  });
  expect(withRoute(v, "vision", "auto", undefined, providers)).toEqual({
    ok: true,
    value: { ...v, provider: "auto", model: "" },
  });
});

test("an unknown provider or a missing model is refused, with what to do", () => {
  const unknown = withRoute({}, "vision", "openai", "gpt", providers);
  expect(unknown.ok).toBe(false);
  expect(!unknown.ok && unknown.error).toContain("configured: openrouter, ollama");
  const bare = withRoute({}, "point", "ollama", " ", providers);
  expect(!bare.ok && bare.error).toContain("which model on ollama");
});

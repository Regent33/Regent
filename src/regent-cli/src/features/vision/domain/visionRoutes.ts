// The two vision routes in config.yaml's `speech.vision`: the vision model
// (reads screens and images) and the pointing model (`point_at` places things
// with it). Each is a configured provider plus a model, or follows something
// else: vision follows the chat model (`auto`), pointing follows vision. Pure:
// what they are, for display, and the section with one of them changed.

/** The slice of `speech.vision` these read and write (the rest is kept). */
export interface VisionSection {
  readonly provider?: string;
  readonly model?: string;
  readonly point_provider?: string;
  readonly point_model?: string;
  readonly [other: string]: unknown;
}

export type Which = "vision" | "point";

const FIELDS = {
  vision: { provider: "provider", model: "model", follow: "auto" },
  point: { provider: "point_provider", model: "point_model", follow: "same" },
} as const;

/** One route as a line: `provider · model`, or what it follows. */
export function describe(v: VisionSection, which: Which): string {
  const f = FIELDS[which];
  const provider = String(v[f.provider] ?? "").trim();
  const model = String(v[f.model] ?? "").trim();
  if (which === "vision" && (provider === "" || provider === "auto"))
    return "auto (the chat model)";
  if (which === "point" && provider === "") {
    return model === "" ? "same as vision" : `vision's provider · ${model}`;
  }
  return `${provider} · ${model}`;
}

/** `speech.vision` with one route set to `provider`/`model`, or back to what
 * it follows (`auto` for vision, `same` for pointing). */
export function withRoute(
  v: VisionSection,
  which: Which,
  provider: string,
  model: string | undefined,
  providers: readonly string[],
): { ok: true; value: VisionSection } | { ok: false; error: string } {
  const f = FIELDS[which];
  if (provider === f.follow) {
    const cleared = which === "vision" ? "auto" : "";
    return { ok: true, value: { ...v, [f.provider]: cleared, [f.model]: "" } };
  }
  if (!providers.includes(provider)) {
    const known = providers.length > 0 ? providers.join(", ") : "none yet: regent providers add";
    return { ok: false, error: `no provider named "${provider}" (configured: ${known})` };
  }
  const id = model?.trim() ?? "";
  if (id === "")
    return { ok: false, error: `which model on ${provider}? e.g. ${provider} <model-id>` };
  return { ok: true, value: { ...v, [f.provider]: provider, [f.model]: id } };
}

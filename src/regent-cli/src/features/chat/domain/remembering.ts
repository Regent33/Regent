// What Regent is about to remember, read from the step that does it. Split from
// transcript.ts (file-size rule).

const str = (params: Record<string, unknown>, key: string): string =>
  typeof params[key] === "string" ? (params[key] as string) : "";

/** The sentence a memory step wants to keep. Its words come cut short. */
export function toRemember(params: Record<string, unknown>): string | undefined {
  if (str(params, "tool") !== "memory") return undefined;
  const found = /"content":"((?:[^"\\]|\\.)*)("?)/.exec(str(params, "args_summary"));
  if (!found?.[1]) return undefined;
  const words = found[1].replace(/\\n/g, " ").replace(/\\(.)/g, "$1");
  return found[2] ? words : `${words}…`;
}

export const isSaved = (params: Record<string, unknown>): boolean =>
  /"(?:result":"(?:saved|replaced)|saved":true)/.test(
    str(params, "result_summary").replace(/\s/g, ""),
  );

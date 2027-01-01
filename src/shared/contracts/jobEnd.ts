// The words for how a background job ended, for the App and the terminal.

/** The engine's word for a job's state, as its owner hears it. Work that was
 * checked and work nobody could check have both ended; the report says which.
 * Everything else keeps its own word: it is no good news. */
export const jobEnd = (state: unknown): string =>
  typeof state !== "string" || state === "succeeded" || state === "inconclusive"
    ? "finished"
    : state;

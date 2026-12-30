/** An update that stopped: which step, what was wrong, and what the owner can do. */
export class UpdateProblem extends Error {
  constructor(
    readonly step: string,
    what: string,
    readonly todo: string,
  ) {
    super(what);
  }
}

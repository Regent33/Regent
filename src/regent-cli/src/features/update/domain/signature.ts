// Who may sign a release: only the keys built into this program. GitHub signs
// the release list (scripts/release/sign.sh), so a list that somebody swapped on
// the release page is refused, checksum and all.
import { createPublicKey, verify } from "node:crypto";
import SIGNERS from "../../../../../shared/contracts/releaseSigners.json";
import { UpdateProblem } from "./problem.ts";
import { RELEASES } from "./release.ts";

export interface Signer {
  readonly id: string;
  /** The Ed25519 public key: 64 hex digits. */
  readonly public: string;
}
/** Empty until the owner has made the first key: then nothing can be checked. */
export const signers: readonly Signer[] = SIGNERS;
/** A signature is 128 hex digits and a line end. */
export const MAX_SIGNATURE = 256;

/** What stands before the 32 bytes of an Ed25519 key in the format Node reads. */
const HEAD = Buffer.from("302a300506032b6570032100", "hex");

export function isSigned(text: string, signature: string, by: readonly Signer[]): boolean {
  const hex = signature.trim();
  if (!/^[0-9a-f]{128}$/i.test(hex)) return false;
  return by.some((signer) => {
    const key = Buffer.concat([HEAD, Buffer.from(signer.public, "hex")]);
    const open = createPublicKey({ key, format: "der", type: "spki" });
    return verify(null, Buffer.from(text, "utf8"), open, Buffer.from(hex, "hex"));
  });
}

export const notSigned = (what: string): UpdateProblem =>
  new UpdateProblem("check the signature", what, `Don't install it. Look at ${RELEASES}`);

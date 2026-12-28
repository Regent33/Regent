// Whether the Regent engine (the deacon) the app talks to can make Create
// projects at all. An engine from before Create answers every `create.*` call
// with "method not found"; without telling that apart the page showed an empty
// start screen and the model quietly wrote a plain file instead of a project.
import type { Failure } from '@/shared/kernel/result';

/** JSON-RPC's code for a method the server does not have. */
const METHOD_NOT_FOUND = -32601;

const WORDS = /method not found|unknown method|no such method/i;

/** True when `failure` is the engine saying it has no such method. Both the
 * code and the words count: the code is the contract, the words are what an
 * engine that drops it, or the bridge in between, still carries. */
export function isEngineTooOld(failure: Failure): boolean {
  const code = (failure.cause as { code?: unknown } | undefined)?.code;
  return code === METHOD_NOT_FOUND || WORDS.test(failure.message);
}

/** Why the page could not read a project or the list. */
export type LoadProblem =
  | { readonly kind: 'outdated' }
  | { readonly kind: 'failed'; readonly message: string };

export const classifyFailure = (failure: Failure): LoadProblem =>
  isEngineTooOld(failure) ? { kind: 'outdated' } : { kind: 'failed', message: failure.message };

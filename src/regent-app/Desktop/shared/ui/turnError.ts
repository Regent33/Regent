// Why a message got no answer, in the owner's language, and what helps.
import { t } from '@/shared/i18n/t';
import { openExternal } from '@/shared/infrastructure/opener';
import { USAGE } from '@/shared/kernel/plan';
import { noModelYet } from '@/shared/state/mainModel';
import { open as openOverlay } from '@/shared/state/overlays';

interface Failed {
  /** The engine's own sentence, in English. */
  readonly message: string;
  readonly why?: string;
  readonly about?: string;
}

export function errorWords({ message, why, about }: Failed): string {
  // "No key for Anthropic", to somebody who never chose Anthropic.
  if (why === 'no_key' && noModelYet()) return t().needsModel.text;
  const words = why === undefined ? undefined : (t().turnError as Record<string, string | ((about: string) => string)>)[why];
  return typeof words === 'function' ? words(about ?? '') : (words ?? message);
}

/** It is about the key, or about the model that was chosen. */
const KEY = new Set(['no_key', 'locked_key', 'bad_key', 'key_limit', 'plan']);
const MODEL = new Set([
  ...['no_key', 'locked_key', 'bad_key', 'key_limit', 'plan', 'no_credit', 'plan_limit', 'privacy'],
  ...['not_for_you', 'no_such_model', 'too_slow', 'server_off', 'their_trouble'],
]);

export function waysOut(why: string): { readonly label: string; readonly go: () => void }[] {
  const { needsModel, turnError, settings } = t();
  return [
    // OpenAI's refusal doesn't say whether it is the plan's limit or Regent's.
    ...(why === 'plan_limit' ? [{ label: settings.plans.usage, go: () => openExternal(USAGE) }] : []),
    ...(KEY.has(why) ? [{ label: why === 'no_key' ? needsModel.key : turnError.keys, go: () => openOverlay('settings', 'apiKeys') }] : []),
    ...(MODEL.has(why) ? [{ label: turnError.anotherModel, go: () => openOverlay('settings', 'model') }] : []),
  ];
}

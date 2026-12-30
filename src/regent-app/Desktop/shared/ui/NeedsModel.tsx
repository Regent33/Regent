// No model that can answer: what is missing, and the way there. The menus opened
// empty, and the first message came back as a long technical error.
import { t } from '@/shared/i18n/t';
import { useChatGptPlan } from '@/shared/state/chatGptPlan';
import { useMainModel } from '@/shared/state/mainModel';
import { open as openOverlay } from '@/shared/state/overlays';
import { Button } from './Button';
import { OpenAiIcon } from './iconsSettings';

export function NeedsModel({ className = '' }: { className?: string }) {
  const s = t().needsModel;
  const w = t().settings.plans;
  // The one way in that needs no key, so it stands first.
  const { plan, busy, error, signIn } = useChatGptPlan();
  const waiting = plan?.waiting === true;
  return (
    <div role="status" className={`flex flex-col items-center gap-3 text-center ${className}`}>
      <p data-words className="max-w-[42ch] text-balance text-sm text-text-secondary">{waiting ? w.waiting : s.text}</p>
      {error !== undefined && <p role="alert" className="max-w-[42ch] text-xs text-danger">{error}</p>}
      <div className="flex flex-wrap justify-center gap-2">
        {plan !== undefined && !plan.signedIn && (
          <Button size="sm" disabled={busy} onClick={signIn}><OpenAiIcon className="size-3.5" />{waiting ? w.again : w.signIn}</Button>
        )}
        <Button size="sm" variant={plan === undefined || plan.signedIn ? undefined : 'secondary'} onClick={() => openOverlay('settings', 'apiKeys')}>{s.key}</Button>
        <Button size="sm" variant="secondary" onClick={() => openOverlay('settings', 'localModels')}>{s.local}</Button>
      </div>
    </div>
  );
}

/** The main model has no key, or nothing else to answer with. */
export const useNeedsModel = (): boolean => useMainModel().ready === false;

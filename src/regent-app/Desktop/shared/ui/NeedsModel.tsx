// No model that can answer: what is missing, and the way there. The menus opened
// empty, and the first message came back as a long technical error.
import { t } from '@/shared/i18n/t';
import { useMainModel } from '@/shared/state/mainModel';
import { open as openOverlay } from '@/shared/state/overlays';
import { Button } from './Button';

export function NeedsModel({ className = '' }: { className?: string }) {
  const s = t().needsModel;
  return (
    <div role="status" className={`flex flex-col items-center gap-3 text-center ${className}`}>
      <p data-words className="max-w-[42ch] text-balance text-sm text-text-secondary">{s.text}</p>
      <div className="flex flex-wrap justify-center gap-2">
        <Button size="sm" onClick={() => openOverlay('settings', 'apiKeys')}>{s.key}</Button>
        <Button size="sm" variant="secondary" onClick={() => openOverlay('settings', 'localModels')}>{s.local}</Button>
      </div>
    </div>
  );
}

/** The main model has no key, or nothing else to answer with. */
export const useNeedsModel = (): boolean => useMainModel().ready === false;

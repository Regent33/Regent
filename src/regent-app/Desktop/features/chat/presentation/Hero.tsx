// What a new chat greets you with: REGENT, and what he is for. Without a model
// to answer with, what is missing.
import { t } from '@/shared/i18n/t';
import { Wordmark } from '@/shared/ui/dots/Wordmark';
import { NeedsModel, useNeedsModel } from '@/shared/ui/NeedsModel';

export function Hero() {
  const needsModel = useNeedsModel();
  return (
    <div className="text-center">
      <Wordmark className="mx-auto" />
      <p data-words className="mx-auto -mt-3 w-max text-xl tracking-[-0.005em] text-text-secondary">
        {t().home.pitch}
      </p>
      {needsModel && <NeedsModel className="mx-auto mt-6 max-w-sm" />}
    </div>
  );
}

'use client';
// One saved text of an agent (persona.get and persona.set), with its own Save.
import { t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';
import { ErrorState } from '@/shared/ui/ErrorState';
import { Loader } from '@/shared/ui/Loader';
import { Skeleton } from '@/shared/ui/PageFrame';
import { usePersona } from '@/features/profiles/viewmodels/usePersona';
import { CONTROL } from '@/features/settings/presentation/primitives';

export function PersonaField({ profile, of, label, placeholder, tall = false }: {
  /** Whose text it is. */
  profile: string;
  /** The text's name in the store: the SOUL when left out. */
  of?: string;
  label: string;
  placeholder: string;
  tall?: boolean;
}) {
  const s = t().profiles;
  const { content, dirty, loading, saving, error, setContent, save } = usePersona(profile, of);
  return (
    <div className="flex min-w-0 flex-col">
      <div className="mb-1.5 flex h-7.5 items-center justify-between gap-3">
        <h3 className="on-paper font-[570] text-text-primary">{label}</h3>
        {(dirty || saving) && (
          <span className="on-paper flex items-center gap-3">
            <span className="text-xs text-text-tertiary">{s.dirty}</span>
            <Button size="sm" disabled={saving} onClick={save}>
              {saving ? <Loader /> : s.save}
            </Button>
          </span>
        )}
      </div>
      {error !== undefined && <ErrorState compact description={error} />}
      {loading ? (
        <Skeleton className={tall ? 'h-60' : 'h-24'} />
      ) : (
        <textarea
          value={content}
          onChange={(e) => setContent(e.target.value)}
          placeholder={placeholder}
          aria-label={label}
          spellCheck={false}
          className={`${CONTROL} card-paper resize-y p-3.5 leading-relaxed ${tall ? 'min-h-60 font-mono text-[13px]' : 'min-h-24'}`}
        />
      )}
    </div>
  );
}

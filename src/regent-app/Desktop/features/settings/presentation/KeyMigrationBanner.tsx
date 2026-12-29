'use client';
// Offers to move keys stored under a generic name to their provider's own
// slot. A warning, because until it is done those providers' calls fail:
// the consequence leads, the var names follow. Shows var names only; never a
// value. Renders nothing when there is nothing to move.
import { Button } from '@/shared/ui/Button';
import { ErrorIcon } from '@/shared/ui/icons';
import { Loader } from '@/shared/ui/Loader';
import { t } from '@/shared/i18n/t';
import type { KeyMigration, KeyMigrationsState } from '@/features/settings/viewmodels/useKeyMigrations';

interface Props {
  vm: KeyMigrationsState;
  /** Settings' label for a key variable (env.list), e.g. GROQ_API_KEY -> "Groq". */
  label: (envName: string) => string | undefined;
}

export function KeyMigrationBanner({ vm, label }: Props) {
  const s = t().settings.apiKeys.keyMigration;
  if (vm.entries.length === 0) return null;
  // Named from the row's own provider ("OpenAI", "OpenAI speech"); with no
  // provider, or no label for its key yet, the row names the variable instead.
  // Search and speech labels end in "key" ("Tavily key", "Lemonfox speech key")
  // and the copy adds its own, so that word goes, and "speech" is never doubled.
  const nameOf = (e: KeyMigration): string | undefined => {
    const raw = e.provider === undefined ? undefined : label(e.to);
    const base = raw?.replace(/\s+key$/i, '');
    if (!base) return undefined;
    return e.provider?.endsWith(' speech') && !/\sspeech$/i.test(base) ? `${base} speech` : base;
  };
  return (
    <section aria-label={s.title} className="mb-4 rounded-xl border border-danger/40 p-3.5">
      <p className="flex items-center gap-2 text-sm font-semibold text-text-primary">
        <ErrorIcon className="size-4 shrink-0 text-danger" />
        {s.title}
      </p>
      <p className="mt-0.5 text-xs leading-relaxed text-text-secondary">{s.hint}</p>
      <ul className="mt-2 flex flex-col gap-2">
        {vm.entries.map((entry) => {
          const busy = vm.moving === `${entry.from}>${entry.to}`;
          const name = nameOf(entry);
          // from>to alone can repeat: "openai" and "openai speech" both move REGENT_API_KEY to OPENAI_API_KEY.
          return (
            <li key={`${entry.from}>${entry.to}>${entry.provider ?? ''}`} className="flex items-center gap-3">
              <span className="min-w-0 flex-1 break-words text-xs text-text-primary">
                {s.consequence(name, entry.from, entry.to, entry.rebind)}
                <span className="mt-0.5 block font-mono text-[11px] text-text-secondary">
                  {entry.from} → {entry.to}
                </span>
              </span>
              <Button
                size="sm"
                aria-label={s.moveNamed(entry.from, entry.to, name)}
                aria-busy={busy || undefined}
                className="min-w-[4.5rem]"
                onClick={() => vm.move(entry)}
                disabled={vm.moving !== undefined}
              >
                {/* The name stays "Move …": the dots are decoration. */}
                {busy ? (
                  <span aria-hidden="true">
                    <Loader />
                  </span>
                ) : (
                  s.move
                )}
              </Button>
            </li>
          );
        })}
      </ul>
      {vm.error !== undefined && (
        <p role="alert" className="mt-2 flex items-start gap-1.5 break-words text-xs text-text-primary">
          <ErrorIcon className="mt-px size-3.5 shrink-0 text-danger" />
          {vm.error}
        </p>
      )}
    </section>
  );
}

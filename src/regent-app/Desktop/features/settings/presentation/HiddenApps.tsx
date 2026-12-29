'use client';
// Apps Regent never sees. The ones open now are offered by name: a misspelt
// name would hide nothing, and nobody would notice.
import { useState } from 'react';
import { TextInput } from '@/features/settings/presentation/primitives';
import { useHiddenApps } from '@/features/settings/viewmodels/useHiddenApps';
import { t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';
import { ErrorState } from '@/shared/ui/ErrorState';

export function HiddenApps() {
  const s = t().settings.safety.hidden;
  const vm = useHiddenApps();
  const [draft, setDraft] = useState('');
  const { state } = vm;
  const name = draft.trim();
  const offered = state?.open.filter((app) => !app.hidden) ?? [];
  const isOpen = (app: string) => state?.open.some((one) => one.hidden && one.name.toLowerCase() === app.toLowerCase());
  return (
    <section aria-label={s.title} className="mt-6 [overflow-wrap:anywhere]">
      <div className="flex items-center justify-between gap-2">
        <h3 className="text-[15px] font-[620] text-text-primary">{s.title}</h3>
        <Button size="sm" variant="ghost" onClick={vm.refresh}>{s.refresh}</Button>
      </div>
      <p className="mt-1 text-xs leading-relaxed text-text-secondary">{s.hint}</p>
      {vm.error && <ErrorState compact description={vm.error} />}
      {state && !state.supported && <p className="mt-2 text-xs text-danger">{s.unsupported}</p>}
      {state && state.apps.length > 0 && (
        <ul className="mt-3">
          {state.apps.map((app) => (
            <li key={app} className="flex items-center justify-between gap-2 border-b border-stroke-tertiary py-1.5 last:border-b-0">
              <span className="text-sm text-text-primary">
                {app}
                {isOpen(app) && <span className="ml-2 text-xs text-text-tertiary">{s.openNow}</span>}
              </span>
              <Button size="sm" variant="ghost" disabled={vm.busy} aria-label={s.showApp.replace('{app}', app)} onClick={() => vm.unhide(app)}>
                {s.show}
              </Button>
            </li>
          ))}
        </ul>
      )}
      {offered.length > 0 && (
        <>
          <p className="mt-4 text-xs font-medium text-text-secondary">{s.pick}</p>
          <div className="mt-2 flex flex-wrap gap-2">
            {offered.map((app) => (
              <Button
                key={app.name}
                size="sm"
                variant="secondary"
                className="rounded-full"
                disabled={vm.busy}
                aria-label={s.hideApp.replace('{app}', app.name)}
                onClick={() => vm.hide(app.name)}
              >
                {app.name}
              </Button>
            ))}
          </div>
        </>
      )}
      <form
        className="mt-3 flex items-center gap-2"
        onSubmit={(event) => {
          event.preventDefault();
          if (!name) return;
          vm.hide(name);
          setDraft('');
        }}
      >
        <TextInput label={s.other} placeholder={s.other} value={draft} onChange={setDraft} disabled={vm.busy} />
        <Button type="submit" size="sm" className="shrink-0" disabled={vm.busy || !state || !name}>{s.hide}</Button>
      </form>
    </section>
  );
}

'use client';
// Where Jev runs, on Settings → Gatekeeper: online or on this computer, the
// backup, each route's model (installed and pinned ones suggested, free text
// allowed), its host (advanced), and Test connection. Thin: state lives in
// useGatekeeperRoute. The keys stay under API Keys.
import { t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';
import { ChevronDownIcon } from '@/shared/ui/icons';
import { Segmented } from '@/shared/ui/Segmented';
import { FieldRow, SelectField, TextField } from '@/features/settings/presentation/primitives';
import {
  type RouteKind,
  type RouteRow,
  describeTest,
  routeLabel,
  routeNeeds,
  useGatekeeperRoute,
} from '@/features/settings/viewmodels/useGatekeeperRoute';

export function GatekeeperRoutePanel({ saved }: { saved: () => void }) {
  const s = t().settings.apiKeys.gatekeeper;
  const vm = useGatekeeperRoute(saved);
  const routes = vm.status?.backends ?? [];
  const [primary, standby] = routes;
  const kinds: RouteKind[] = ['openrouter', 'typesafe', 'local'];

  return (
    <div className="mt-1">
      {vm.status?.invalid && (
        <p className="py-1 text-xs text-danger">{s.invalid.replace('{why}', vm.status.invalid)}</p>
      )}
      <FieldRow
        fit
        label={s.primary}
        control={
          <Segmented
            label={s.primary}
            value={primary?.kind}
            onChange={(next) => {
              if (vm.busy) return;
              // "This computer" means nothing leaves it: no online backup unless picked.
              if (next === 'local') return vm.setRoute(next, 'none');
              // Promoting the standby swaps the two, rather than asking for
              // the same route twice (which the deacon refuses).
              const keep = standby?.kind === next ? (primary?.kind ?? 'none') : (standby?.kind ?? 'none');
              vm.setRoute(next, keep);
            }}
            options={kinds.map((id) => ({ id, label: routeLabel(id) }))}
          />
        }
      />
      <FieldRow
        label={s.standby}
        control={
          <SelectField
            label={s.standby}
            value={standby?.kind ?? 'none'}
            disabled={vm.busy || primary === undefined}
            onChange={(next) => primary && vm.setRoute(primary.kind, next as RouteKind | 'none')}
            options={[
              ...kinds.filter((k) => k !== primary?.kind).map((k) => ({ value: k, label: routeLabel(k) })),
              { value: 'none', label: s.none },
            ]}
          />
        }
      />
      {routes.map((route) => (
        <RouteRows key={route.kind} route={route} busy={vm.busy} vm={vm} />
      ))}
      {vm.status?.warnings.map((w) => (
        <p key={w} className="py-1 text-xs text-text-secondary">
          {w}
        </p>
      ))}
      <FieldRow
        label={s.test}
        description={vm.testing ? s.testing : vm.test === undefined ? s.testHint : describeTest(vm.test)}
        control={
          <Button size="sm" disabled={vm.busy || !primary?.has_key} onClick={() => vm.runTest()}>
            {s.testButton}
          </Button>
        }
      />
      {vm.error !== undefined && <p className="py-1 text-xs text-danger">{vm.error}</p>}
    </div>
  );
}

function RouteRows({
  route,
  busy,
  vm,
}: {
  route: RouteRow;
  busy: boolean;
  vm: ReturnType<typeof useGatekeeperRoute>;
}) {
  const s = t().settings.apiKeys.gatekeeper;
  const name = routeLabel(route.kind);
  const label = route.kind === 'local' ? s.localModel : s.model.replace('{route}', name);
  return (
    <>
      <FieldRow
        label={label}
        description={routeNeeds(route) ?? (route.kind === 'local' ? s.localAbout : undefined)}
        control={
          <TextField
            key={`${route.kind} ${route.model}`}
            label={label}
            value={route.model}
            suggestions={route.model_options}
            applyLabel={s.apply}
            applying={busy}
            onApply={(next) => vm.setModel(route.kind, next)}
          />
        }
      />
      <details className="group py-1 text-xs text-text-tertiary">
        <summary className="flex cursor-pointer select-none list-none items-center gap-1 hover:text-text-secondary [&::-webkit-details-marker]:hidden">
          <ChevronDownIcon className="size-3 -rotate-90 transition-transform group-open:rotate-0" />
          {s.advanced.replace('{route}', name)}
        </summary>
        <FieldRow
          label={s.baseUrl}
          description={(route.kind === 'local' ? s.localHostHint : s.baseUrlHint).replace('{default}', route.default_base_url)}
          control={
            <TextField
              key={route.base_url}
              label={s.baseUrl}
              value={route.base_url}
              placeholder={route.default_base_url}
              applyLabel={s.apply}
              applying={busy}
              onApply={(next) => vm.setBaseUrl(route.kind, next)}
            />
          }
        />
      </details>
    </>
  );
}
